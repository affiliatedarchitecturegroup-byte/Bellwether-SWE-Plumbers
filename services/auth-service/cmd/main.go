package main

import (
	"context"
	"log"
	"net/http"

	"github.com/bellwether-swe/auth-service/internal/config"
	"github.com/bellwether-swe/auth-service/internal/database"
	"github.com/bellwether-swe/auth-service/internal/handlers"
	"github.com/bellwether-swe/auth-service/internal/middleware"
	"github.com/bellwether-swe/auth-service/internal/repository"
	"github.com/bellwether-swe/auth-service/internal/service"
	"github.com/bellwether-swe/auth-service/pkg/jwt"
	"github.com/go-redis/redis/v8"
)

func main() {
	cfg := config.Load()

	// Initialize database connection
	db, err := database.Connect(cfg.DatabaseURL)
	if err != nil {
		log.Fatalf("Failed to connect to database: %v", err)
	}
	defer db.Close()

	// Initialize Redis connection
	rdb := redis.NewClient(&redis.Options{
		Addr: cfg.RedisURL,
	})
	defer rdb.Close()

	// Test Redis connection
	if err := rdb.Ping(context.Background()).Err(); err != nil {
		log.Fatalf("Redis connection failed: %v", err)
	}

	log.Println("Connected to database and Redis")

	// Set JWT secret
	jwt.SetJWTSecret(cfg.JWTSecret)

	// Initialize repository and service
	userRepo := repository.NewUserRepository(db)
	authService := service.NewAuthService(userRepo, cfg.JWTSecret)

	// Create handlers
	authHandler := handlers.NewAuthHandler(authService)

	// Setup routes
	mux := http.NewServeMux()

	// Public routes
	mux.HandleFunc("POST /api/v1/auth/register", authHandler.Register)
	mux.HandleFunc("POST /api/v1/auth/login", authHandler.Login)

	// Protected routes
	protected := middleware.AuthMiddleware(mux)
	mux.HandleFunc("GET /api/v1/auth/me", authHandler.GetProfile)
	mux.HandleFunc("POST /api/v1/auth/refresh", authHandler.RefreshToken)
	mux.HandleFunc("POST /api/v1/auth/logout", authHandler.Logout)

	log.Printf("Auth service starting on port %s", cfg.Port)
	log.Fatal(http.ListenAndServe(":"+cfg.Port, protected))
}