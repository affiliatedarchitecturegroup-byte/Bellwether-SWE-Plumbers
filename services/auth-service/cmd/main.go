package main

import (
	"log"
	"net/http"

	"github.com/bellwether-swe/auth-service/internal/config"
	"github.com/bellwether-swe/auth-service/internal/handlers"
	"github.com/bellwether-swe/auth-service/internal/middleware"
)

func main() {
	cfg := config.Load()

	// Initialize database connection
	// TODO: Add database initialization

	// Create handlers
	authHandler := handlers.NewAuthHandler()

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