use tonic::{Request, Response, Status};
use tonic::transport::{Channel, Endpoint};
use tracing::{info, info_span, warn, Instrument};
use std::time::{Duration, Instant};
use tokio::time::sleep;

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
const MAX_TRACEPARENT_LEN: usize = 256;
const MAX_TRACESTATE_LEN: usize = 512;
const MAX_BAGGAGE_LEN: usize = 1024;

pub struct AuthzServiceHandler {
    l1_cache: MokaCache,
    l2_cache: RedisWrapper,
    control_plane_channel: Channel,
    fallback_timeout: Duration,
    fallback_retries: u8,
    fallback_backoff_ms: u64,
}

impl AuthzServiceHandler {
    pub async fn new(
        l1: MokaCache, 
        l2: RedisWrapper, 
        go_url: String,
        fallback_timeout: Duration,
        fallback_retries: u8,
        fallback_backoff_ms: u64,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let endpoint = Endpoint::from_shared(go_url)?;
        let control_plane_channel = endpoint.connect_lazy();

        Ok(Self {
            l1_cache: l1,
            l2_cache: l2,
            control_plane_channel,
            fallback_timeout,
            fallback_retries,
            fallback_backoff_ms,
        })
    }

    // Helper: Dual Layer Cache + Fallback to Go HTTP/gRPC
    async fn fetch_policy_ast(
        &self,
        policy_id: &str,
        req_id: &str,
        traceparent: Option<&str>,
        tracestate: Option<&str>,
        baggage: Option<&str>,
    ) -> Result<AstNode, Status> {
        let policy_log_ref = safe_policy_ref(policy_id);

        // 1. Check L1 Moka
        if let Some(ast) = self.l1_cache.get(policy_id).await {
            metrics::inc_cache_l1_hit();
            info!(policy_ref = %policy_log_ref, "L1 cache hit");
            return Ok(ast);
        }

        // 2. Check L2 Redis
        if let Some(ast) = self.l2_cache.get(policy_id).await {
            metrics::inc_cache_l2_hit();
            info!(policy_ref = %policy_log_ref, "L2 cache hit");
            self.l1_cache.set(policy_id.to_string(), ast.clone()).await; // Populate L1
            return Ok(ast);
        }

        // 3. Fallback to Go Control Plane
        metrics::inc_cache_fallback();
        info!(policy_ref = %policy_log_ref, "L1/L2 cache miss; using control-plane fallback");

        for attempt in 0..=self.fallback_retries {
            let mut client = ControlPlaneInternalServiceClient::new(self.control_plane_channel.clone());

            let mut req = tonic::Request::new(GetPoliciesRequest {
                policy_id: policy_id.to_string(),
            });
            req.set_timeout(self.fallback_timeout);
            if let Ok(metadata_value) = req_id.parse() {
                req.metadata_mut().insert("x-request-id", metadata_value);
            }

            if let Some(traceparent_value) = traceparent {
                if let Ok(metadata_value) = traceparent_value.parse() {
                    req.metadata_mut().insert("traceparent", metadata_value);
                }
            }

            if let Some(tracestate_value) = tracestate {
                if let Ok(metadata_value) = tracestate_value.parse() {
                    req.metadata_mut().insert("tracestate", metadata_value);
                }
            }

            if let Some(baggage_value) = baggage {
                if let Ok(metadata_value) = baggage_value.parse() {
                    req.metadata_mut().insert("baggage", metadata_value);
                }
            }

            let fallback_start = Instant::now();
            let res = client.get_policies(req).await;
            metrics::observe_cache_fallback_latency_ms(fallback_start.elapsed().as_millis() as u64);

            match res {
                Ok(ok) => {
                    let inner = ok.into_inner();
                    if inner.found {
                        if let Some(ast) = inner.ast {
                            metrics::inc_cache_fallback_success();
                            self.l1_cache.set(policy_id.to_string(), ast.clone()).await;
                            self.l2_cache.set(policy_id.to_string(), ast.clone()).await;
                            return Ok(ast);
                        }
                    }

                    return Err(Status::not_found("Policy not found"));
                }
                Err(err) => {
                    if should_retry(&err) && attempt < self.fallback_retries {
                        metrics::inc_cache_fallback_retry();
                        let wait_ms = backoff_for_attempt(self.fallback_backoff_ms, attempt);
                        info!(
                            attempt = attempt + 1,
                            wait_ms,
                            policy_ref = %policy_log_ref,
                            "Control-plane fallback failed; retrying"
                        );
                        sleep(Duration::from_millis(wait_ms)).await;
                        continue;
                    }

                    metrics::inc_cache_fallback_error();
                    warn!(
                        code = ?err.code(),
                        message = %err.message(),
                        policy_ref = %policy_log_ref,
                        "Control-plane fallback failed"
                    );
                    return Err(Status::internal("Control plane fallback unavailable"));
                }
            }
        }

        Err(Status::internal("Control plane fallback exhausted retries"))
    }
}

