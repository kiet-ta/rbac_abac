use std::env;

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub app_env: String,
    pub redis_url: String,
    pub control_plane_grpc_host: String,
    pub control_plane_grpc_port: u16,
    pub control_plane_fallback_timeout_ms: u64,
    pub data_plane_grpc_port: u16,
    pub data_plane_metrics_port: u16,
    pub control_plane_fallback_retries: u8,
    pub control_plane_fallback_backoff_ms: u64,
    pub otel_exporter_otlp_endpoint: Option<String>,
    pub otel_service_name: String,
    pub otel_traces_sampler_ratio: f64,
    pub otel_export_timeout_ms: u64,
}

impl AppConfig {
    pub fn from_env() -> Result<Self, String> {
        let app_env = env::var("APP_ENV")
            .unwrap_or_else(|_| "development".to_string())
            .trim()
            .to_lowercase();
        let redis_url = env::var("REDIS_URL").unwrap_or_else(|_| "redis://localhost:6379".to_string());
        let control_plane_grpc_host = env::var("CONTROL_PLANE_GRPC_HOST").unwrap_or_else(|_| "localhost".to_string());

        let control_plane_grpc_port = env::var("CONTROL_PLANE_GRPC_PORT")
            .unwrap_or_else(|_| "50051".to_string())
            .parse::<u16>()
            .map_err(|_| "CONTROL_PLANE_GRPC_PORT must be a valid port")?;

        let control_plane_fallback_timeout_ms = env::var("CONTROL_PLANE_FALLBACK_TIMEOUT_MS")
            .unwrap_or_else(|_| "2000".to_string())
            .parse::<u64>()
            .map_err(|_| "CONTROL_PLANE_FALLBACK_TIMEOUT_MS must be a valid number")?;

        let data_plane_grpc_port = env::var("DATA_PLANE_GRPC_PORT")
            .unwrap_or_else(|_| "50052".to_string())
            .parse::<u16>()
            .map_err(|_| "DATA_PLANE_GRPC_PORT must be a valid port")?;

        let data_plane_metrics_port = env::var("DATA_PLANE_METRICS_PORT")
            .unwrap_or_else(|_| "9090".to_string())
            .parse::<u16>()
            .map_err(|_| "DATA_PLANE_METRICS_PORT must be a valid port")?;

        let control_plane_fallback_retries = env::var("CONTROL_PLANE_FALLBACK_RETRIES")
            .unwrap_or_else(|_| "2".to_string())
            .parse::<u8>()
            .map_err(|_| "CONTROL_PLANE_FALLBACK_RETRIES must be a valid number")?;

        let control_plane_fallback_backoff_ms = env::var("CONTROL_PLANE_FALLBACK_BACKOFF_MS")
            .unwrap_or_else(|_| "100".to_string())
            .parse::<u64>()
            .map_err(|_| "CONTROL_PLANE_FALLBACK_BACKOFF_MS must be a valid number")?;

        let otel_exporter_otlp_endpoint = env::var("OTEL_EXPORTER_OTLP_ENDPOINT")
            .ok()
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty());

        let otel_service_name = env::var("OTEL_SERVICE_NAME")
            .unwrap_or_else(|_| "authz-data-plane".to_string())
            .trim()
            .to_string();

        let otel_traces_sampler_ratio = env::var("OTEL_TRACES_SAMPLER_RATIO")
            .unwrap_or_else(|_| "1.0".to_string())
            .parse::<f64>()
            .map_err(|_| "OTEL_TRACES_SAMPLER_RATIO must be a valid number between 0.0 and 1.0")?;

        let otel_export_timeout_ms = env::var("OTEL_EXPORT_TIMEOUT_MS")
            .unwrap_or_else(|_| "5000".to_string())
            .parse::<u64>()
            .map_err(|_| "OTEL_EXPORT_TIMEOUT_MS must be a valid number")?;

