package security

import (
	"net/http"
	"sync/atomic"
)
	"github.com/go-chi/chi/v5/middleware"
	"go.uber.org/zap"

const adminAPIKeyHeader = "X-Admin-API-Key"

var adminAuthRequestsTotal atomic.Int64
var adminAuthDeniedTotal atomic.Int64

// APIKeyAuthMiddleware protects administrative REST endpoints.
// If expectedKey is empty, middleware is disabled to preserve local developer experience.
func APIKeyAuthMiddleware(expectedKey string, log *zap.Logger) func(http.Handler) http.Handler {
	return func(next http.Handler) http.Handler {
		return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
			adminAuthRequestsTotal.Add(1)
			reqID := middleware.GetReqID(r.Context())

			if expectedKey == "" {
				if log != nil {
					log.Info("Admin API auth bypassed",
						zap.String("req_id", reqID),
						zap.String("reason", "disabled"),
						zap.String("method", r.Method),
						zap.String("path", r.URL.Path),
					)
				}
				next.ServeHTTP(w, r)
				return
			}

			providedKey := r.Header.Get(adminAPIKeyHeader)
			if providedKey == "" {
				adminAuthDeniedTotal.Add(1)
				if log != nil {
					log.Warn("Admin API auth denied",
						zap.String("req_id", reqID),
						zap.String("reason", "missing_key"),
						zap.String("method", r.Method),
						zap.String("path", r.URL.Path),
					)
				}
				http.Error(w, "Unauthorized", http.StatusUnauthorized)
				return
			}

			if providedKey != expectedKey {
				adminAuthDeniedTotal.Add(1)
				if log != nil {
					log.Warn("Admin API auth denied",
						zap.String("req_id", reqID),
						zap.String("reason", "invalid_key"),
						zap.String("method", r.Method),
						zap.String("path", r.URL.Path),
					)
				}
				http.Error(w, "Unauthorized", http.StatusUnauthorized)
				return
			}

			if log != nil {
				log.Info("Admin API auth granted",
					zap.String("req_id", reqID),
					zap.String("reason", "authorized"),
					zap.String("method", r.Method),
					zap.String("path", r.URL.Path),
				)
			}

			next.ServeHTTP(w, r)
		})
	}
}

func AuthMetricsSnapshot() (requestsTotal int64, deniedTotal int64) {
	return adminAuthRequestsTotal.Load(), adminAuthDeniedTotal.Load()
}
