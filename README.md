🦀 Rust Todo API
A simple REST API built with Rust and Actix-Web for managing todo items. This project demonstrates core Rust concepts including ownership, borrowing, and async programming while building a practical web service.
🚀 Features

✅ CRUD Operations - Create, Read, Update, Delete todos
✅ RESTful API - Standard HTTP methods and status codes
✅ JSON API - Request/response in JSON format
✅ In-Memory Storage - Simple HashMap-based storage
✅ UUID Generation - Unique IDs for each todo
✅ Error Handling - Proper HTTP error responses
✅ Health Check - Monitor service status

📋 Prerequisites
Before running this application, make sure you have:

Rust (1.70.0 or later) - Install Rust
Cargo (comes with Rust)
curl or Postman (for testing the API)

Verify Installation
bashrustc --version
cargo --version
⚡ Quick Start
1. Clone the Repository
bashgit clone <your-repository-url>
cd rust-todo-api
2. Install Dependencies
bashcargo build
3. Run the Application
bashcargo run
The server will start on http://localhost:8080
4. Test the API
bash# Health check
curl http://localhost:8080/health

# Get all todos
curl http://localhost:8080/todos

# Create a new todo
curl -X POST http://localhost:8080/todos \
  -H "Content-Type: application/json" \
  -d '{"title": "Learn Rust"}'
🛠️ Development
Running in Development Mode
bash# Run with automatic recompilation on file changes
cargo install cargo-watch
cargo watch -x run
Running Tests
bash# Run all tests
cargo test

# Run with output
cargo test -- --nocapture

# Run integration tests only
cargo test --test integration_tests
Code Formatting
bash# Format code
cargo fmt

# Check formatting
cargo fmt --check
Linting
bash# Run clippy for linting
cargo clippy

# Fix automatically fixable issues
cargo clippy --fix
📁 Project Structure
rust-todo-api/
├── README.md                 # This file
├── Cargo.toml               # Dependencies and project metadata
├── src/
│   └── main.rs             # Main application code
├── tests/
│   └── integration_tests.rs # Integration tests
└── docs/
    └── API_DOCUMENTATION.md # Detailed API documentation
🌐 API Endpoints
MethodEndpointDescriptionGET/healthHealth checkGET/todosGet all todosPOST/todosCreate new todoPUT/todos/{id}Update specific todoDELETE/todos/{id}Delete specific todo
For detailed API documentation, see API_DOCUMENTATION.md
📊 Example Usage
Create a Todo
bashcurl -X POST http://localhost:8080/todos \
  -H "Content-Type: application/json" \
  -d '{"title": "Build awesome Rust API"}'
Response:
json{
  "id": "550e8400-e29b-41d4-a716-446655440000",
  "title": "Build awesome Rust API",
  "completed": false
}
Update a Todo
bashcurl -X PUT http://localhost:8080/todos/550e8400-e29b-41d4-a716-446655440000 \
  -H "Content-Type: application/json" \
  -d '{"completed": true}'
Get All Todos
bashcurl http://localhost:8080/todos
Response:
json[
  {
    "id": "550e8400-e29b-41d4-a716-446655440000",
    "title": "Build awesome Rust API",
    "completed": true
  }
]
🧪 Testing
This project includes comprehensive tests:

Unit Tests - Test individual functions
Integration Tests - Test API endpoints
Health Check Tests - Verify service status

Run tests with:
bashcargo test
🚨 Troubleshooting
Port Already in Use
If you get "Address already in use" error:
bash# Find process using port 8080
lsof -i :8080

# Kill the process
kill -9 <PID>

# Or use a different port by modifying main.rs
Compilation Errors
Common Rust compilation issues:

Ownership errors: Review borrowing rules
Lifetime errors: Ensure references are valid
Type errors: Check variable types and conversions

Dependencies Issues
If cargo build fails:
bash# Clean and rebuild
cargo clean
cargo build

# Update dependencies
cargo update
🔧 Configuration
Changing the Port
Edit main.rs line with .bind():
rust.bind("127.0.0.1:3000")? // Change from 8080 to 3000
Adding Environment Variables
Add to Cargo.toml:
toml[dependencies]
dotenv = "0.15"
🚀 Deployment
Building for Production
bash# Build optimized release
cargo build --release

# Run release build
./target/release/rust-todo-api
Docker Deployment
dockerfileFROM rust:1.72 as builder
WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/rust-todo-api /usr/local/bin/rust-todo-api
EXPOSE 8080
CMD ["rust-todo-api"]
📚 Learning Resources

The Rust Book - Official Rust guide
Actix-Web Documentation - Web framework docs
Rust by Example - Practical examples

🤝 Contributing

Fork the repository
Create a feature branch (git checkout -b feature/amazing-feature)
Commit your changes (git commit -m 'Add amazing feature')
Push to the branch (git push origin feature/amazing-feature)
Open a Pull Request

📄 License
This project is licensed under the MIT License - see the LICENSE file for details.
👨‍💻 Author
Dennis Maina Waithuki
