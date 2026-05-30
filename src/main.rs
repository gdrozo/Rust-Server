use axum::Router;
use tower_http::services::ServeDir;
use std::net::SocketAddr;
use std::path::PathBuf;

#[tokio::main]
async fn main() {
    // 1. Define the folder to serve (hardcoded string as requested)
    let folder_to_serve = "public"; // Change this to your desired folder path

    // Ensure the directory exists or create it for demonstration purposes
    if !std::path::Path::new(folder_to_serve).exists() {
        std::fs::create_dir_all(folder_to_serve).unwrap();
        std::fs::write(
            PathBuf::from(folder_to_serve).join("index.html"),
            "<h1>Welcome to the Rust Local Server</h1><p>Serving files from the local folder.</p>",
        ).unwrap();
    }

    // 2. Setup the router to serve files from the directory
    // ServeDir handles serving files, index.html, etc.
    let app = Router::new()
        .fallback_service(ServeDir::new(folder_to_serve));

    // 3. Bind only to 127.0.0.1 (Localhost) to ensure it's only accessible from this machine
    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    
    println!("Server running on http://{}", addr);
    println!("Serving files from: {}", folder_to_serve);
    println!("Access is restricted to local machine only (127.0.0.1)");

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
