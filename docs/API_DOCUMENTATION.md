# 📚 Todo API Documentation

## Overview

The Rust Todo API is a RESTful web service for managing todo items. It provides endpoints for creating, reading, updating, and deleting todos with JSON request/response format.

**Base URL:** `http://localhost:8080`

## 📋 Data Models

### Todo Object
```json
{
  "id": "string (UUID)",
  "title": "string",
  "completed": "boolean"
}
```

### Request Objects

#### CreateTodoRequest
```json
{
  "title": "string (required)"
}
```

#### UpdateTodoRequest
```json
{
  "title": "string (optional)",
  "completed": "boolean (optional)"
}
```

## 🌐 API Endpoints

### 1. Health Check

Check if the API service is running.

- **URL:** `/health`
- **Method:** `GET`
- **Auth Required:** No

#### Success Response
- **Code:** `200 OK`
- **Content:** `"Server is running!"`

#### Example Request
```bash
curl http://localhost:8080/health
```

#### Example Response
```json
"Server is running!"
```

---

### 2. Get All Todos

Retrieve all existing todos.

- **URL:** `/todos`
- **Method:** `GET`
- **Auth Required:** No

#### Success Response
- **Code:** `200 OK`
- **Content:** Array of Todo objects

#### Example Request
```bash
curl http://localhost:8080/todos
```

#### Example Response
```json
[
  {
    "id": "550e8400-e29b-41d4-a716-446655440000",
    "title": "Learn Rust",
    "completed": false
  },
  {
    "id": "6ba7b810-9dad-11d1-80b4-00c04fd430c8",
    "title": "Build REST API",
    "completed": true
  }
]
```

#### Empty Response
```json
[]
```

---

### 3. Create Todo

Create a new todo item.

- **URL:** `/todos`
- **Method:** `POST`
- **Auth Required:** No
- **Content-Type:** `application/json`

#### Request Body
```json
{
  "title": "string (required, max 255 characters)"
}
```

#### Success Response
- **Code:** `201 Created`
- **Content:** Created Todo object

#### Error Response
- **Code:** `400 Bad Request`
- **Content:** Error message for invalid request

#### Example Request
```bash
curl -X POST http://localhost:8080/todos \
  -H "Content-Type: application/json" \
  -d '{
    "title": "Learn Actix-Web framework"
  }'
```

#### Example Response
```json
{
  "id": "123e4567-e89b-12d3-a456-426614174000",
  "title": "Learn Actix-Web framework",
  "completed": false
}
```

#### Error Examples
```bash
# Missing title
curl -X POST http://localhost:8080/todos \
  -H "Content-Type: application/json" \
  -d '{}'
```

**Response:** `400 Bad Request`

---

### 4. Update Todo

Update an existing todo by ID.

- **URL:** `/todos/{id}`
- **Method:** `PUT`
- **Auth Required:** No
- **Content-Type:** `application/json`

#### URL Parameters
- `id` (string, required): UUID of the todo to update

#### Request Body
```json
{
  "title": "string (optional)",
  "completed": "boolean (optional)"
}
```

#### Success Response
- **Code:** `200 OK`
- **Content:** Updated Todo object

#### Error Response
- **Code:** `404 Not Found`
- **Content:** `"Todo not found"`

#### Example Request - Update Title
```bash
curl -X PUT http://localhost:8080/todos/550e8400-e29b-41d4-a716-446655440000 \
  -H "Content-Type: application/json" \
  -d '{
    "title": "Updated todo title"
  }'
```

#### Example Request - Mark as Completed
```bash
curl -X PUT http://localhost:8080/todos/550e8400-e29b-41d4-a716-446655440000 \
  -H "Content-Type: application/json" \
  -d '{
    "completed": true
  }'
```

#### Example Request - Update Both Fields
```bash
curl -X PUT http://localhost:8080/todos/550e8400-e29b-41d4-a716-446655440000 \
  -H "Content-Type: application/json" \
  -d '{
    "title": "Completed learning Rust",
    "completed": true
  }'
```

#### Example Response
```json
{
  "id": "550e8400-e29b-41d4-a716-446655440000",
  "title": "Completed learning Rust",
  "completed": true
}
```

---

### 5. Delete Todo

Delete a todo by ID.

- **URL:** `/todos/{id}`
- **Method:** `DELETE`
- **Auth Required:** No

#### URL Parameters
- `id` (string, required): UUID of the todo to delete

#### Success Response
- **Code:** `200 OK`
- **Content:** `"Todo deleted successfully"`

#### Error Response
- **Code:** `404 Not Found`
- **Content:** `"Todo not found"`

#### Example Request
```bash
curl -X DELETE http://localhost:8080/todos/550e8400-e29b-41d4-a716-446655440000
```

#### Example Response
```json
"Todo deleted successfully"
```

---

## 🔧 HTTP Status Codes

| Status Code | Description |
|-------------|-------------|
| 200 OK | Request successful |
| 201 Created | Resource created successfully |
| 400 Bad Request | Invalid request format or missing required fields |
| 404 Not Found | Resource not found |
| 405 Method Not Allowed | HTTP method not supported for this endpoint |
| 500 Internal Server Error | Server error |

## 📝 Complete Usage Examples

### Scenario 1: Basic Todo Management

```bash
# 1. Check if server is running
curl http://localhost:8080/health

# 2. Start with empty todo list
curl http://localhost:8080/todos
# Response: []

# 3. Create your first todo
curl -X POST http://localhost:8080/todos \
  -H "Content-Type: application/json" \
  -d '{"title": "Set up development environment"}'

# 4. Create more todos
curl -X POST http://localhost:8080/todos \
  -H "Content-Type: application/json" \
  -d '{"title": "Write API documentation"}'

curl -X POST http://localhost:8080/todos \
  -H "Content-Type: application/json" \
  -d '{"title": "Deploy to production"}'

# 5. Get all todos
curl http://localhost:8080/todos

# 6. Mark first todo as completed (use actual ID from step 3)
curl -X PUT http://localhost:8080/todos/YOUR_TODO_ID \
  -H "Content-Type: application/json" \
  -d '{"completed": true}'

# 7. Update todo title
curl -X PUT http://localhost:8080/todos/YOUR_TODO_ID \
  -H "Content-Type: application/json" \
  -d '{"title": "Development environment setup completed"}'

# 8. Delete a todo
curl -X DELETE http://localhost:8080/todos/YOUR_TODO_ID

# 9. Verify final state
curl http://localhost:8080/todos
```

### Scenario 2: Error Handling Examples

```bash
# Try to update non-existent todo
curl -X PUT http://localhost:8080/todos/invalid-id \
  -H "Content-Type: application/json" \
  -d '{"completed": true}'
# Response: 404 Not Found - "Todo not found"

# Try to delete non-existent todo
curl -X DELETE http://localhost:8080/todos/invalid-id
# Response: 404 Not Found - "Todo not found"

# Try to create todo without title
curl -X POST http://