package rbac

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
	r.Post("/", h.createRole)
	r.Post("/{roleID}/permissions", h.addPermission)
	return r
}

func (h *Handler) createRole(w http.ResponseWriter, r *http.Request) {
	var req CreateRoleRequest
	if decodeErr := httpx.DecodeJSONBody(w, r, &req, maxRequestBodyBytes); decodeErr != nil {
		httpx.WriteError(w, r, decodeErr.Status, decodeErr.Code, decodeErr.Message)
		return
	}

	if err := h.svc.CreateRole(r.Context(), req); err != nil {
		httpx.WriteError(w, r, http.StatusInternalServerError, "role_create_failed", "Failed to create role")
		return
	}

	httpx.WriteJSON(w, http.StatusCreated, map[string]string{
		"status": "created",
		"id":     req.ID,
	})
}

func (h *Handler) addPermission(w http.ResponseWriter, r *http.Request) {
	var req AddPermissionRequest
	if decodeErr := httpx.DecodeJSONBody(w, r, &req, maxRequestBodyBytes); decodeErr != nil {
		httpx.WriteError(w, r, decodeErr.Status, decodeErr.Code, decodeErr.Message)
		return
	}

	req.RoleID = chi.URLParam(r, "roleID")

	if err := h.svc.AddPermission(r.Context(), req); err != nil {
		httpx.WriteError(w, r, http.StatusInternalServerError, "permission_add_failed", "Failed to add permission")
		return
	}

	httpx.WriteJSON(w, http.StatusCreated, map[string]string{
		"status":  "created",
		"role_id": req.RoleID,
	})
}
