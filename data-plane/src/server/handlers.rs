use tonic::{Request, Response, Status};
use tonic::transport::{Channel, Endpoint};
use tracing::{info, info_span, Instrument};
use std::time::{Duration, Instant};

use crate::authzpb::{
    data_plane_service_server::DataPlaneService,
    control_plane_internal_service_client::ControlPlaneInternalServiceClient,
    CheckPermissionRequest, CheckPermissionResponse,
    TranslateAstRequest, TranslateAstResponse,
    GetPoliciesRequest, AstNode
};
use crate::cache::l1_moka::MokaCache;
use crate::cache::l2_redis::RedisWrapper;
use crate::engine::evaluator::evaluate_ast;
use crate::metrics;
use crate::translator::sql_builder::build_sql_from_ast;

const MAX_POLICY_ID_LEN: usize = 128;
const MAX_TENANT_ID_LEN: usize = 128;
const MAX_CONTEXT_ITEMS: usize = 128;
const MAX_CONTEXT_KEY_LEN: usize = 128;
const MAX_CONTEXT_VALUE_LEN: usize = 2048;

pub struct AuthzServiceHandler {
    l1_cache: MokaCache,
    l2_cache: RedisWrapper,
    control_plane_channel: Channel,
    fallback_timeout: Duration,
}

impl AuthzServiceHandler {
    pub async fn new(
        l1: MokaCache, 
        l2: RedisWrapper, 
        go_url: String,
        fallback_timeout: Duration,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let endpoint = Endpoint::from_shared(go_url)?;
        let control_plane_channel = endpoint.connect_lazy();

        Ok(Self {
            l1_cache: l1,
            l2_cache: l2,
            control_plane_channel,
            fallback_timeout,
        })
    }

    // Helper: Dual Layer Cache + Fallback to Go HTTP/gRPC
    async fn fetch_policy_ast(&self, policy_id: &str, req_id: &str) -> Result<AstNode, Status> {
        // 1. Check L1 Moka
        if let Some(ast) = self.l1_cache.get(policy_id).await {
            metrics::inc_cache_l1_hit();
            info!("L1 Cache Hit for policy {}", policy_id);
            return Ok(ast);
        }

        // 2. Check L2 Redis
        if let Some(ast) = self.l2_cache.get(policy_id).await {
            metrics::inc_cache_l2_hit();
            info!("L2 Cache Hit for policy {}", policy_id);
            self.l1_cache.set(policy_id.to_string(), ast.clone()).await; // Populate L1
            return Ok(ast);
        }

        // 3. Fallback to Go Control Plane
        metrics::inc_cache_fallback();
        info!("L1/L2 Cache Miss. Fetching policy {} from Go Control Plane", policy_id);
        
        let mut client = ControlPlaneInternalServiceClient::new(self.control_plane_channel.clone());

        let mut req = tonic::Request::new(GetPoliciesRequest {
            policy_id: policy_id.to_string(),
        });
        req.set_timeout(self.fallback_timeout);
        if let Ok(metadata_value) = req_id.parse() {
            req.metadata_mut().insert("x-request-id", metadata_value);
        }
        
        let fallback_start = Instant::now();
        let res = client.get_policies(req).await;
        metrics::observe_cache_fallback_latency_ms(fallback_start.elapsed().as_millis() as u64);

        let res = res.map_err(|e| {
            metrics::inc_cache_fallback_error();
            Status::internal(format!("Control plane fallback failed: {}", e))
        })?.into_inner();
        
        if res.found {
            if let Some(ast) = res.ast {
                metrics::inc_cache_fallback_success();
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
            .unwrap_or("unknown")
            .to_string();
            
        // Create an OpenTelemetry Span using the correlation trace ID
        let span = info_span!("check_permission", request_id = %req_id);
        
        async move {
            metrics::inc_check_permission_request();
            let req = request.into_inner();

            if req.policy_id.is_empty() || req.policy_id.len() > MAX_POLICY_ID_LEN {
                metrics::inc_invalid_request();
                return Err(Status::invalid_argument("policy_id is missing or too long"));
            }

            if req.tenant_id.len() > MAX_TENANT_ID_LEN {
                metrics::inc_invalid_request();
                return Err(Status::invalid_argument("tenant_id is too long"));
            }

            if req.context.len() > MAX_CONTEXT_ITEMS {
                metrics::inc_invalid_request();
                return Err(Status::invalid_argument("context has too many entries"));
            }

            for (key, value) in &req.context {
                if key.is_empty() || key.len() > MAX_CONTEXT_KEY_LEN {
                    metrics::inc_invalid_request();
                    return Err(Status::invalid_argument("context key is invalid"));
                }

                if value.len() > MAX_CONTEXT_VALUE_LEN {
                    metrics::inc_invalid_request();
                    return Err(Status::invalid_argument("context value is too long"));
                }
            }

            info!("Validating permission for policy {}", req.policy_id);

            let ast = self.fetch_policy_ast(&req.policy_id, &req_id).await?;
            
            // Execute the rule engine in-memory
            let allowed = evaluate_ast(&ast, &req.context);

            if allowed {
                metrics::inc_check_permission_allowed();
            } else {
                metrics::inc_check_permission_denied();
            }
            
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
        request: Request<TranslateAstRequest>,
    ) -> Result<Response<TranslateAstResponse>, Status> {
        let req_id = request.metadata()
            .get("x-request-id")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("unknown")
            .to_string();
            
        let span = info_span!("translate_ast", request_id = %req_id);
        
        async move {
            metrics::inc_translate_ast_request();
            let req = request.into_inner();

            if req.tenant_id.len() > MAX_TENANT_ID_LEN {
                metrics::inc_invalid_request();
                return Err(Status::invalid_argument("tenant_id is too long"));
            }

            let ast = req.ast.ok_or_else(|| Status::invalid_argument("AST is missing"))?;

            let (sql, bindings) = build_sql_from_ast(&ast)?;

            Ok(Response::new(TranslateAstResponse {
                sql_where_clause: sql,
                parameters: bindings,
            }))
        }
        .instrument(span)
        .await
    }
}
