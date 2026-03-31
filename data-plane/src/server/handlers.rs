use std::collections::HashMap;
use tonic::{Request, Response, Status};
use tracing::{info, info_span, instrument, Instrument};

use crate::authzpb::{
    data_plane_service_server::DataPlaneService,
    control_plane_internal_service_client::ControlPlaneInternalServiceClient,
    CheckPermissionRequest, CheckPermissionResponse,
    TranslateASTRequest, TranslateASTResponse,
    GetPoliciesRequest, AstNode
};
use crate::cache::l1_moka::MokaCache;
use crate::cache::l2_redis::RedisWrapper;
use crate::engine::evaluator::evaluate_ast;
use crate::translator::sql_builder::build_sql_from_ast;

pub struct AuthzServiceHandler {
    l1_cache: MokaCache,
    l2_cache: RedisWrapper,
    go_grpc_url: String,
}

impl AuthzServiceHandler {
    pub async fn new(
        l1: MokaCache, 
        l2: RedisWrapper, 
        go_url: String
    ) -> Result<Self, Box<dyn std::error::Error>> {
        Ok(Self {
            l1_cache: l1,
            l2_cache: l2,
            go_grpc_url: go_url,
        })
    }

    // Helper: Dual Layer Cache + Fallback to Go HTTP/gRPC
    async fn fetch_policy_ast(&self, policy_id: &str) -> Result<AstNode, Status> {
        // 1. Check L1 Moka
        if let Some(ast) = self.l1_cache.get(policy_id).await {
            info!("L1 Cache Hit for policy {}", policy_id);
            return Ok(ast);
        }

        // 2. Check L2 Redis
        if let Some(ast) = self.l2_cache.get(policy_id).await {
            info!("L2 Cache Hit for policy {}", policy_id);
            self.l1_cache.set(policy_id.to_string(), ast.clone()).await; // Populate L1
            return Ok(ast);
        }

        // 3. Fallback to Go Control Plane
        info!("L1/L2 Cache Miss. Fetching policy {} from Go Control Plane", policy_id);
        
        let mut client = ControlPlaneInternalServiceClient::connect(self.go_grpc_url.clone())
            .await
            .map_err(|e| Status::internal(format!("Failed to connect to Go GRPC: {}", e)))?;
            
        let req = tonic::Request::new(GetPoliciesRequest {
            policy_id: policy_id.to_string(),
        });
        
        let res = client.get_policies(req).await?.into_inner();
        
        if res.found {
            if let Some(ast) = res.ast {
                // Populate L1 and L2
                self.l1_cache.set(policy_id.to_string(), ast.clone()).await;
                self.l2_cache.set(policy_id.to_string(), ast.clone()).await;
                return Ok(ast);
            }
        }

        Err(Status::not_found("Policy not found"))
    }
}

#[tonic::async_trait]
impl DataPlaneService for AuthzServiceHandler {
    
    async fn check_permission(
        &self,
        request: Request<CheckPermissionRequest>,
    ) -> Result<Response<CheckPermissionResponse>, Status> {
        // Context Propagation: Extract X-Request-ID
        let req_id = request.metadata()
            .get("x-request-id")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("unknown");
            
        // Create an OpenTelemetry Span using the correlation trace ID
        let span = info_span!("check_permission", request_id = %req_id);
        
        async move {
            let req = request.into_inner();
            info!("Validating permission for policy {}", req.policy_id);

            let ast = self.fetch_policy_ast(&req.policy_id).await?;
            
            // Execute the rule engine in-memory
            let allowed = evaluate_ast(&ast, &req.context);
            
            Ok(Response::new(CheckPermissionResponse {
                allowed,
                reason: if allowed { "Policy matched Context".to_string() } else { "Context denied".to_string() },
            }))
        }
        .instrument(span)
        .await
    }

    async fn translate_ast(
        &self,
        request: Request<TranslateASTRequest>,
    ) -> Result<Response<TranslateASTResponse>, Status> {
        let req_id = request.metadata()
            .get("x-request-id")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("unknown");
            
        let span = info_span!("translate_ast", request_id = %req_id);
        
        async move {
            let req = request.into_inner();
            let ast = req.ast.ok_or_else(|| Status::invalid_argument("AST is missing"))?;

            let (sql, bindings) = build_sql_from_ast(&ast)?;

            Ok(Response::new(TranslateASTResponse {
                sql_where_clause: sql,
                parameters: bindings,
            }))
        }
        .instrument(span)
        .await
    }
}
