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

#[axum::debug_handler]
async fn get_devices(State(state): State<AppState>) -> Result<Json<LanUserTable>, ConnectBoxError> {
    let cb_client = state.cb_client.lock().await;
    Ok(Json(cb_client.get_connected_devices().await?))
}

#[axum::debug_handler]
async fn get_devices_flat(State(state): State<AppState>) -> Result<Json<Vec<Device>>, ConnectBoxError> {
    let cb_client = state.cb_client.lock().await;

    let lan_table = cb_client.get_connected_devices().await?;
    let all_devices = lan_table
        .ethernet
        .devices
        .into_iter()
        .chain(lan_table.wifi.devices.into_iter())
        .collect::<Vec<_>>();

    Ok(Json(all_devices))
}

pub fn make_api(initial_state: AppState) -> Router { 
    let app = Router::new()
        .route(
            "/devices/detail",
            axum::routing::get(get_devices))
        .route(
            "/devices",
            axum::routing::get(get_devices_flat)) 
        .with_state(initial_state);

    app
}
