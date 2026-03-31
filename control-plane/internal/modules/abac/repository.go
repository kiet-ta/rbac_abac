package abac

import (
	"context"

	"github.com/jackc/pgx/v5/pgxpool"
)

type Policy struct {
	ID           string `json:"id"`
	TenantID     string `json:"tenant_id"`
	Resource     string `json:"resource"`
	Action       string `json:"action"`
	ConditionAST string `json:"condition_ast"` // Raw JSON string
	Priority     int    `json:"priority"`
}

type Repository interface {
	Create(ctx context.Context, p Policy) error
	GetByID(ctx context.Context, id string) (*Policy, error)
	Delete(ctx context.Context, id string) error
}

type repoImpl struct {
	db *pgxpool.Pool
}

func NewRepository(db *pgxpool.Pool) Repository {
	return &repoImpl{db: db}
}

func (r *repoImpl) Create(ctx context.Context, p Policy) error {
	_, err := r.db.Exec(ctx,
		`INSERT INTO policies (id, tenant_id, resource, action, condition_ast, priority) 
		VALUES ($1, $2, $3, $4, $5, $6)
		ON CONFLICT (id) DO UPDATE SET 
		resource = EXCLUDED.resource,
		action = EXCLUDED.action,
		condition_ast = EXCLUDED.condition_ast,
		priority = EXCLUDED.priority`,
		p.ID, p.TenantID, p.Resource, p.Action, p.ConditionAST, p.Priority,
	)
	return err
}

func (r *repoImpl) GetByID(ctx context.Context, id string) (*Policy, error) {
	var p Policy
	err := r.db.QueryRow(ctx, "SELECT id, tenant_id, resource, action, condition_ast::text, priority FROM policies WHERE id = $1", id).Scan(
		&p.ID, &p.TenantID, &p.Resource, &p.Action, &p.ConditionAST, &p.Priority,
	)
	if err != nil {
		return nil, err
	}
	return &p, nil
}

func (r *repoImpl) Delete(ctx context.Context, id string) error {
	_, err := r.db.Exec(ctx, "DELETE FROM policies WHERE id = $1", id)
	return err
}
