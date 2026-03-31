package tenant

import (
	"context"

	"github.com/jackc/pgx/v5/pgxpool"
)

type Tenant struct {
	ID        string `json:"id"`
	Name      string `json:"name"`
	Status    string `json:"status"`
	CreatedAt string `json:"created_at"`
}

type Repository interface {
	Create(ctx context.Context, t Tenant) error
	GetByID(ctx context.Context, id string) (*Tenant, error)
}

type repoImpl struct {
	db *pgxpool.Pool
}

func NewRepository(db *pgxpool.Pool) Repository {
	return &repoImpl{db: db}
}

func (r *repoImpl) Create(ctx context.Context, t Tenant) error {
	_, err := r.db.Exec(ctx,
		"INSERT INTO tenants (id, name, status, created_at) VALUES ($1, $2, $3, NOW())",
		t.ID, t.Name, t.Status,
	)
	return err
}

func (r *repoImpl) GetByID(ctx context.Context, id string) (*Tenant, error) {
	var t Tenant
	err := r.db.QueryRow(ctx, "SELECT id, name, status, created_at FROM tenants WHERE id = $1", id).Scan(
		&t.ID, &t.Name, &t.Status, &t.CreatedAt,
	)
	if err != nil {
		return nil, err
	}
	return &t, err
}
