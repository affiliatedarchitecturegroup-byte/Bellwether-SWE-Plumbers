package models

import (
	"time"

	"github.com/google/uuid"
)

type Notification struct {
	ID          uuid.UUID              `json:"id" db:"id"`
	UserID      uuid.UUID              `json:"user_id" db:"user_id"`
	Type        NotificationType       `json:"type" db:"type"`
	Channel     NotificationChannel    `json:"channel" db:"channel"`
	Title       string                 `json:"title" db:"title"`
	Message     string                 `json:"message" db:"message"`
	Status      NotificationStatus     `json:"status" db:"status"`
	Priority    NotificationPriority   `json:"priority" db:"priority"`
	Metadata    map[string]interface{} `json:"metadata" db:"metadata"`
	SentAt      *time.Time             `json:"sent_at" db:"sent_at"`
	DeliveredAt *time.Time             `json:"delivered_at" db:"delivered_at"`
	ReadAt      *time.Time             `json:"read_at" db:"read_at"`
	CreatedAt   time.Time              `json:"created_at" db:"created_at"`
	UpdatedAt   time.Time              `json:"updated_at" db:"updated_at"`
}

type NotificationType string

const (
	TypeJobAssigned     NotificationType = "job_assigned"
	TypeJobCompleted    NotificationType = "job_completed"
	TypeInvoiceSent     NotificationType = "invoice_sent"
	TypePaymentReceived NotificationType = "payment_received"
	TypeLowStock        NotificationType = "low_stock"
	TypeSystemAlert     NotificationType = "system_alert"
)

type NotificationChannel string

const (
	ChannelEmail NotificationChannel = "email"
	ChannelSMS   NotificationChannel = "sms"
	ChannelPush  NotificationChannel = "push"
	ChannelInApp NotificationChannel = "in_app"
)

type NotificationStatus string

const (
	StatusPending   NotificationStatus = "pending"
	StatusSent      NotificationStatus = "sent"
	StatusDelivered NotificationStatus = "delivered"
	StatusFailed    NotificationStatus = "failed"
	StatusRead      NotificationStatus = "read"
)

type NotificationPriority string

const (
	PriorityLow    NotificationPriority = "low"
	PriorityNormal NotificationPriority = "normal"
	PriorityHigh   NotificationPriority = "high"
	PriorityUrgent NotificationPriority = "urgent"
)

type SendNotificationRequest struct {
	UserID   uuid.UUID              `json:"user_id"`
	Type     NotificationType       `json:"type"`
	Channels []NotificationChannel  `json:"channels"`
	Title    string                 `json:"title"`
	Message  string                 `json:"message"`
	Priority NotificationPriority   `json:"priority,omitempty"`
	Metadata map[string]interface{} `json:"metadata,omitempty"`
}

type NotificationResponse struct {
	ID          uuid.UUID              `json:"id"`
	UserID      uuid.UUID              `json:"user_id"`
	Type        NotificationType       `json:"type"`
	Channel     NotificationChannel    `json:"channel"`
	Title       string                 `json:"title"`
	Message     string                 `json:"message"`
	Status      NotificationStatus     `json:"status"`
	Priority    NotificationPriority   `json:"priority"`
	Metadata    map[string]interface{} `json:"metadata"`
	SentAt      *time.Time             `json:"sent_at"`
	DeliveredAt *time.Time             `json:"delivered_at"`
	ReadAt      *time.Time             `json:"read_at"`
	CreatedAt   time.Time              `json:"created_at"`
	UpdatedAt   time.Time              `json:"updated_at"`
}

type NotificationTemplate struct {
	ID          uuid.UUID `json:"id" db:"id"`
	Name        string    `json:"name" db:"name"`
	Type        NotificationType `json:"type" db:"type"`
	Subject     string    `json:"subject" db:"subject"`
	Body        string    `json:"body" db:"body"`
	Variables   []string  `json:"variables" db:"variables"`
	IsActive    bool      `json:"is_active" db:"is_active"`
	CreatedAt   time.Time `json:"created_at" db:"created_at"`
	UpdatedAt   time.Time `json:"updated_at" db:"updated_at"`
}