fn should_retry(status: &Status) -> bool {
    matches!(
        status.code(),
        tonic::Code::Unavailable
            | tonic::Code::DeadlineExceeded
            | tonic::Code::ResourceExhausted
            | tonic::Code::Internal
    )
}

fn backoff_for_attempt(base_ms: u64, attempt: u8) -> u64 {
    let shift = (attempt as u32).min(6);
    let multiplier = 1u64 << shift;
    let calculated = base_ms.saturating_mul(multiplier);
    calculated.min(2_000)
}

fn safe_policy_ref(policy_id: &str) -> String {
    let prefix: String = policy_id.chars().take(8).collect();
    format!("{}... (len={})", prefix, policy_id.chars().count())
}

fn sanitize_header(value: Option<&str>, max_len: usize) -> Option<String> {
    value
        .map(str::trim)
        .filter(|v| !v.is_empty() && v.len() <= max_len)
        .filter(|v| !v.chars().any(|c| c.is_control()))
        .map(ToOwned::to_owned)
}

fn is_valid_traceparent(value: &str) -> bool {
    let mut parts = value.split('-');

    let version = match parts.next() {
        Some(v) => v,
        None => return false,
    };
    let trace_id = match parts.next() {
        Some(v) => v,
        None => return false,
    };
    let span_id = match parts.next() {
        Some(v) => v,
        None => return false,
    };
    let trace_flags = match parts.next() {
        Some(v) => v,
        None => return false,
    };

    if parts.next().is_some() {
        return false;
    }

    is_hex(version, 2)
        && is_hex(trace_id, 32)
        && is_hex(span_id, 16)
        && is_hex(trace_flags, 2)
        && trace_id != "00000000000000000000000000000000"
        && span_id != "0000000000000000"
}

fn is_hex(value: &str, expected_len: usize) -> bool {
    value.len() == expected_len && value.chars().all(|c| c.is_ascii_hexdigit())
}

fn is_valid_tracestate(value: &str) -> bool {
    let members: Vec<&str> = value.split(',').map(str::trim).collect();
    if members.is_empty() || members.len() > 32 {
        return false;
    }

    members.iter().all(|member| {
        let mut kv = member.splitn(2, '=');
        let key = match kv.next() {
            Some(v) if !v.is_empty() => v,
            _ => return false,
        };
        let val = match kv.next() {
            Some(v) if !v.is_empty() => v,
            _ => return false,
        };

        key.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '_' | '-' | '*' | '/' | '@'))
            && val.len() <= 256
            && val
                .chars()
                .all(|c| c.is_ascii_graphic() && c != ',' && c != '=')
    })
}

