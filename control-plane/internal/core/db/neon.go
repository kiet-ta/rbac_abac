package db

import (
	"context"

	"github.com/jackc/pgx/v5/pgxpool"
)

// NewNeonPool creates a new connection pool for PostgreSQL/Neon database.
// Neon behaves largely like standard Postgres but scaling to 0, pool handles reconnects well.
func NewNeonPool(ctx context.Context, connStr string) (*pgxpool.Pool, error) {
	config, err := pgxpool.ParseConfig(connStr)
	if err != nil {
		return nil, err
	}

	// Optimize for Serverless environment (e.g., Neon)
	// Don't keep too many idle connections open if scaling to 0
	config.MaxConns = 50
	config.MinConns = 1

	pool, err := pgxpool.NewWithConfig(ctx, config)
	if err != nil {
		return nil, err
	}

	// Immediate healthcheck
	if err := pool.Ping(ctx); err != nil {
		return nil, err
	}

	return pool, nil
}
