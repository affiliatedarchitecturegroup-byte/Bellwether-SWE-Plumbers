# Messaging Service

Bellwether SWE Plumbers real-time messaging and collaboration service.

## Overview

The messaging service provides Slack-like real-time communication with channels, direct messages, threads, and presence indicators. Built with Elixir and Phoenix, it uses Phoenix Channels for WebSocket communication and PostgreSQL for message persistence.

## Architecture

- **Language**: Elixir 1.17+
- **Framework**: Phoenix 1.7
- **Database**: PostgreSQL (messaging_db)
- **ORM**: Ecto
- **Real-time**: Phoenix Channels
- **PubSub**: Phoenix PubSub

## Features

- **Channels**: Public, private, and direct message channels
- **Real-time messaging**: WebSocket-based instant communication
- **Threads**: Message threading and replies
- **Presence**: Online/offline status and typing indicators
- **File sharing**: Message attachments
- **Message history**: Persistent message storage
- **Search**: Message search and filtering
- **Notifications**: Push notifications for mentions

## Core Entities

### Channel
- Container for messages (public/private/direct)
- Workspace-based organization
- Archive/unarchive functionality
- Member management

### Message
- Text content with rich formatting
- File attachments
- Thread support (parent/child relationships)
- Edit history
- Delivery status

### User Presence
- Online/offline status
- Last seen timestamps
- Typing indicators
- Device tracking

## API Endpoints

### Channels

- `GET /api/v1/channels` - List channels
- `POST /api/v1/channels` - Create channel
- `GET /api/v1/channels/:id` - Get channel details
- `PUT /api/v1/channels/:id` - Update channel
- `DELETE /api/v1/channels/:id` - Delete channel

### Messages

- `GET /api/v1/messages` - List messages
- `POST /api/v1/messages` - Send message
- `GET /api/v1/messages/:id` - Get message details
- `PUT /api/v1/messages/:id` - Edit message
- `DELETE /api/v1/messages/:id` - Delete message
- `GET /api/v1/channels/:channel_id/messages` - Get channel messages
- `GET /api/v1/direct-messages/:user_id_1/:user_id_2` - Get DM messages

## WebSocket Events

### Channel Events

```javascript
// Join channel
socket.join("channel:" + channelId)

// Send message
socket.push("new_message", { content: "Hello!", channel_id: channelId })

// Receive message
socket.on("new_message", (message) => {
  console.log("New message:", message)
})

// Typing indicator
socket.push("typing:start", { channel_id: channelId })
socket.push("typing:stop", { channel_id: channelId })
```

### Direct Message Events

```javascript
// Join DM channel
socket.join("dm:" + userId)

// Send DM
socket.push("direct_message", {
  content: "Hi there!",
  recipient_id: userId
})
```

## Environment Variables

| Variable | Default | Description |
|----------|---------|-------------|
| `PORT` | 8088 | Service port |
| `DATABASE_URL` | postgres://bellwether:bellwether123@localhost:5432/messaging_db | PostgreSQL connection |
| `MIX_ENV` | dev | Environment (dev/prod) |
| `SECRET_KEY_BASE` | your-secret-key-base | Phoenix secret key |

## Development

```bash
# Install dependencies
pnpm nx deps messaging-service

# Run service
pnpm nx serve messaging-service

# Run tests
pnpm nx test messaging-service

# Format code
pnpm nx lint messaging-service
```

## Database Schema

```sql
-- Channels table
CREATE TYPE channel_type AS ENUM ('public', 'private', 'direct');

CREATE TABLE channels (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(80) NOT NULL,
    description TEXT,
    channel_type channel_type NOT NULL,
    workspace_id UUID NOT NULL,
    creator_id UUID NOT NULL,
    is_archived BOOLEAN DEFAULT false,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    UNIQUE(workspace_id, name)
);

-- Messages table
CREATE TYPE message_type AS ENUM ('text', 'file', 'system');

CREATE TABLE messages (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    content TEXT NOT NULL,
    message_type message_type NOT NULL DEFAULT 'text',
    sender_id UUID NOT NULL,
    channel_id UUID,
    recipient_id UUID,
    parent_message_id UUID,
    metadata JSONB DEFAULT '{}',
    is_edited BOOLEAN DEFAULT false,
    edited_at TIMESTAMP WITH TIME ZONE,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    CHECK (channel_id IS NOT NULL OR recipient_id IS NOT NULL)
);

-- Indexes
CREATE INDEX idx_channels_workspace_id ON channels(workspace_id);
CREATE INDEX idx_channels_creator_id ON channels(creator_id);
CREATE INDEX idx_messages_sender_id ON messages(sender_id);
CREATE INDEX idx_messages_channel_id ON messages(channel_id);
CREATE INDEX idx_messages_recipient_id ON messages(recipient_id);
CREATE INDEX idx_messages_parent_message_id ON messages(parent_message_id);
CREATE INDEX idx_messages_created_at ON messages(created_at);
```

## API Examples

### Create Channel

```json
POST /api/v1/channels
{
  "name": "kitchen-renovations",
  "description": "Discussion about kitchen renovation projects",
  "channel_type": "public",
  "workspace_id": "550e8400-e29b-41d4-a716-446655440000",
  "creator_id": "550e8400-e29b-41d4-a716-446655440001"
}
```

### Send Message

```json
POST /api/v1/messages
{
  "content": "The new countertop samples arrived today!",
  "message_type": "text",
  "sender_id": "550e8400-e29b-41d4-a716-446655440001",
  "channel_id": "550e8400-e29b-41d4-a716-446655440002",
  "metadata": {
    "attachments": []
  }
}
```

### Get Channel Messages

```bash
GET /api/v1/channels/550e8400-e29b-41d4-a716-446655440002/messages
```

## Real-time Features

### Presence Tracking

```elixir
# Track user presence
MessagingServiceWeb.Presence.track(socket, user_id, %{
  online_at: DateTime.utc_now(),
  device: "web"
})

# List online users
presence = MessagingServiceWeb.Presence.list("channel:" <> channel_id)
```

### Message Broadcasting

```elixir
# Broadcast to channel
MessagingServiceWeb.Endpoint.broadcast!(
  "channel:" <> channel_id,
  "new_message",
  message
)

# Broadcast to user
MessagingServiceWeb.Endpoint.broadcast!(
  "user:" <> user_id,
  "notification",
  notification
)
```

## Channel Types

### Public Channels
- Visible to all workspace members
- Join/leave freely
- Message history accessible

### Private Channels
- Invitation-only
- Restricted membership
- Private message history

### Direct Messages
- One-on-one conversations
- No channel structure
- End-to-end message threading

## Message Features

### Threading
- Reply to specific messages
- Threaded conversation view
- Parent/child message relationships

### File Attachments
- Image, document, and file uploads
- Cloud storage integration
- Attachment metadata

### Rich Text
- Markdown support
- @mentions and #channels
- Emoji reactions

### Message History
- Unlimited message history
- Full-text search
- Message export capabilities

## Security Features

- Channel access control
- Message encryption at rest
- User authentication via JWT
- Rate limiting on API endpoints
- Input validation and sanitization

## Integration Points

- **auth-service**: User authentication and permissions
- **user-service**: User profiles and presence
- **workflow-service**: Project-related channels
- **notification-service**: Message notifications
- **file-service**: File attachment handling

## Future Enhancements

- Voice messages and calls
- Screen sharing
- Message reactions and polls
- Advanced search with filters
- Message scheduling
- Integration with external tools (Slack, Teams)
- Mobile push notifications
- Message translation
- Advanced moderation tools