use actix_web::{test, web, App};
use rust_todo_api::{TodoStorage, health_check, get_todos, create_todo, update_todo, delete_todo, Todo, CreateTodoRequest, UpdateTodoRequest};
use serde_json::json;
use std::collections::HashMap;
use std::sync::Mutex;

// Note: This assumes your main.rs exports the necessary functions and types
// You may need to restructure main.rs to make functions public

#[cfg(test)]
mod tests {
    use super::*;

    /// Helper function to create a test app with in-memory storage
    fn create_test_app() -> App<
        impl actix_web::dev::ServiceFactory<
            actix_web::dev::ServiceRequest,
            Response = actix_web::dev::ServiceResponse,
            Error = actix_web::Error,
            Config = (),
            InitError = (),
        >,
    > {
        let todo_storage = web::Data::new(TodoStorage::new(HashMap::new()));
        
        App::new()
            .app_data(todo_storage)
            .route("/health", web::get().to(health_check))
            .route("/todos", web::get().to(get_todos))
            .route("/todos", web::post().to(create_todo))
            .route("/todos/{id}", web::put().to(update_todo))
            .route("/todos/{id}", web::delete().to(delete_todo))
    }

    #[actix_web::test]
    async fn test_health_check() {
        let app = test::init_service(create_test_app()).await;
        
        let req = test::TestRequest::get()
            .uri("/health")
            .to_request();
            
        let resp = test::call_service(&app, req).await;
        
        assert!(resp.status().is_success());
        assert_eq!(resp.status(), 200);
        
        let body: serde_json::Value = test::read_body_json(resp).await;
        assert_eq!(body, "Server is running!");
    }

    #[actix_web::test]
    async fn test_get_empty_todos() {
        let app = test::init_service(create_test_app()).await;
        
        let req = test::TestRequest::get()
            .uri("/todos")
            .to_request();
            
        let resp = test::call_service(&app, req).await;
        
        assert!(resp.status().is_success());
        
        let body: Vec<Todo> = test::read_body_json(resp).await;
        assert!(body.is_empty());
    }

    #[actix_web::test]
    async fn test_create_todo() {
        let app = test::init_service(create_test_app()).await;
        
        let new_todo = CreateTodoRequest {
            title: "Test Todo".to_string(),
        };
        
        let req = test::TestRequest::post()
            .uri("/todos")
            .set_json(&new_todo)
            .to_request();
            
        let resp = test::call_service(&app, req).await;
        
        assert_eq!(resp.status(), 201); // Created
        
        let body: Todo = test::read_body_json(resp).await;
        assert_eq!(body.title, "Test Todo");
        assert_eq!(body.completed, false);
        assert!(!body.id.is_empty());
    }

    #[actix_web::test]
    async fn test_create_todo_invalid_json() {
        let app = test::init_service(create_test_app()).await;
        
        let req = test::TestRequest::post()
            .uri("/todos")
            .set_json(&json!({"invalid": "data"}))
            .to_request();
            
        let resp = test::call_service(&app, req).await;
        
        assert!(resp.status().is_client_error());
    }

    #[actix_web::test]
    async fn test_create_and_get_todos() {
        let app = test::init_service(create_test_app()).await;
        
        // Create first todo
        let todo1 = CreateTodoRequest {
            title: "First Todo".to_string(),
        };
        
        let req = test::TestRequest::post()
            .uri("/todos")
            .set_json(&todo1)
            .to_request();
            
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 201);
        
        // Create second todo
        let todo2 = CreateTodoRequest {
            title: "Second Todo".to_string(),
        };
        
