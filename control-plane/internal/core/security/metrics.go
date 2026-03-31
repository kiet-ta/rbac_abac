package security

import (
	"fmt"
	"net/http"
)

// MetricsHandler exposes lightweight Prometheus-compatible counters.
func MetricsHandler(w http.ResponseWriter, _ *http.Request) {
	requestsTotal, deniedTotal := AuthMetricsSnapshot()

	w.Header().Set("Content-Type", "text/plain; version=0.0.4")
	_, _ = fmt.Fprintf(w, "# HELP authz_control_plane_admin_auth_requests_total Total admin auth middleware checks\n")
	_, _ = fmt.Fprintf(w, "# TYPE authz_control_plane_admin_auth_requests_total counter\n")
	_, _ = fmt.Fprintf(w, "authz_control_plane_admin_auth_requests_total %d\n", requestsTotal)
	_, _ = fmt.Fprintf(w, "# HELP authz_control_plane_admin_auth_denied_total Total denied admin auth checks\n")
	_, _ = fmt.Fprintf(w, "# TYPE authz_control_plane_admin_auth_denied_total counter\n")
	_, _ = fmt.Fprintf(w, "authz_control_plane_admin_auth_denied_total %d\n", deniedTotal)
}
