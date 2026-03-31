package main

import (
	"context"
	"errors"
	"net"
	"net/http"
	"os"
	"os/signal"
	"syscall"
	"time"

	"github.com/authz-engine/control-plane/internal/core/config"
	"github.com/authz-engine/control-plane/internal/core/db"
	"github.com/authz-engine/control-plane/internal/core/health"
	"github.com/authz-engine/control-plane/internal/core/logger"
	"github.com/authz-engine/control-plane/internal/core/security"
	"github.com/authz-engine/control-plane/internal/modules/abac"
	"github.com/authz-engine/control-plane/internal/modules/rbac"
	"github.com/authz-engine/control-plane/internal/modules/tenant"
	"github.com/go-chi/chi/v5"
	"github.com/go-chi/chi/v5/middleware"
	"github.com/redis/go-redis/v9"
	"go.uber.org/zap"
	"google.golang.org/grpc"
)

func main() {
	// 1. Load Config
	cfg := config.Load()

	// 2. Initialize Logger
	log := logger.Init(cfg.AppEnv)
	defer log.Sync()

	if cfg.AppEnv == "production" && cfg.AdminAPIKey == "" {
		log.Fatal("ADMIN_API_KEY must be provided in production")
	}

	if cfg.AdminAPIKey == "" {
		log.Warn("ADMIN_API_KEY is not set; admin REST API authentication is disabled")
	}

	// 3. Connect to PostgreSQL
	pool, err := db.NewNeonPool(context.Background(), cfg.DatabaseURL)
	if err != nil {
		log.Fatal("Failed to connect to Neon/Postgres", zap.Error(err))
	}
	defer pool.Close()

	// 4. Run Automigrations
	if err := db.RunMigrations(cfg.DatabaseURL); err != nil {
		log.Fatal("Database migration failed", zap.Error(err))
	}

	// 5. Connect to Redis (L2 Cache Pub/Sub target)
	rdb := redis.NewClient(&redis.Options{
		Addr: cfg.RedisURL,
	})
	if err := rdb.Ping(context.Background()).Err(); err != nil {
		log.Fatal("Failed to connect to Redis", zap.Error(err))
	}
	defer rdb.Close()

	// 6. Initialize Modules (Router -> Service -> Repository)
	// Tenant
	tenantRepo := tenant.NewRepository(pool)
	tenantSvc := tenant.NewService(tenantRepo)
	tenantHandler := tenant.NewHandler(tenantSvc)

	// RBAC
	rbacRepo := rbac.NewRepository(pool)
	rbacSvc := rbac.NewService(rbacRepo)
	rbacHandler := rbac.NewHandler(rbacSvc)

	// ABAC
	abacRepo := abac.NewRepository(pool)
	abacSvc := abac.NewService(abacRepo, rdb)
	abacHandler := abac.NewHandler(abacSvc)
	abacGrpcServer := abac.NewGrpcServer(abacSvc)

	// 7. Setup REST Router (chi)
	r := chi.NewRouter()
	r.Use(middleware.RequestID) // Generates X-Request-ID
	r.Use(middleware.RealIP)
	r.Use(middleware.Throttle(200))
	r.Use(middleware.Timeout(30 * time.Second))
	r.Use(security.HeadersMiddleware)
	r.Use(logger.Middleware(log)) // Custom zap middleware logging request ID
	r.Use(middleware.Recoverer)
	r.Get("/health", health.LivenessHandler())
	r.Get("/ready", health.ReadinessHandler(pool, rdb))
	r.Get("/metrics", security.MetricsHandler)

	r.Route("/api/v1", func(r chi.Router) {
		r.Use(security.APIKeyAuthMiddleware(cfg.AdminAPIKey, log))
		r.Mount("/tenants", tenantHandler.Routes())
		r.Mount("/roles", rbacHandler.Routes())
		r.Mount("/policies", abacHandler.Routes())
	})

	// 8. Start gRPC Server
	grpcServer := grpc.NewServer()
	abacGrpcServer.Register(grpcServer)

	grpcListener, err := net.Listen("tcp", ":"+cfg.GRPCPort)
	if err != nil {
		log.Fatal("Failed to listen for gRPC", zap.Error(err))
	}

	go func() {
		log.Info("Starting gRPC Server", zap.String("port", cfg.GRPCPort))
		if err := grpcServer.Serve(grpcListener); err != nil {
			log.Fatal("gRPC Server failed", zap.Error(err))
		}
	}()

	// 9. Start HTTP Server
	httpSrv := &http.Server{
		Addr:    ":" + cfg.HTTPPort,
		Handler: r,
	}

	go func() {
		log.Info("Starting HTTP Server", zap.String("port", cfg.HTTPPort))
		if err := httpSrv.ListenAndServe(); err != nil && !errors.Is(err, http.ErrServerClosed) {
			log.Fatal("HTTP Server failed", zap.Error(err))
		}
	}()

	// 10. Graceful Shutdown (Listen for SIGINT/SIGTERM)
	quit := make(chan os.Signal, 1)
	signal.Notify(quit, syscall.SIGINT, syscall.SIGTERM)
	<-quit
	log.Info("Shutting down servers...")

	ctx, cancel := context.WithTimeout(context.Background(), 10*time.Second)
	defer cancel()

	// Shutdown HTTP
	if err := httpSrv.Shutdown(ctx); err != nil {
		log.Error("HTTP Server forced to shutdown", zap.Error(err))
	}

	// Shutdown gRPC cleanly
	grpcServer.GracefulStop()

	log.Info("Servers exited cleanly")
}
