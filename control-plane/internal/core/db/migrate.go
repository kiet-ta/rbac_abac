package db

import (
	"fmt"

	"github.com/golang-migrate/migrate/v4"
	_ "github.com/golang-migrate/migrate/v4/database/postgres"
	_ "github.com/golang-migrate/migrate/v4/source/file"
)

// RunMigrations connects directly wrapping the golang-migrate engine.
// Requires the URL string: postgres://user:pass@host:port/dbname?sslmode=disable
func RunMigrations(databaseURL string) error {
	if databaseURL == "" {
		return fmt.Errorf("DATABASE_URL must be provided for migrations")
	}

	m, err := migrate.New(
		"file://internal/migrations",
		databaseURL,
	)
	if err != nil {
		return fmt.Errorf("could not instantiate migrate: %w", err)
	}

	// Execute migrations
	if err := m.Up(); err != nil && err != migrate.ErrNoChange {
		return fmt.Errorf("migrate up failed: %w", err)
	}

	return nil
}