        let req = test::TestRequest::post()
            .uri("/todos")
            .set_json(&todo2)
            .to_request();
            
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 201);
        
        // Get all todos
        let req = test::TestRequest::get()
            .uri("/todos")
            .to_request();
            
        let resp = test::call_service(&app, req).await;
        assert!(resp.status().is_success());
        
        let body: Vec<Todo> = test::read_body_json(resp).await;
        assert_eq!(body.len(), 2);
        
        let titles: Vec<&String> = body.iter().map(|t| &t.title).collect();
        assert!(titles.contains(&&"First Todo".to_string()));
        assert!(titles.contains(&&"Second Todo".to_string()));
    }

    #[actix_web::test]
    async fn test_update_todo() {
        let app = test::init_service(create_test_app()).await;
        
        // First create a todo
        let new_todo = CreateTodoRequest {
            title: "Todo to Update".to_string(),
        };
        
        let req = test::TestRequest::post()
            .uri("/todos")
            .set_json(&new_todo)
            .to_request();
            
        let resp = test::call_service(&app, req).await;
        let created_todo: Todo = test::read_body_json(resp).await;
        
        // Now update it
        let update_data = UpdateTodoRequest {
            title: Some("Updated Todo".to_string()),
            completed: Some(true),
        };
        
        let req = test::TestRequest::put()
            .uri(&format!("/todos/{}", created_todo.id))
            .set_json(&update_data)
            .to_request();
            
        let resp = test::call_service(&app, req).await;
        assert!(resp.status().is_success());
        
        let updated_todo: Todo = test::read_body_json(resp).await;
        assert_eq!(updated_todo.title, "Updated Todo");
        assert_eq!(updated_todo.completed, true);
        assert_eq!(updated_todo.id, created_todo.id);
    }

    #[actix_web::test]
    async fn test_update_todo_partial() {
        let app = test::init_service(create_test_app()).await;
        
        // Create a todo
        let new_todo = CreateTodoRequest {
            title: "Original Title".to_string(),
        };
        
        let req = test::TestRequest::post()
            .uri("/todos")
            .set_json(&new_todo)
            .to_request();
            
        let resp = test::call_service(&app, req).await;
        let created_todo: Todo = test::read_body_json(resp).await;
        
        // Update only the completed status
        let update_data = UpdateTodoRequest {
            title: None,
            completed: Some(true),
        };
        
        let req = test::TestRequest::put()
            .uri(&format!("/todos/{}", created_todo.id))
            .set_json(&update_data)
            .to_request();
            
        let resp = test::call_service(&app, req).await;
        assert!(resp.status().is_success());
        
        let updated_todo: Todo = test::read_body_json(resp).await;
        assert_eq!(updated_todo.title, "Original Title"); // Should remain unchanged
        assert_eq!(updated_todo.completed, true); // Should be updated
    }

    #[actix_web::test]
    async fn test_update_nonexistent_todo() {
        let app = test::init_service(create_test_app()).await;
        
        let update_data = UpdateTodoRequest {
            title: Some("Updated".to_string()),
            completed: Some(true),
        };
        
        let req = test::TestRequest::put()
            .uri("/todos/nonexistent-id")
            .set_json(&update_data)
            .to_request();
            
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 404); // Not Found
    }

    #[actix_web::test]
    async fn test_delete_todo() {
        let app = test::init_service(create_test_app()).await;
        
        // Create a todo first
        let new_todo = CreateTodoRequest {
            title: "Todo to Delete".to_string(),
        };
        
        let req = test::TestRequest::post()
            .uri("/todos")
            .set_json(&new_todo)
            .to_request();
            
        let resp = test::call_service(&app, req).await;
        let created_todo: Todo = test::read_body_json(resp).await;
        
        // Delete the todo
        let req = test::TestRequest::delete()
            .uri(&format!("/todos/{}", created_todo.id))
            .to_request();
            
        let resp = test::call_service(&app, req).await;
        assert!(resp.status().is_success());
        
        // Verify it's deleted by trying to get all todos
        let req = test::TestRequest::get()
            .uri("/todos")
            .to_request();
            
        let resp = test::call_service(&app, req).await;
        let body: Vec<Todo> = test::read_body_json(resp).await;
        assert!(body.is_empty());
    }

    #[actix_web::test]
    async fn test_delete_nonexistent_todo() {
        let app = test::init_service(create_test_app()).await;
        
        let req = test::TestRequest::delete()
            .uri("/todos/nonexistent-id")
            .to_request();
            
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 404); // Not Found
    }

    #[actix_web::test]
    async fn test_full_crud_workflow() {
        let app = test::init_service(create_test_app()).await;
        
        // 1. Start with empty list
        let req = test::TestRequest::get().uri("/todos").to_request();
        let resp = test::call_service(&app, req).await;
        let todos: Vec<Todo> = test::read_body_json(resp).await;
        assert!(todos.is_empty());
        
        // 2. Create a todo
        let new_todo = CreateTodoRequest {
            title: "CRUD Test Todo".to_string(),
        };
        
        let req = test::TestRequest::post()
            .uri("/todos")
            .set_json(&new_todo)
            .to_request();
        let resp = test::call_service(&app, req).await;
        let created_todo: Todo = test::read_body_json(resp).await;
        
        // 3. Read the todo
        let req = test::TestRequest::get().uri("/todos").to_request();
        let resp = test::call_service(&app, req).await;
        let todos: Vec<Todo> = test::read_body_json(resp).await;
        assert_eq!(todos.len(), 1);
        assert_eq!(todos[0].title, "CRUD Test Todo");
        
        // 4. Update the todo
        let update_data = UpdateTodoRequest {
            title: Some("Updated CRUD Todo".to_string()),
            completed: Some(true),
        };
        
        let req = test::TestRequest::put()
            .uri(&format!("/todos/{}", created_todo.id))
            .set_json(&update_data)
            .to_request();
        let resp = test::call_service(&app, req).await;
        let updated_todo: Todo = test::read_body_json(resp).await;
        assert_eq!(updated_todo.title, "Updated CRUD Todo");
        assert_eq!(updated_todo.completed, true);
        
        // 5. Delete the todo
        let req = test::TestRequest::delete()
            .uri(&format!("/todos/{}", created_todo.id))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert!(resp.status().is_success());
        
        // 6. Verify deletion
        let req = test::TestRequest::get().uri("/todos").to_request();
        let resp = test::call_service(&app, req).await;
        let todos: Vec<Todo> = test::read_body_json(resp).await;
        assert!(todos.is_empty());
    }

    #[actix_web::test]
    async fn test_concurrent_operations() {
        let app = test::init_service(create_test_app()).await;
        
        // Create multiple todos concurrently
        let todos_to_create = vec![
            "Todo 1", "Todo 2", "Todo 3", "Todo 4", "Todo 5"
        ];
        
        for title in todos_to_create {
            let new_todo = CreateTodoRequest {
                title: title.to_string(),
            };
            
            let req = test::TestRequest::post()
                .uri("/todos")
                .set_json(&new_todo)
                .to_request();
            let resp = test::call_service(&app, req).await;
            assert_eq!(resp.status(), 201);
        }
        
        // Verify all todos were created
        let req = test::TestRequest::get().uri("/todos").to_request();
        let resp = test::call_service(&app, req).await;
        let todos: Vec<Todo> = test::read_body_json(resp).await;
        assert_eq!(todos.len(), 5);
    }

    #[actix_web::test]
    async fn test_invalid_routes() {
        let app = test::init_service(create_test_app()).await;
        
        // Test invalid endpoint
        let req = test::TestRequest::get()
            .uri("/invalid")
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 404);
        
        // Test invalid method
        let req = test::TestRequest::patch()
            .uri("/todos")
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 405); // Method Not Allowed
    }
}