package rbac

import (
	"context"
	"fmt"
)

type Service interface {
	CreateRole(ctx context.Context, req CreateRoleRequest) error
	AddPermission(ctx context.Context, req AddPermissionRequest) error
}

type svcImpl struct {
	repo Repository
}

func NewService(repo Repository) Service {
	return &svcImpl{repo: repo}
}

type CreateRoleRequest struct {
	ID       string `json:"id"`
	TenantID string `json:"tenant_id"`
	Name     string `json:"name"`
}

func (s *svcImpl) CreateRole(ctx context.Context, req CreateRoleRequest) error {
	if req.ID == "" || req.TenantID == "" || req.Name == "" {
		return fmt.Errorf("id, tenant_id, and name are required")
	}

	role := Role{
		ID:       req.ID,
		TenantID: req.TenantID,
		Name:     req.Name,
	}

	return s.repo.CreateRole(ctx, role)
}

type AddPermissionRequest struct {
	RoleID   string `json:"role_id"`
	Resource string `json:"resource"`
	Action   string `json:"action"`
}

func (s *svcImpl) AddPermission(ctx context.Context, req AddPermissionRequest) error {
	if req.RoleID == "" || req.Resource == "" || req.Action == "" {
		return fmt.Errorf("role_id, resource, and action are required")
	}

	perm := RolePermission{
		RoleID:   req.RoleID,
		Resource: req.Resource,
		Action:   req.Action,
	}

	return s.repo.AddPermission(ctx, perm)
}
