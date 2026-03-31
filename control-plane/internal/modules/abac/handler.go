package abac

import (
	"net/http"

	"github.com/authz-engine/control-plane/internal/core/httpx"
	"github.com/go-chi/chi/v5"
)

const maxRequestBodyBytes int64 = 2 << 20 // 2 MiB

type Handler struct {
	svc Service
}

func NewHandler(svc Service) *Handler {
	return &Handler{svc: svc}
}

func (h *Handler) Routes() chi.Router {
	r := chi.NewRouter()
	r.Post("/", h.createPolicy)
	r.Get("/{policyID}", h.getPolicy)
	r.Delete("/{policyID}", h.deletePolicy)
	return r
}

func (h *Handler) createPolicy(w http.ResponseWriter, r *http.Request) {
	var req CreatePolicyRequest
	if decodeErr := httpx.DecodeJSONBody(w, r, &req, maxRequestBodyBytes); decodeErr != nil {
		httpx.WriteError(w, r, decodeErr.Status, decodeErr.Code, decodeErr.Message)
		return
	}

	if err := h.svc.CreatePolicy(r.Context(), req); err != nil {
		httpx.WriteError(w, r, http.StatusInternalServerError, "policy_create_failed", "Failed to create policy")
		return
	}

	httpx.WriteJSON(w, http.StatusCreated, map[string]string{
		"status": "created",
		"id":     req.ID,
	})
}

func (h *Handler) getPolicy(w http.ResponseWriter, r *http.Request) {
	id := chi.URLParam(r, "policyID")
	p, err := h.svc.GetPolicy(r.Context(), id)
	if err != nil {
		httpx.WriteError(w, r, http.StatusNotFound, "policy_not_found", "Policy not found")
		return
	}

	httpx.WriteJSON(w, http.StatusOK, p)
}

func (h *Handler) deletePolicy(w http.ResponseWriter, r *http.Request) {
	id := chi.URLParam(r, "policyID")
	if err := h.svc.DeletePolicy(r.Context(), id); err != nil {
		httpx.WriteError(w, r, http.StatusInternalServerError, "policy_delete_failed", "Failed to delete policy")
		return
	}
	httpx.WriteJSON(w, http.StatusOK, map[string]string{
		"status": "deleted",
		"id":     id,
	})
}
