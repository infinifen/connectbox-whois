use axum::{extract::State, Json, Router};

use crate::{xml::{Device, LanUserTable}, ConnectBoxError};

use super::AppState;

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

pub fn make_naive_api(initial_state: AppState) -> Router { 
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
