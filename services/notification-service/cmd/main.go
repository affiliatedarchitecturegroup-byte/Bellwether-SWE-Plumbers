package main

import (
	"context"
	"database/sql"
	"log"
	"net/http"

	"github.com/bellwether-swe/notification-service/internal/config"
	"github.com/bellwether-swe/notification-service/internal/handlers"
	"github.com/go-redis/redis/v8"
	_ "github.com/lib/pq"
)

func main() {
	cfg := config.Load()

	// Initialize database connection
	db, err := sql.Open("postgres", cfg.DatabaseURL)
	if err != nil {
		log.Fatalf("Failed to connect to database: %v", err)
	}
	defer db.Close()

	// Initialize Redis connection
	rdb := redis.NewClient(&redis.Options{
		Addr: cfg.RedisURL,
	})
	defer rdb.Close()

	// Test connections
	if err := db.Ping(); err != nil {
		log.Fatalf("Database connection failed: %v", err)
	}

	if err := rdb.Ping(ctx.Background()).Err(); err != nil {
		log.Fatalf("Redis connection failed: %v", err)
	}

	log.Println("Connected to database and Redis")

	// Initialize handlers
	notificationHandler := handlers.NewNotificationHandler(db, rdb)

	// Setup routes
	mux := http.NewServeMux()

	// Public routes
	mux.HandleFunc("POST /api/v1/notifications/send", notificationHandler.SendNotification)
	mux.HandleFunc("GET /api/v1/notifications/status/", notificationHandler.GetNotificationStatus)

	// Health check
	mux.HandleFunc("GET /health", func(w http.ResponseWriter, r *http.Request) {
		w.WriteHeader(http.StatusOK)
		w.Write([]byte("Notification service is healthy"))
	})

	log.Printf("Notification service starting on port %s", cfg.Port)
	log.Fatal(http.ListenAndServe(":"+cfg.Port, mux))
}