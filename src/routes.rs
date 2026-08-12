use axum::{
    extract::State,
    http::StatusCode,
    response::Json,
    routing::get,
    Router,
};
use serde::Serialize;

use crate::chat::{AppState, CreateMessageRequest, Message};

#[derive(Serialize)]
struct HealthResponse {
    ok: bool,
}

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse { ok: true })
}

async fn list_messages(State(state): State<AppState>) -> Json<Vec<Message>> {
    Json(state.list_messages())
}

async fn create_message(
    State(state): State<AppState>,
    Json(body): Json<CreateMessageRequest>,
) -> Result<Json<Message>, StatusCode> {
    let username = body.username.trim();
    let text = body.text.trim();
    if username.is_empty() || text.is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }
    let message = state.add_message(username.to_string(), text.to_string());
    Ok(Json(message))
}

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/api/messages", get(list_messages).post(create_message))
        .with_state(state)
}
