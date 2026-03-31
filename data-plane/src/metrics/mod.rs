use std::sync::atomic::{AtomicU64, Ordering};

pub mod http;

static CHECK_PERMISSION_REQUESTS_TOTAL: AtomicU64 = AtomicU64::new(0);
static CHECK_PERMISSION_ALLOWED_TOTAL: AtomicU64 = AtomicU64::new(0);
static CHECK_PERMISSION_DENIED_TOTAL: AtomicU64 = AtomicU64::new(0);
static INVALID_REQUESTS_TOTAL: AtomicU64 = AtomicU64::new(0);
static TRANSLATE_AST_REQUESTS_TOTAL: AtomicU64 = AtomicU64::new(0);

static CACHE_L1_HITS_TOTAL: AtomicU64 = AtomicU64::new(0);
static CACHE_L2_HITS_TOTAL: AtomicU64 = AtomicU64::new(0);
static CACHE_FALLBACK_TOTAL: AtomicU64 = AtomicU64::new(0);
static CACHE_FALLBACK_RETRY_TOTAL: AtomicU64 = AtomicU64::new(0);
static CACHE_FALLBACK_SUCCESS_TOTAL: AtomicU64 = AtomicU64::new(0);
static CACHE_FALLBACK_ERRORS_TOTAL: AtomicU64 = AtomicU64::new(0);
static CACHE_FALLBACK_LATENCY_MS_TOTAL: AtomicU64 = AtomicU64::new(0);
static CACHE_FALLBACK_LATENCY_SAMPLES_TOTAL: AtomicU64 = AtomicU64::new(0);

static INVALIDATION_EVENTS_TOTAL: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, Copy)]
pub struct MetricsSnapshot {
    pub check_permission_requests_total: u64,
    pub check_permission_allowed_total: u64,
    pub check_permission_denied_total: u64,
    pub invalid_requests_total: u64,
    pub translate_ast_requests_total: u64,
    pub cache_l1_hits_total: u64,
    pub cache_l2_hits_total: u64,
    pub cache_fallback_total: u64,
    pub cache_fallback_retry_total: u64,
    pub cache_fallback_success_total: u64,
    pub cache_fallback_errors_total: u64,
    pub cache_fallback_latency_ms_total: u64,
    pub cache_fallback_latency_samples_total: u64,
    pub invalidation_events_total: u64,
}

pub fn inc_check_permission_request() {
    CHECK_PERMISSION_REQUESTS_TOTAL.fetch_add(1, Ordering::Relaxed);
}

pub fn inc_check_permission_allowed() {
    CHECK_PERMISSION_ALLOWED_TOTAL.fetch_add(1, Ordering::Relaxed);
}

pub fn inc_check_permission_denied() {
    CHECK_PERMISSION_DENIED_TOTAL.fetch_add(1, Ordering::Relaxed);
}

pub fn inc_invalid_request() {
    INVALID_REQUESTS_TOTAL.fetch_add(1, Ordering::Relaxed);
}

pub fn inc_translate_ast_request() {
    TRANSLATE_AST_REQUESTS_TOTAL.fetch_add(1, Ordering::Relaxed);
}

pub fn inc_cache_l1_hit() {
    CACHE_L1_HITS_TOTAL.fetch_add(1, Ordering::Relaxed);
}

pub fn inc_cache_l2_hit() {
    CACHE_L2_HITS_TOTAL.fetch_add(1, Ordering::Relaxed);
}

pub fn inc_cache_fallback() {
    CACHE_FALLBACK_TOTAL.fetch_add(1, Ordering::Relaxed);
}

pub fn inc_cache_fallback_retry() {
    CACHE_FALLBACK_RETRY_TOTAL.fetch_add(1, Ordering::Relaxed);
}

pub fn inc_cache_fallback_success() {
    CACHE_FALLBACK_SUCCESS_TOTAL.fetch_add(1, Ordering::Relaxed);
}

pub fn inc_cache_fallback_error() {
    CACHE_FALLBACK_ERRORS_TOTAL.fetch_add(1, Ordering::Relaxed);
}

pub fn observe_cache_fallback_latency_ms(latency_ms: u64) {
    CACHE_FALLBACK_LATENCY_MS_TOTAL.fetch_add(latency_ms, Ordering::Relaxed);
    CACHE_FALLBACK_LATENCY_SAMPLES_TOTAL.fetch_add(1, Ordering::Relaxed);
}

pub fn inc_invalidation_event() {
    INVALIDATION_EVENTS_TOTAL.fetch_add(1, Ordering::Relaxed);
}

pub fn snapshot() -> MetricsSnapshot {
    MetricsSnapshot {
        check_permission_requests_total: CHECK_PERMISSION_REQUESTS_TOTAL.load(Ordering::Relaxed),
        check_permission_allowed_total: CHECK_PERMISSION_ALLOWED_TOTAL.load(Ordering::Relaxed),
        check_permission_denied_total: CHECK_PERMISSION_DENIED_TOTAL.load(Ordering::Relaxed),
        invalid_requests_total: INVALID_REQUESTS_TOTAL.load(Ordering::Relaxed),
        translate_ast_requests_total: TRANSLATE_AST_REQUESTS_TOTAL.load(Ordering::Relaxed),
        cache_l1_hits_total: CACHE_L1_HITS_TOTAL.load(Ordering::Relaxed),
        cache_l2_hits_total: CACHE_L2_HITS_TOTAL.load(Ordering::Relaxed),
        cache_fallback_total: CACHE_FALLBACK_TOTAL.load(Ordering::Relaxed),
        cache_fallback_retry_total: CACHE_FALLBACK_RETRY_TOTAL.load(Ordering::Relaxed),
        cache_fallback_success_total: CACHE_FALLBACK_SUCCESS_TOTAL.load(Ordering::Relaxed),
        cache_fallback_errors_total: CACHE_FALLBACK_ERRORS_TOTAL.load(Ordering::Relaxed),
        cache_fallback_latency_ms_total: CACHE_FALLBACK_LATENCY_MS_TOTAL.load(Ordering::Relaxed),
        cache_fallback_latency_samples_total: CACHE_FALLBACK_LATENCY_SAMPLES_TOTAL.load(Ordering::Relaxed),
        invalidation_events_total: INVALIDATION_EVENTS_TOTAL.load(Ordering::Relaxed),
    }
}

