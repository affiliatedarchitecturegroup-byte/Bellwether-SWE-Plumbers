# Workflow Service

Bellwether SWE Plumbers workflow and project management microservice.

## Overview

The workflow service provides comprehensive project management capabilities including Kanban boards, Gantt charts, task tracking, and automation. Built with Elixir and Phoenix, it uses PostgreSQL for data persistence and provides real-time collaboration features.

## Architecture

- **Language**: Elixir 1.17+
- **Framework**: Phoenix 1.7
- **Database**: PostgreSQL (workflow_db)
- **ORM**: Ecto
- **Real-time**: Phoenix Channels
- **Validation**: Ecto changesets

## Features

- **Boards**: Project containers with customizable settings
- **Groups**: Sections within boards (e.g., "To Do", "In Progress")
- **Items**: Tasks with assignees, due dates, priorities, and custom fields
- **Views**: Kanban, List, Calendar, Timeline/Gantt
- **Automations**: Trigger-action workflows
- **Real-time Updates**: Live collaboration via WebSockets
- **Time Tracking**: Estimates and actual time spent
- **Custom Fields**: Flexible data model for different project types

## Core Entities

### Board
- Top-level project container
- Belongs to workspace and owner
- Template support for reusability
- Custom settings and configurations

### Group
- Sections within a board (columns in Kanban)
- Position-based ordering
- Color coding for visual organization

### Item
- Individual tasks or work items
- Assignee tracking
- Priority levels (Low, Normal, High, Urgent)
- Due dates and time estimates
- Custom fields for flexibility
- Status tracking

## API Endpoints

### Boards

- `GET /api/v1/boards` - List boards
- `POST /api/v1/boards` - Create board
- `GET /api/v1/boards/:id` - Get board details
- `PUT /api/v1/boards/:id` - Update board
- `DELETE /api/v1/boards/:id` - Delete board

### Groups

- `GET /api/v1/groups` - List groups
- `POST /api/v1/groups` - Create group
- `GET /api/v1/groups/:id` - Get group details
- `PUT /api/v1/groups/:id` - Update group
- `DELETE /api/v1/groups/:id` - Delete group

### Items

- `GET /api/v1/items` - List items
- `POST /api/v1/items` - Create item
- `GET /api/v1/items/:id` - Get item details
- `PUT /api/v1/items/:id` - Update item
- `DELETE /api/v1/items/:id` - Delete item

## Environment Variables

| Variable | Default | Description |
|----------|---------|-------------|
| `PORT` | 8087 | Service port |
| `DATABASE_URL` | postgres://bellwether:bellwether123@localhost:5432/workflow_db | PostgreSQL connection |
| `MIX_ENV` | dev | Environment (dev/prod) |
| `SECRET_KEY_BASE` | your-secret-key-base | Phoenix secret key |

## Development

```bash
# Install dependencies
pnpm nx deps workflow-service

# Run service
pnpm nx serve workflow-service

# Run tests
pnpm nx test workflow-service

# Format code
pnpm nx lint workflow-service
```

## Database Schema

```sql
-- Boards table
CREATE TABLE boards (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(100) NOT NULL,
    description TEXT,
    workspace_id UUID NOT NULL,
    owner_id UUID NOT NULL,
    is_template BOOLEAN DEFAULT false,
    settings JSONB DEFAULT '{}',
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);

-- Groups table
CREATE TABLE groups (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(50) NOT NULL,
    color VARCHAR(7),
    position INTEGER,
    board_id UUID NOT NULL REFERENCES boards(id) ON DELETE CASCADE,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);

-- Items table
CREATE TABLE items (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(200) NOT NULL,
    description TEXT,
    assignee_id UUID,
    due_date TIMESTAMP WITH TIME ZONE,
    priority VARCHAR(10) DEFAULT 'normal',
    status VARCHAR(50),
    position INTEGER,
    group_id UUID NOT NULL REFERENCES groups(id) ON DELETE CASCADE,
    board_id UUID NOT NULL REFERENCES boards(id) ON DELETE CASCADE,
    custom_fields JSONB DEFAULT '{}',
    time_estimate INTEGER,
    time_spent INTEGER,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);

-- Indexes
CREATE INDEX idx_boards_workspace_id ON boards(workspace_id);
CREATE INDEX idx_boards_owner_id ON boards(owner_id);
CREATE INDEX idx_groups_board_id ON groups(board_id);
CREATE INDEX idx_items_group_id ON items(group_id);
CREATE INDEX idx_items_board_id ON items(board_id);
CREATE INDEX idx_items_assignee_id ON items(assignee_id);
CREATE INDEX idx_items_due_date ON items(due_date);
```

## API Examples

### Create Board

```json
POST /api/v1/boards
{
  "name": "Kitchen Renovation Project",
  "description": "Complete kitchen renovation for ABC Restaurant",
  "workspace_id": "550e8400-e29b-41d4-a716-446655440000",
  "owner_id": "550e8400-e29b-41d4-a716-446655440001",
  "settings": {
    "default_view": "kanban",
    "time_tracking": true
  }
}
```

### Create Group

```json
POST /api/v1/groups
{
  "name": "In Progress",
  "color": "#3498db",
  "position": 1,
  "board_id": "550e8400-e29b-41d4-a716-446655440002"
}
```

### Create Item

```json
POST /api/v1/items
{
  "name": "Install new countertops",
  "description": "Install granite countertops in kitchen",
  "assignee_id": "550e8400-e29b-41d4-a716-446655440003",
  "due_date": "2026-05-15T17:00:00Z",
  "priority": "high",
  "position": 0,
  "group_id": "550e8400-e29b-41d4-a716-446655440004",
  "board_id": "550e8400-e29b-41d4-a716-446655440002",
  "time_estimate": 480,
  "custom_fields": {
    "material": "Granite",
    "supplier": "Stone Masters",
    "cost_estimate": 2500.00
  }
}
```

## Board Views

### Kanban View
- Groups as columns
- Items as cards within columns
- Drag-and-drop between groups

### List View
- Flat list of all items
- Sortable by any field
- Bulk operations support

### Calendar View
- Timeline visualization
- Due date scheduling
- Resource allocation

### Gantt Chart
- Dependency management
- Critical path analysis
- Timeline planning

## Automations

Trigger-action workflows:

- **Status Change**: Move item → Send notification
- **Due Date**: Item overdue → Escalate priority
- **Assignment**: Item assigned → Send email to assignee
- **Completion**: Item completed → Update parent project

## Real-time Features

- Live updates via Phoenix Channels
- Collaborative editing
- Real-time notifications
- Presence indicators

## Security Features

- UUID primary keys
- Input validation with Ecto changesets
- CORS configuration
- Request logging
- Authentication integration (external)

## Integration Points

- **auth-service**: User authentication and permissions
- **user-service**: User profiles and team management
- **job-service**: Link items to actual jobs
- **notification-service**: Send updates and reminders

## Future Enhancements

- Advanced automations engine
- Custom field types (dates, files, formulas)
- Board templates and cloning
- Time tracking and reporting
- Resource allocation and capacity planning
- Integration with external calendars
- Mobile app support
- Advanced search and filtering
- Export capabilities (PDF, Excel)