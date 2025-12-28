pub mod naive_api;
pub mod whois;

use std::sync::Arc;

use axum::{extract::State, response::IntoResponse, Json, Router};
use sqlx::SqlitePool;
use tokio::sync::Mutex;

use crate::{xml::{Device, LanUserTable}, ConnectBoxClient, ConnectBoxError};

#[derive(Clone)]
pub struct AppState {
    cb_client: Arc<Mutex<ConnectBoxClient>>,
    // an sqlx pool is actually just an Arc in a trench coat so this is completely fine
    db: SqlitePool
}

impl AppState {
    pub fn new(cb_client: ConnectBoxClient, db: SqlitePool) -> Self {
        Self {cb_client: Arc::new(Mutex::new(cb_client)), db}
    }
}


impl IntoResponse for ConnectBoxError {
    fn into_response(self) -> axum::response::Response {
        return (axum::http::StatusCode::INTERNAL_SERVER_ERROR, format!("something is bad. {self:?}")).into_response()
    }
}

