package rbac

import (
	"context"

	"github.com/jackc/pgx/v5/pgxpool"
)

type Role struct {
	ID       string `json:"id"`
	TenantID string `json:"tenant_id"`
	Name     string `json:"name"`
}

type RolePermission struct {
	RoleID   string `json:"role_id"`
	Resource string `json:"resource"`
	Action   string `json:"action"`
}

type Repository interface {
	CreateRole(ctx context.Context, role Role) error
	AddPermission(ctx context.Context, perm RolePermission) error
	GetRolePermissions(ctx context.Context, roleID string) ([]RolePermission, error)
}

type repoImpl struct {
	db *pgxpool.Pool
}

func NewRepository(db *pgxpool.Pool) Repository {
	return &repoImpl{db: db}
}

func (r *repoImpl) CreateRole(ctx context.Context, role Role) error {
	_, err := r.db.Exec(ctx,
		"INSERT INTO roles (id, tenant_id, name) VALUES ($1, $2, $3)",
		role.ID, role.TenantID, role.Name,
	)
	return err
}

func (r *repoImpl) AddPermission(ctx context.Context, perm RolePermission) error {
	_, err := r.db.Exec(ctx,
		"INSERT INTO role_permissions (role_id, resource, action) VALUES ($1, $2, $3)",
		perm.RoleID, perm.Resource, perm.Action,
	)
	return err
}

func (r *repoImpl) GetRolePermissions(ctx context.Context, roleID string) ([]RolePermission, error) {
	rows, err := r.db.Query(ctx, "SELECT role_id, resource, action FROM role_permissions WHERE role_id = $1", roleID)
	if err != nil {
		return nil, err
	}
	defer rows.Close()

	var perms []RolePermission
	for rows.Next() {
		var p RolePermission
		if err := rows.Scan(&p.RoleID, &p.Resource, &p.Action); err != nil {
			return nil, err
		}
		perms = append(perms, p)
	}
	return perms, nil
}
