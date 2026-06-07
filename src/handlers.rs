

use axum::{
    extract::{Path, State},
    Json,
};

use crate::{
    errors::ApiError,
    models::*,
    state::AppState,
};

pub async fn get_user_by_id(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> Result<Json<User>,ApiError> {

    let users = state.users.lock().unwrap();

    let result = users.iter().find(|user| user.id == id).cloned();

    match result {
        Some(user) => Ok(Json(user)),
        None => Err(ApiError::UserNotFound),
    }

}

pub async fn get_users (
    State(state): State<AppState>,
) -> Json<Vec<User>> {

    let users = state.users.lock().unwrap();

    Json(users.clone())

}

pub async fn create_user(
    State(state): State<AppState>,
    Json(payload): Json<CreateUserRequest>,
) -> Json<User> {

    let mut users = state.users.lock().unwrap();

    let user = User {
        id: users.len() as u64 + 1,
        name: payload.name,
        email: payload.email,
    };

    users.push(user.clone());

    Json(user)

}


pub async fn health_check() -> &'static str {
    "OK"
}