use axum::{
    extract::State,
    http::StatusCode,
    response::{Html, Json, Sse},
    routing::get,
    Router,
};
use futures_util::stream::{self, StreamExt};
use serde::Serialize;
use std::convert::Infallible;
use tokio_stream::wrappers::BroadcastStream;

use crate::chat::{AppState, CreateMessageRequest, Message};

#[derive(Serialize)]
struct HealthResponse {
    ok: bool,
}

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse { ok: true })
}

async fn index() -> Html<&'static str> {
    Html(include_str!("../static/index.html"))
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

async fn message_stream(State(state): State<AppState>) -> Sse<impl futures_util::Stream<Item = Result<axum::response::sse::Event, Infallible>>> {
    let history = state.list_messages();
    let receiver = state.broadcast.subscribe();

    let history_stream = stream::iter(history.into_iter().map(|msg| {
        let json = serde_json::to_string(&msg).unwrap_or_default();
        Ok(axum::response::sse::Event::default().data(json))
    }));

    let live_stream = BroadcastStream::new(receiver).filter_map(|result| async move {
        match result {
            Ok(msg) => {
                let json = serde_json::to_string(&msg).unwrap_or_default();
                Some(Ok(axum::response::sse::Event::default().data(json)))
            }
            Err(_) => None,
        }
    });

    let combined = history_stream.chain(live_stream);
    Sse::new(combined).keep_alive(axum::response::sse::KeepAlive::default())
}

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/", get(index))
        .route("/health", get(health))
        .route("/api/messages", get(list_messages).post(create_message))
        .route("/api/messages/stream", get(message_stream))
        .with_state(state)
}