fn is_valid_baggage(value: &str) -> bool {
    let members: Vec<&str> = value.split(',').map(str::trim).collect();
    if members.is_empty() || members.len() > 64 {
        return false;
    }

    members.iter().all(|member| {
        let mut kv = member.splitn(2, '=');
        let key = match kv.next() {
            Some(v) if !v.is_empty() => v,
            _ => return false,
        };
        let val = match kv.next() {
            Some(v) if !v.is_empty() => v,
            _ => return false,
        };

        key.chars().all(|c| {
            c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | '*' | '/')
        }) && val.len() <= 512
            && val.chars().all(|c| c.is_ascii() && !c.is_control())
    })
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

        let traceparent = sanitize_header(
            request
            .metadata()
            .get("traceparent")
            .and_then(|v| v.to_str().ok())
            ,
            MAX_TRACEPARENT_LEN,
        )
        .and_then(|value| {
            if is_valid_traceparent(&value) {
                Some(value)
            } else {
                warn!("Rejected invalid traceparent metadata");
                None
            }
        });

        let tracestate = sanitize_header(
            request
                .metadata()
                .get("tracestate")
                .and_then(|v| v.to_str().ok()),
            MAX_TRACESTATE_LEN,
        )
        .and_then(|value| {
            if is_valid_tracestate(&value) {
                Some(value)
            } else {
                warn!("Rejected invalid tracestate metadata");
                None
            }
        });

        let baggage = sanitize_header(
            request
                .metadata()
                .get("baggage")
                .and_then(|v| v.to_str().ok()),
            MAX_BAGGAGE_LEN,
        )
        .and_then(|value| {
            if is_valid_baggage(&value) {
                Some(value)
            } else {
                warn!("Rejected invalid baggage metadata");
                None
            }
        });
            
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

            info!(policy_ref = %safe_policy_ref(&req.policy_id), "Validating permission request");

            let ast = self
                .fetch_policy_ast(
                    &req.policy_id,
                    &req_id,
                    traceparent.as_deref(),
                    tracestate.as_deref(),
                    baggage.as_deref(),
                )
                .await?;
            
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

#[cfg(test)]
mod tests {
    use super::{
        backoff_for_attempt, is_valid_baggage, is_valid_traceparent, is_valid_tracestate,
        sanitize_header, should_retry,
    };
    use tonic::{Code, Status};

    #[test]
    fn should_retry_transient_statuses() {
        assert!(should_retry(&Status::new(Code::Unavailable, "down")));
        assert!(should_retry(&Status::new(Code::DeadlineExceeded, "timeout")));
        assert!(should_retry(&Status::new(Code::ResourceExhausted, "busy")));
    }

    #[test]
    fn should_not_retry_client_errors() {
        assert!(!should_retry(&Status::new(Code::InvalidArgument, "bad request")));
        assert!(!should_retry(&Status::new(Code::NotFound, "missing")));
    }

    #[test]
    fn backoff_is_capped() {
        assert_eq!(backoff_for_attempt(100, 0), 100);
        assert_eq!(backoff_for_attempt(100, 1), 200);
        assert_eq!(backoff_for_attempt(100, 2), 400);
        assert_eq!(backoff_for_attempt(1000, 4), 2000);
    }

    #[test]
    fn sanitize_header_accepts_valid_value() {
        let value = sanitize_header(Some("00-abcd-ef01-01"), 64);
        assert_eq!(value.as_deref(), Some("00-abcd-ef01-01"));
    }

    #[test]
    fn sanitize_header_rejects_oversized_or_empty() {
        assert!(sanitize_header(Some(""), 8).is_none());
        assert!(sanitize_header(Some("      "), 8).is_none());
        assert!(sanitize_header(Some("too-long-value"), 4).is_none());
    }

    #[test]
    fn sanitize_header_rejects_control_chars() {
        assert!(sanitize_header(Some("abc\nxyz"), 16).is_none());
    }

    #[test]
    fn valid_traceparent_is_accepted() {
        assert!(is_valid_traceparent(
            "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01"
        ));
    }

    #[test]
    fn invalid_traceparent_is_rejected() {
        assert!(!is_valid_traceparent("invalid-value"));
        assert!(!is_valid_traceparent(
            "00-00000000000000000000000000000000-00f067aa0ba902b7-01"
        ));
        assert!(!is_valid_traceparent(
            "00-4bf92f3577b34da6a3ce929d0e0e4736-0000000000000000-01"
        ));
    }

    #[test]
    fn valid_tracestate_is_accepted() {
        assert!(is_valid_tracestate(
            "rojo=00f067aa0ba902b7,congo=t61rcWkgMzE"
        ));
    }

    #[test]
    fn invalid_tracestate_is_rejected() {
        assert!(!is_valid_tracestate(""));
        assert!(!is_valid_tracestate("bad entry"));
        assert!(!is_valid_tracestate("UPPER=abc"));
    }

    #[test]
    fn valid_baggage_is_accepted() {
        assert!(is_valid_baggage("user_id=123,tenant_id=t-01"));
    }

    #[test]
    fn invalid_baggage_is_rejected() {
        assert!(!is_valid_baggage(""));
        assert!(!is_valid_baggage("bad-member"));
        assert!(!is_valid_baggage("user id=123"));
    }
}
