mod chat;
mod routes;

use chat::AppState;

#[tokio::main]
async fn main() {
    let state = AppState::new();
    let app = routes::router(state);

    let port = std::env::var("PORT").unwrap_or_else(|_| "3000".to_string());
    let addr = format!("0.0.0.0:{}", port);
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("failed to bind");
    println!("Chat server listening on http://{}", addr);
    axum::serve(listener, app).await.expect("server error");
}