pub fn render_prometheus() -> String {
    let s = snapshot();
    let avg_fallback_latency_ms = if s.cache_fallback_latency_samples_total == 0 {
        0.0
    } else {
        s.cache_fallback_latency_ms_total as f64 / s.cache_fallback_latency_samples_total as f64
    };

    format!(
        "# HELP authz_data_plane_check_permission_requests_total Total CheckPermission requests\n\
# TYPE authz_data_plane_check_permission_requests_total counter\n\
authz_data_plane_check_permission_requests_total {}\n\
# HELP authz_data_plane_check_permission_allowed_total Total allowed CheckPermission decisions\n\
# TYPE authz_data_plane_check_permission_allowed_total counter\n\
authz_data_plane_check_permission_allowed_total {}\n\
# HELP authz_data_plane_check_permission_denied_total Total denied CheckPermission decisions\n\
# TYPE authz_data_plane_check_permission_denied_total counter\n\
authz_data_plane_check_permission_denied_total {}\n\
# HELP authz_data_plane_invalid_requests_total Total invalid requests rejected by guards\n\
# TYPE authz_data_plane_invalid_requests_total counter\n\
authz_data_plane_invalid_requests_total {}\n\
# HELP authz_data_plane_translate_ast_requests_total Total TranslateAst requests\n\
# TYPE authz_data_plane_translate_ast_requests_total counter\n\
authz_data_plane_translate_ast_requests_total {}\n\
# HELP authz_data_plane_cache_l1_hits_total Total L1 cache hits\n\
# TYPE authz_data_plane_cache_l1_hits_total counter\n\
authz_data_plane_cache_l1_hits_total {}\n\
# HELP authz_data_plane_cache_l2_hits_total Total L2 cache hits\n\
# TYPE authz_data_plane_cache_l2_hits_total counter\n\
authz_data_plane_cache_l2_hits_total {}\n\
# HELP authz_data_plane_cache_fallback_total Total fallback calls to control plane\n\
# TYPE authz_data_plane_cache_fallback_total counter\n\
authz_data_plane_cache_fallback_total {}\n\
# HELP authz_data_plane_cache_fallback_retry_total Total fallback retry attempts\n\
# TYPE authz_data_plane_cache_fallback_retry_total counter\n\
authz_data_plane_cache_fallback_retry_total {}\n\
# HELP authz_data_plane_cache_fallback_success_total Total successful fallback responses from control plane\n\
# TYPE authz_data_plane_cache_fallback_success_total counter\n\
authz_data_plane_cache_fallback_success_total {}\n\
# HELP authz_data_plane_cache_fallback_errors_total Total fallback errors calling control plane\n\
# TYPE authz_data_plane_cache_fallback_errors_total counter\n\
authz_data_plane_cache_fallback_errors_total {}\n\
# HELP authz_data_plane_cache_fallback_latency_ms_total Total fallback latency in milliseconds\n\
# TYPE authz_data_plane_cache_fallback_latency_ms_total counter\n\
authz_data_plane_cache_fallback_latency_ms_total {}\n\
# HELP authz_data_plane_cache_fallback_latency_samples_total Total fallback latency samples\n\
# TYPE authz_data_plane_cache_fallback_latency_samples_total counter\n\
authz_data_plane_cache_fallback_latency_samples_total {}\n\
# HELP authz_data_plane_cache_fallback_latency_ms_avg Average fallback latency in milliseconds\n\
# TYPE authz_data_plane_cache_fallback_latency_ms_avg gauge\n\
authz_data_plane_cache_fallback_latency_ms_avg {:.2}\n\
# HELP authz_data_plane_invalidation_events_total Total cache invalidation events\n\
# TYPE authz_data_plane_invalidation_events_total counter\n\
authz_data_plane_invalidation_events_total {}\n",
        s.check_permission_requests_total,
        s.check_permission_allowed_total,
        s.check_permission_denied_total,
        s.invalid_requests_total,
        s.translate_ast_requests_total,
        s.cache_l1_hits_total,
        s.cache_l2_hits_total,
        s.cache_fallback_total,
        s.cache_fallback_retry_total,
        s.cache_fallback_success_total,
        s.cache_fallback_errors_total,
        s.cache_fallback_latency_ms_total,
        s.cache_fallback_latency_samples_total,
        avg_fallback_latency_ms,
        s.invalidation_events_total,
    )
}

#[cfg(test)]
mod tests {
    use super::render_prometheus;

    #[test]
    fn render_prometheus_contains_expected_metric_names() {
        let output = render_prometheus();
        assert!(output.contains("authz_data_plane_check_permission_requests_total"));
        assert!(output.contains("authz_data_plane_cache_l1_hits_total"));
        assert!(output.contains("authz_data_plane_invalid_requests_total"));
        assert!(output.contains("authz_data_plane_cache_fallback_success_total"));
        assert!(output.contains("authz_data_plane_cache_fallback_retry_total"));
        assert!(output.contains("authz_data_plane_cache_fallback_errors_total"));
        assert!(output.contains("authz_data_plane_cache_fallback_latency_ms_avg"));
    }
}
