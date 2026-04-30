package handlers

import (
	"database/sql"
	"encoding/json"
	"net/http"
	"strings"

	"github.com/bellwether-swe/notification-service/internal/models"
	"github.com/go-redis/redis/v8"
	"github.com/google/uuid"
)

type NotificationHandler struct {
	db  *sql.DB
	rdb *redis.Client
}

func NewNotificationHandler(db *sql.DB, rdb *redis.Client) *NotificationHandler {
	return &NotificationHandler{db: db, rdb: rdb}
}

func (h *NotificationHandler) SendNotification(w http.ResponseWriter, r *http.Request) {
	var req models.SendNotificationRequest
	if err := json.NewDecoder(r.Body).Decode(&req); err != nil {
		http.Error(w, "Invalid request body", http.StatusBadRequest)
		return
	}

	// Validate request
	if req.UserID == uuid.Nil {
		http.Error(w, "user_id is required", http.StatusBadRequest)
		return
	}

	if len(req.Channels) == 0 {
		http.Error(w, "at least one channel is required", http.StatusBadRequest)
		return
	}

	if req.Title == "" || req.Message == "" {
		http.Error(w, "title and message are required", http.StatusBadRequest)
		return
	}

	// Set default priority if not provided
	if req.Priority == "" {
		req.Priority = models.PriorityNormal
	}

	// Create notifications for each channel
	var notifications []models.Notification
	for _, channel := range req.Channels {
		notification := models.Notification{
			ID:       uuid.New(),
			UserID:   req.UserID,
			Type:     req.Type,
			Channel:  channel,
			Title:    req.Title,
			Message:  req.Message,
			Status:   models.StatusPending,
			Priority: req.Priority,
			Metadata: req.Metadata,
		}
		notifications = append(notifications, notification)
	}

	// TODO: Save to database
	// TODO: Queue for sending via Redis
	// TODO: Send immediate notifications

	response := map[string]interface{}{
		"message":        "Notifications queued successfully",
		"notifications":  len(notifications),
		"channels":       req.Channels,
	}

	w.Header().Set("Content-Type", "application/json")
	json.NewEncoder(w).Encode(response)
}

func (h *NotificationHandler) GetNotificationStatus(w http.ResponseWriter, r *http.Request) {
	// Extract ID from URL path
	pathParts := strings.Split(r.URL.Path, "/")
	if len(pathParts) < 5 {
		http.Error(w, "Invalid URL", http.StatusBadRequest)
		return
	}

	idStr := pathParts[len(pathParts)-1]
	id, err := uuid.Parse(idStr)
	if err != nil {
		http.Error(w, "Invalid notification ID", http.StatusBadRequest)
		return
	}

	// TODO: Fetch notification from database

	response := map[string]interface{}{
		"id":     id,
		"status": "Status lookup - implementation pending",
	}

	w.Header().Set("Content-Type", "application/json")
	json.NewEncoder(w).Encode(response)
}