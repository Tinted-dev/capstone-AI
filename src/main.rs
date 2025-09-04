use actix_web::{web, App, HttpResponse, HttpServer, Result, middleware::Logger};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use uuid::Uuid;
use std::collections::HashMap;

// Data structures for our Todo API
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Todo {
    id: String,
    title: String,
    completed: bool,
}

#[derive(Debug, Deserialize)]
struct CreateTodoRequest {
    title: String,
}

#[derive(Debug, Deserialize)]
struct UpdateTodoRequest {
    title: Option<String>,
    completed: Option<bool>,
}

// Application state to store todos in memory
type TodoStorage = Mutex<HashMap<String, Todo>>;

// Handler functions for different endpoints
async fn get_todos(data: web::Data<TodoStorage>) -> Result<HttpResponse> {
    let todos = data.lock().unwrap();
    let todos_vec: Vec<Todo> = todos.values().cloned().collect();
    Ok(HttpResponse::Ok().json(todos_vec))
}

async fn create_todo(
    item: web::Json<CreateTodoRequest>,
    data: web::Data<TodoStorage>,
) -> Result<HttpResponse> {
    let mut todos = data.lock().unwrap();
    let id = Uuid::new_v4().to_string();
    
    let todo = Todo {
        id: id.clone(),
        title: item.title.clone(),
        completed: false,
    };
    
    todos.insert(id, todo.clone());
    Ok(HttpResponse::Created().json(todo))
}

async fn update_todo(
    path: web::Path<String>,
    item: web::Json<UpdateTodoRequest>,
    data: web::Data<TodoStorage>,
) -> Result<HttpResponse> {
    let mut todos = data.lock().unwrap();
    let id = path.into_inner();
    
    match todos.get_mut(&id) {
        Some(todo) => {
            if let Some(title) = &item.title {
                todo.title = title.clone();
            }
            if let Some(completed) = item.completed {
                todo.completed = completed;
            }
            Ok(HttpResponse::Ok().json(todo.clone()))
        }
        None => Ok(HttpResponse::NotFound().json("Todo not found")),
    }
}

async fn delete_todo(
    path: web::Path<String>,
    data: web::Data<TodoStorage>,
) -> Result<HttpResponse> {
    let mut todos = data.lock().unwrap();
    let id = path.into_inner();
    
    match todos.remove(&id) {
        Some(_) => Ok(HttpResponse::Ok().json("Todo deleted successfully")),
        None => Ok(HttpResponse::NotFound().json("Todo not found")),
    }
}

// Health check endpoint
async fn health_check() -> Result<HttpResponse> {
    Ok(HttpResponse::Ok().json("Server is running!"))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Initialize logger for debugging
    env_logger::init();
    
    // Create shared application state
    let todo_storage = web::Data::new(TodoStorage::new(HashMap::new()));
    
    println!("🚀 Starting Rust Todo API server on http://localhost:8080");
    
    // Start HTTP server
    HttpServer::new(move || {
        App::new()
            .app_data(todo_storage.clone())
            .wrap(Logger::default())
            .route("/health", web::get().to(health_check))
            .route("/todos", web::get().to(get_todos))
            .route("/todos", web::post().to(create_todo))
            .route("/todos/{id}", web::put().to(update_todo))
            .route("/todos/{id}", web::delete().to(delete_todo))
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}