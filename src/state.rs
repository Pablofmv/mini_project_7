use crate::models::User;
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct AppState {
    pub users: Arc<Mutex<Vec<User>>>,
}