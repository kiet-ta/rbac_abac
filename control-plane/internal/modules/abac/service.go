package abac

import (
	"context"
	"encoding/json"
	"fmt"

	"github.com/redis/go-redis/v9"
)

type Service interface {
	CreatePolicy(ctx context.Context, req CreatePolicyRequest) error
	GetPolicy(ctx context.Context, id string) (*Policy, error)
	DeletePolicy(ctx context.Context, id string) error
}

type svcImpl struct {
	repo Repository
	rdb  *redis.Client
}

func NewService(repo Repository, rdb *redis.Client) Service {
	return &svcImpl{repo: repo, rdb: rdb}
}

type CreatePolicyRequest struct {
	ID           string          `json:"id"`
	TenantID     string          `json:"tenant_id"`
	Resource     string          `json:"resource"`
	Action       string          `json:"action"`
	ConditionAST json.RawMessage `json:"condition_ast"` // validate it is valid JSON
	Priority     int             `json:"priority"`
}

func (s *svcImpl) CreatePolicy(ctx context.Context, req CreatePolicyRequest) error {
	if req.ID == "" || req.TenantID == "" {
		return fmt.Errorf("id and tenant_id are required")
	}

	p := Policy{
		ID:           req.ID,
		TenantID:     req.TenantID,
		Resource:     req.Resource,
		Action:       req.Action,
		ConditionAST: string(req.ConditionAST),
		Priority:     req.Priority,
	}

	if err := s.repo.Create(ctx, p); err != nil {
		return err
	}

	// PUBLISH Invalidation Event to Redis
	event := map[string]string{"policy_id": p.ID}
	eventJSON, err := json.Marshal(event)
	if err != nil {
		return fmt.Errorf("failed to marshal invalidation event: %w", err)
	}

	if err := s.rdb.Publish(ctx, "authz:cache_invalidation", eventJSON).Err(); err != nil {
		return fmt.Errorf("failed to publish invalidation event: %w", err)
	}

	return nil
}

func (s *svcImpl) GetPolicy(ctx context.Context, id string) (*Policy, error) {
	return s.repo.GetByID(ctx, id)
}

func (s *svcImpl) DeletePolicy(ctx context.Context, id string) error {
	if err := s.repo.Delete(ctx, id); err != nil {
		return err
	}

	// PUBLISH Invalidation Event to Redis
	event := map[string]string{"policy_id": id}
	eventJSON, err := json.Marshal(event)
	if err != nil {
		return fmt.Errorf("failed to marshal invalidation event: %w", err)
	}

	if err := s.rdb.Publish(ctx, "authz:cache_invalidation", eventJSON).Err(); err != nil {
		return fmt.Errorf("failed to publish invalidation event: %w", err)
	}

	return nil
}
