use connectbox_whois::{
    serve::{make_api, AppState}, ConnectBoxClient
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
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    let app = make_api(AppState::new(cb_client));
    axum::serve(listener, app).await.unwrap();
    Ok(())
}

