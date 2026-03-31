package tenant

import (
	"net/http"

	"github.com/authz-engine/control-plane/internal/core/httpx"
	"github.com/go-chi/chi/v5"
)

const maxRequestBodyBytes int64 = 1 << 20 // 1 MiB

type Handler struct {
	svc Service
}

func NewHandler(svc Service) *Handler {
	return &Handler{svc: svc}
}

func (h *Handler) Routes() chi.Router {
	r := chi.NewRouter()
	r.Post("/", h.create)
	r.Get("/{tenantID}", h.get)
	return r
}

func (h *Handler) create(w http.ResponseWriter, r *http.Request) {
	var req CreateTenantRequest
	if decodeErr := httpx.DecodeJSONBody(w, r, &req, maxRequestBodyBytes); decodeErr != nil {
		httpx.WriteError(w, r, decodeErr.Status, decodeErr.Code, decodeErr.Message)
		return
	}

	if err := h.svc.CreateTenant(r.Context(), req); err != nil {
		httpx.WriteError(w, r, http.StatusInternalServerError, "tenant_create_failed", "Failed to create tenant")
		return
	}

	httpx.WriteJSON(w, http.StatusCreated, map[string]string{
		"status": "created",
		"id":     req.ID,
	})
}

func (h *Handler) get(w http.ResponseWriter, r *http.Request) {
	id := chi.URLParam(r, "tenantID")
	t, err := h.svc.GetTenant(r.Context(), id)
	if err != nil {
		httpx.WriteError(w, r, http.StatusNotFound, "tenant_not_found", "Tenant not found")
		return
	}

	httpx.WriteJSON(w, http.StatusOK, t)
}
