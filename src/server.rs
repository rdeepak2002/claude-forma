use crate::mcp::tools::{CommentResponse, ResponseData, UserInterfaceResponse};
use crate::window::{bring_window_to_focus, WindowInfo};
use axum::{
    extract::State,
    response::Html,
    routing::{get, post},
    Json, Router,
};
use log::info;
use serde::Deserialize;
use std::sync::Arc;
use tokio::sync::{oneshot, Mutex};
use tokio::time::{timeout, Duration};

#[derive(Deserialize)]
pub struct SubmitData {
    // For plan editor
    approved: Option<bool>,
    edited_content: Option<String>,
    comments: Option<Vec<CommentResponseInput>>,
    // For custom HTML
    custom_response: Option<serde_json::Value>,
}

#[derive(Deserialize)]
struct CommentResponseInput {
    id: String,
    selection_start: usize,
    selection_end: usize,
    highlighted_text: String,
    comment_text: String,
    author: String,
    timestamp: String,
    resolved: bool,
    is_new: Option<bool>,
}

pub struct AppState {
    pub window: WindowInfo,
    pub html_content: String,
    pub shutdown_tx: Option<oneshot::Sender<()>>,
    pub response_tx: Option<oneshot::Sender<ResponseData>>,
}

async fn index(State(state): State<Arc<Mutex<AppState>>>) -> Html<String> {
    let state = state.lock().await;
    Html(state.html_content.clone())
}

async fn submit(
    State(state): State<Arc<Mutex<AppState>>>,
    Json(data): Json<SubmitData>,
) -> &'static str {
    info!("Received submission");

    let mut state = state.lock().await;

    // Build response data
    let response_data = ResponseData {
        approved: data.approved,
        edited_content: data.edited_content,
        comments: data.comments.map(|comments| {
            comments
                .into_iter()
                .map(|c| CommentResponse {
                    comment: crate::mcp::tools::Comment {
                        id: c.id,
                        selection_start: c.selection_start,
                        selection_end: c.selection_end,
                        highlighted_text: c.highlighted_text,
                        comment_text: c.comment_text,
                        author: c.author,
                        timestamp: c.timestamp,
                        resolved: c.resolved,
                    },
                    is_new: c.is_new.unwrap_or(false),
                })
                .collect()
        }),
        custom_response: data.custom_response,
    };

    // Send response back
    if let Some(tx) = state.response_tx.take() {
        let _ = tx.send(response_data);
    }

    // Restore window focus
    match bring_window_to_focus(&state.window) {
        Ok(_) => info!("Window focus restored"),
        Err(e) => log::warn!("Window focus warning: {}", e),
    }

    // Trigger shutdown
    if let Some(tx) = state.shutdown_tx.take() {
        let _ = tx.send(());
    }

    "ok"
}

async fn cancel(State(state): State<Arc<Mutex<AppState>>>) -> &'static str {
    info!("User cancelled");

    let mut state = state.lock().await;

    // Restore window focus
    match bring_window_to_focus(&state.window) {
        Ok(_) => info!("Window focus restored"),
        Err(e) => log::warn!("Window focus warning: {}", e),
    }

    // Trigger shutdown without sending response (will be treated as cancelled)
    if let Some(tx) = state.shutdown_tx.take() {
        let _ = tx.send(());
    }

    "ok"
}

/// Start the HTTP server with dynamic HTML content and wait for user response
pub async fn serve_and_wait(
    window: WindowInfo,
    html_content: String,
    timeout_secs: u64,
) -> Result<UserInterfaceResponse, String> {
    let (shutdown_tx, shutdown_rx) = oneshot::channel::<()>();
    let (response_tx, response_rx) = oneshot::channel::<ResponseData>();

    let state = Arc::new(Mutex::new(AppState {
        window,
        html_content,
        shutdown_tx: Some(shutdown_tx),
        response_tx: Some(response_tx),
    }));

    let app = Router::new()
        .route("/", get(index))
        .route("/submit", post(submit))
        .route("/cancel", post(cancel))
        .with_state(state);

    // Bind to port 0 to get an available port
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .map_err(|e| format!("Failed to bind: {}", e))?;

    let port = listener.local_addr().unwrap().port();
    info!("Server running at http://127.0.0.1:{}", port);

    // Open browser after we know the port
    let url = format!("http://127.0.0.1:{}", port);
    let _ = std::process::Command::new("open").arg(&url).spawn();

    // Spawn server task
    let server_handle = tokio::spawn(async move {
        axum::serve(listener, app)
            .with_graceful_shutdown(async {
                let _ = shutdown_rx.await;
                info!("Server shutting down...");
            })
            .await
    });

    // Wait for response with timeout
    let result = timeout(Duration::from_secs(timeout_secs), response_rx).await;

    // Ensure server is shut down
    server_handle.abort();

    match result {
        Ok(Ok(data)) => {
            // Successfully received response
            Ok(UserInterfaceResponse::success(data))
        }
        Ok(Err(_)) => {
            // Channel closed without response (cancelled)
            Ok(UserInterfaceResponse::cancelled())
        }
        Err(_) => {
            // Timeout
            Ok(UserInterfaceResponse::timed_out())
        }
    }
}
