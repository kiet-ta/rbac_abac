package tenant

import (
	"context"
	"fmt"
)

type Service interface {
	CreateTenant(ctx context.Context, req CreateTenantRequest) error
	GetTenant(ctx context.Context, id string) (*Tenant, error)
}

type svcImpl struct {
	repo Repository
}

func NewService(repo Repository) Service {
	return &svcImpl{repo: repo}
}

type CreateTenantRequest struct {
	ID   string `json:"id"`
	Name string `json:"name"`
}

func (s *svcImpl) CreateTenant(ctx context.Context, req CreateTenantRequest) error {
	if req.ID == "" || req.Name == "" {
		return fmt.Errorf("ID and Name are required")
	}

	t := Tenant{
		ID:     req.ID,
		Name:   req.Name,
		Status: "active",
	}

	return s.repo.Create(ctx, t)
}

func (s *svcImpl) GetTenant(ctx context.Context, id string) (*Tenant, error) {
	return s.repo.GetByID(ctx, id)
}
