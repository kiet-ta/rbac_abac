package config

import (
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

	return &cfg
}