        let cfg = Self {
            app_env,
            redis_url,
            control_plane_grpc_host,
            control_plane_grpc_port,
            control_plane_fallback_timeout_ms,
            data_plane_grpc_port,
            data_plane_metrics_port,
            control_plane_fallback_retries,
            control_plane_fallback_backoff_ms,
            otel_exporter_otlp_endpoint,
            otel_service_name,
            otel_traces_sampler_ratio,
            otel_export_timeout_ms,
        };

        cfg.validate()?;
        Ok(cfg)
    }

    pub fn control_plane_grpc_url(&self) -> String {
        format!("http://{}:{}", self.control_plane_grpc_host, self.control_plane_grpc_port)
    }

    fn validate(&self) -> Result<(), String> {
        match self.app_env.as_str() {
            "development" | "test" | "staging" | "production" => {}
            _ => {
                return Err("APP_ENV must be one of: development, test, staging, production".to_string())
            }
        }

        if !self.redis_url.starts_with("redis://") && !self.redis_url.starts_with("rediss://") {
            return Err("REDIS_URL must start with redis:// or rediss://".to_string());
        }

        if self.control_plane_fallback_timeout_ms < 100 || self.control_plane_fallback_timeout_ms > 10_000 {
            return Err("CONTROL_PLANE_FALLBACK_TIMEOUT_MS must be between 100 and 10000".to_string());
        }

        if self.control_plane_fallback_retries > 5 {
            return Err("CONTROL_PLANE_FALLBACK_RETRIES must be between 0 and 5".to_string());
        }

        if self.control_plane_fallback_backoff_ms < 10 || self.control_plane_fallback_backoff_ms > 2_000 {
            return Err(
                "CONTROL_PLANE_FALLBACK_BACKOFF_MS must be between 10 and 2000".to_string(),
            );
        }

        if self.data_plane_grpc_port == self.data_plane_metrics_port {
            return Err("DATA_PLANE_GRPC_PORT and DATA_PLANE_METRICS_PORT must be different".to_string());
        }

        if self.app_env == "production" && self.control_plane_grpc_host == "localhost" {
            return Err("CONTROL_PLANE_GRPC_HOST must not be localhost in production".to_string());
        }

        if self.app_env == "production"
            && (self.redis_url.contains("localhost") || self.redis_url.contains("127.0.0.1"))
        {
            return Err("REDIS_URL must not use localhost in production".to_string());
        }

        if self.app_env == "production" && !self.redis_url.starts_with("rediss://") {
            return Err("REDIS_URL must use rediss:// in production".to_string());
        }

        if let Some(endpoint) = &self.otel_exporter_otlp_endpoint {
            if !endpoint.starts_with("http://") && !endpoint.starts_with("https://") {
                return Err(
                    "OTEL_EXPORTER_OTLP_ENDPOINT must start with http:// or https://".to_string(),
                );
            }

            if self.app_env == "production" && endpoint.starts_with("http://") {
                return Err(
                    "OTEL_EXPORTER_OTLP_ENDPOINT must use https:// in production"
                        .to_string(),
                );
            }
        }

        if self.otel_service_name.is_empty() {
            return Err("OTEL_SERVICE_NAME must not be empty".to_string());
        }

        if !(0.0..=1.0).contains(&self.otel_traces_sampler_ratio) {
            return Err(
                "OTEL_TRACES_SAMPLER_RATIO must be between 0.0 and 1.0".to_string(),
            );
        }

        if self.otel_export_timeout_ms < 100 || self.otel_export_timeout_ms > 30_000 {
            return Err("OTEL_EXPORT_TIMEOUT_MS must be between 100 and 30000".to_string());
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::AppConfig;

    fn base() -> AppConfig {
        AppConfig {
            app_env: "development".to_string(),
            redis_url: "redis://localhost:6379".to_string(),
            control_plane_grpc_host: "localhost".to_string(),
            control_plane_grpc_port: 50051,
            control_plane_fallback_timeout_ms: 2000,
            data_plane_grpc_port: 50052,
            data_plane_metrics_port: 9090,
            control_plane_fallback_retries: 2,
            control_plane_fallback_backoff_ms: 100,
            otel_exporter_otlp_endpoint: None,
            otel_service_name: "authz-data-plane".to_string(),
            otel_traces_sampler_ratio: 1.0,
            otel_export_timeout_ms: 5000,
        }
    }

    #[test]
    fn rejects_same_ports() {
        let mut cfg = base();
        cfg.data_plane_metrics_port = cfg.data_plane_grpc_port;
        assert!(cfg.validate().is_err());
    }

    #[test]
    fn rejects_bad_timeout() {
        let mut cfg = base();
        cfg.control_plane_fallback_timeout_ms = 50;
        assert!(cfg.validate().is_err());
    }

    #[test]
    fn rejects_localhost_in_production() {
        let mut cfg = base();
        cfg.app_env = "production".to_string();
        assert!(cfg.validate().is_err());
    }

    #[test]
    fn accepts_non_local_production() {
        let mut cfg = base();
        cfg.app_env = "production".to_string();
        cfg.control_plane_grpc_host = "control-plane.internal".to_string();
        cfg.redis_url = "rediss://redis.internal:6379".to_string();
        assert!(cfg.validate().is_ok());
    }

    #[test]
    fn rejects_unknown_app_env() {
        let mut cfg = base();
        cfg.app_env = "prod".to_string();
        assert!(cfg.validate().is_err());
    }

    #[test]
    fn rejects_invalid_redis_scheme() {
        let mut cfg = base();
        cfg.redis_url = "http://redis.internal:6379".to_string();
        assert!(cfg.validate().is_err());
    }

    #[test]
    fn rejects_non_tls_redis_in_production() {
        let mut cfg = base();
        cfg.app_env = "production".to_string();
        cfg.control_plane_grpc_host = "control-plane.internal".to_string();
        cfg.redis_url = "redis://redis.internal:6379".to_string();
        assert!(cfg.validate().is_err());
    }

    #[test]
    fn rejects_invalid_otlp_endpoint_scheme() {
        let mut cfg = base();
        cfg.otel_exporter_otlp_endpoint = Some("grpc://otel-collector:4317".to_string());
        assert!(cfg.validate().is_err());
    }

    #[test]
    fn accepts_valid_otlp_endpoint_scheme() {
        let mut cfg = base();
        cfg.otel_exporter_otlp_endpoint = Some("http://otel-collector:4317".to_string());
        assert!(cfg.validate().is_ok());
    }

    #[test]
    fn rejects_empty_otel_service_name() {
        let mut cfg = base();
        cfg.otel_service_name = "".to_string();
        assert!(cfg.validate().is_err());
    }

    #[test]
    fn rejects_invalid_sampler_ratio() {
        let mut cfg = base();
        cfg.otel_traces_sampler_ratio = 1.5;
        assert!(cfg.validate().is_err());
    }

    #[test]
    fn accepts_zero_sampler_ratio() {
        let mut cfg = base();
        cfg.otel_traces_sampler_ratio = 0.0;
        assert!(cfg.validate().is_ok());
    }

    #[test]
    fn rejects_http_otlp_in_production() {
        let mut cfg = base();
        cfg.app_env = "production".to_string();
        cfg.control_plane_grpc_host = "control-plane.internal".to_string();
        cfg.redis_url = "rediss://redis.internal:6379".to_string();
        cfg.otel_exporter_otlp_endpoint = Some("http://otel-collector:4317".to_string());
        assert!(cfg.validate().is_err());
    }

    #[test]
    fn rejects_fallback_retries_too_high() {
        let mut cfg = base();
        cfg.control_plane_fallback_retries = 6;
        assert!(cfg.validate().is_err());
    }

    #[test]
    fn rejects_fallback_backoff_too_low() {
        let mut cfg = base();
        cfg.control_plane_fallback_backoff_ms = 5;
        assert!(cfg.validate().is_err());
    }

    #[test]
    fn rejects_otel_export_timeout_too_low() {
        let mut cfg = base();
        cfg.otel_export_timeout_ms = 50;
        assert!(cfg.validate().is_err());
    }

    #[test]
    fn accepts_otel_export_timeout_within_bounds() {
        let mut cfg = base();
        cfg.otel_export_timeout_ms = 5000;
        assert!(cfg.validate().is_ok());
    }
}
