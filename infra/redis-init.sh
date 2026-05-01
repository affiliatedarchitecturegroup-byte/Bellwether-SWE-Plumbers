# Redis Initialization Script
# Run this script to set up Redis data structures for the platform

# Notification queues
SADD notification:channels email sms push in_app
SADD notification:providers sendgrid twilio fcm smtp

# Rate limiting keys (examples)
SET rate_limit:global:minute 1000
SET rate_limit:global:hour 10000

# Session storage (TTL examples)
# SETEX session:user:123 3600 "session_data_json"

# Cache keys structure
# SET cache:product:123 "product_data_json"
# SET cache:user:profile:123 "profile_data_json"

# Job queues (examples)
# LPUSH job_queue:dispatch "job_data_json"
# LPUSH job_queue:notification "notification_data_json"

# Leaderboard/sorting (examples)
# ZADD leaderboard:technician_rating 4.8 "tech-001"
# ZADD leaderboard:technician_rating 4.9 "tech-002"

echo "Redis data structures initialized"