
use axum::{
    routing::get,
    Router,
};


#[tokio::main]
async fn main() {
   
    let app = Router::new()
        .route("/", get(home))
        .route("/about", get(about));

    
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    
    println!("Starting server successfully!");
    println!("At http://127.0.0.1:3000");
    println!("Stop with Ctrl+C ");
    
    
    axum::serve(listener, app)
        .await
        .unwrap();
}

async fn hello() -> &'static str {
    "Hello, World! Axum"
}


async fn home() -> &'static str {
    "歡迎來到首頁！"
}

async fn about() -> &'static str {
    "這是關於頁面"
}