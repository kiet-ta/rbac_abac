package config

import (
	"fmt"
	"log"

	"github.com/spf13/viper"
)

type AppConfig struct {
	DatabaseURL string `mapstructure:"DATABASE_URL"`
	RedisURL    string `mapstructure:"REDIS_URL"`
	HTTPPort    string `mapstructure:"CONTROL_PLANE_HTTP_PORT"`
	GRPCPort    string `mapstructure:"CONTROL_PLANE_GRPC_PORT"`
	AppEnv      string `mapstructure:"APP_ENV"`
	AdminAPIKey string `mapstructure:"ADMIN_API_KEY"`
}

func (c *AppConfig) Validate() error {
	if c.DatabaseURL == "" {
		return fmt.Errorf("DATABASE_URL is required")
	}

	if c.RedisURL == "" {
		return fmt.Errorf("REDIS_URL is required")
	}

	if c.HTTPPort == "" {
		return fmt.Errorf("CONTROL_PLANE_HTTP_PORT is required")
	}

	if c.GRPCPort == "" {
		return fmt.Errorf("CONTROL_PLANE_GRPC_PORT is required")
	}

	if c.AppEnv == "production" && c.AdminAPIKey == "" {
		return fmt.Errorf("ADMIN_API_KEY must be provided in production")
	}

	return nil
}

func Load() *AppConfig {
	viper.SetConfigFile(".env")
	viper.AutomaticEnv()

	// Set defaults
	viper.SetDefault("CONTROL_PLANE_HTTP_PORT", "8080")
	viper.SetDefault("CONTROL_PLANE_GRPC_PORT", "50051")
	viper.SetDefault("APP_ENV", "development")
	viper.SetDefault("REDIS_URL", "localhost:6379")

	if err := viper.ReadInConfig(); err != nil {
		log.Printf("Warning: .env file not found or unreadable: %v", err)
	}

	var cfg AppConfig
	if err := viper.Unmarshal(&cfg); err != nil {
		log.Fatalf("Failed to decode config: %v", err)
	}

	if err := cfg.Validate(); err != nil {
		log.Fatalf("Invalid config: %v", err)
	}

	return &cfg
}
