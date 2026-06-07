mod errors;
mod state;
mod handlers;
mod models;

use axum::{
    Router,
    routing::{get, post},
};

use crate::{
    handlers::*,
    state::AppState,
};

use std::sync::{Arc, Mutex};

#[tokio::main]
async fn main(){

    let state = AppState {
        users: Arc::new(Mutex::new(Vec::new()))
    };

    let app = Router::new()
        .route("/health", get(health_check))
        .route("/users", get(get_users).post(create_user))
        .route("/users/{id}",get(get_user_by_id))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await.unwrap();

    axum::serve(listener, app)
        .await
        .unwrap();
}
