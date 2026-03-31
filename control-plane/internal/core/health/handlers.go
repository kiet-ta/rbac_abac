package health

import (
	"context"
	"net/http"
	"time"

	"github.com/authz-engine/control-plane/internal/core/httpx"
	"github.com/jackc/pgx/v5/pgxpool"
	"github.com/redis/go-redis/v9"
)

type dependencyStatus struct {
	OK    bool   `json:"ok"`
	Error string `json:"error,omitempty"`
}

type readinessResponse struct {
	Service      string                      `json:"service"`
	Status       string                      `json:"status"`
	Dependencies map[string]dependencyStatus `json:"dependencies"`
}

type healthResponse struct {
	Service string `json:"service"`
	Status  string `json:"status"`
}

func LivenessHandler() http.HandlerFunc {
	return func(w http.ResponseWriter, _ *http.Request) {
		httpx.WriteJSON(w, http.StatusOK, healthResponse{
			Service: "authz-control-plane",
			Status:  "ok",
		})
	}
}

func ReadinessHandler(pool *pgxpool.Pool, rdb *redis.Client) http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		ctx, cancel := context.WithTimeout(r.Context(), 2*time.Second)
		defer cancel()

		deps := map[string]dependencyStatus{}
		ready := true

		if err := pool.Ping(ctx); err != nil {
			deps["postgres"] = dependencyStatus{OK: false, Error: "unreachable"}
			ready = false
		} else {
			deps["postgres"] = dependencyStatus{OK: true}
		}

		if err := rdb.Ping(ctx).Err(); err != nil {
			deps["redis"] = dependencyStatus{OK: false, Error: "unreachable"}
			ready = false
		} else {
			deps["redis"] = dependencyStatus{OK: true}
		}

		statusText := "ready"
		statusCode := http.StatusOK
		if !ready {
			statusText = "degraded"
			statusCode = http.StatusServiceUnavailable
		}

		httpx.WriteJSON(w, statusCode, readinessResponse{
			Service:      "authz-control-plane",
			Status:       statusText,
			Dependencies: deps,
		})
	}
}
