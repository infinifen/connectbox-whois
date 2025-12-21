use axum::{Json, Router};
use connectbox_whois::{
    ConnectBoxClient, ConnectBoxError,
    xml::{Device, LanUserTable},
};
use reqwest::Url;

const BASE_URL: &'static str = "http://192.168.0.1/";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    env_logger::init();
    let cb_client = ConnectBoxClient::new(
        Url::parse(BASE_URL).unwrap(),
        &std::env::var("CONNECTBOX_PWD").unwrap(),
    )?;

    // let connected = cb_client.get_connected_devices().await?;
    // println!("{:?}", connected);
    let app = Router::new()
        .route(
            "/devices/detail",
            axum::routing::get(|| async {
                get_devices().await.map_err(oops_internal_server_error)
            }),
        )
        .route(
            "/devices",
            axum::routing::get(|| async {
                get_devices_flat().await.map_err(oops_internal_server_error)
            }),
        );
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
    Ok(())
}

fn oops_internal_server_error(err: ConnectBoxError) -> (axum::http::StatusCode, String) {
    (
        axum::http::StatusCode::INTERNAL_SERVER_ERROR,
        format!("something is bad. {err:?}"),
    )
}

async fn get_devices() -> Result<Json<LanUserTable>, ConnectBoxError> {
    let cb_client = ConnectBoxClient::new(
        Url::parse(BASE_URL).unwrap(),
        &std::env::var("CONNECTBOX_PWD").unwrap(),
    )?;

    Ok(Json(cb_client.get_connected_devices().await?))
}

async fn get_devices_flat() -> Result<Json<Vec<Device>>, ConnectBoxError> {
    let cb_client = ConnectBoxClient::new(
        Url::parse(BASE_URL).unwrap(),
        &std::env::var("CONNECTBOX_PWD").unwrap(),
    )?;

    let lan_table = cb_client.get_connected_devices().await?;
    let all_devices = lan_table
        .ethernet
        .devices
        .into_iter()
        .chain(lan_table.wifi.devices.into_iter())
        .collect::<Vec<_>>();

    Ok(Json(all_devices))
}
