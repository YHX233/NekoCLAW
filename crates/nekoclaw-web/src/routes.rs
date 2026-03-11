use axum::{
    routing::{get, post},
    Router,
};

use crate::api::{auth, health, status, ApiState};
use crate::auth::AuthState;
use crate::static_files::serve_index;

pub fn create_router(api_state: ApiState, auth_state: AuthState) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/api/status", get(status))
        .route("/api/auth", post(auth))
        .route("/api/unauthorized", get(crate::api::unauthorized))
        .fallback(serve_index)
        .with_state(api_state)
        .layer(axum::middleware::from_fn_with_state(
            auth_state,
            crate::auth::auth_middleware,
        ))
}
