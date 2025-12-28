use axum::{extract::State, Json, Router};
use serde::{Deserialize, Serialize};
use sqlx::{query, QueryBuilder, Sqlite};

use crate::ConnectBoxResult;

use super::AppState;

#[derive(Serialize, Deserialize)]
pub struct ConnectedUsersDto {
    
}

#[axum::debug_handler]
async fn get_connected_users(State(state): State<AppState>) -> ConnectBoxResult<Json<ConnectedUsersDto>> {
    let cb_client = state.cb_client.lock().await;
    let db = &state.db;
    
    let lan_table = cb_client.get_connected_devices().await?;
    let last_updated = cb_client.last_updated();
    drop(cb_client); // we don't need this anymore

    let all_macs = lan_table
        .ethernet
        .devices
        .into_iter()
        .chain(lan_table.wifi.devices.into_iter())
        .map(|dev| dev.mac_addr)
        .collect::<Vec<_>>();

    // we have to do this whole circus because sqlx doesn't support expanding iterators
    // into sql tuples in a query (at least on non-postgres) yet
    let initial_sql = r#"
        select MAC, Name from Device
        left join DeviceOwner on Device.Owner = DeviceOwner.ID
        where MAC in
    "#;

    // i'm deliberately ignoring the fact that there is some upper limit for how many of these
    // the dbms can actually take; this project is never going to be deployed on a network big
    // enough for this to matter. honestly maybe i should've just went with a full table query
    let mut query_builder: QueryBuilder<Sqlite> = QueryBuilder::new(initial_sql);
    query_builder.push_tuples(all_macs.iter(), |mut b, mac| {
        b.push_bind(mac);
    });

    let mut query = query_builder.build_query_as();

    // man i LOVE type inference
    let mut devices_with_names: Vec<(String, String)> = query.fetch_all(db).await.expect("TODO: add sqlx error handling");

    dbg!(devices_with_names);

    Ok(Json(ConnectedUsersDto {}))
}

pub fn make_whois(initial_state: AppState) -> Router {
    let app = Router::new()
        .route("/", axum::routing::get(get_connected_users))
        .with_state(initial_state);

    app
}
