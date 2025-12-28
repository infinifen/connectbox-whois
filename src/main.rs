use chrono::Duration;
use connectbox_whois::{
    serve::{AppState, naive_api::{make_naive_api}}, ConnectBoxClient
};
use reqwest::Url;
use sqlx::SqlitePool;

const BASE_URL: &'static str = "http://192.168.0.1/";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv()?;
    env_logger::init();
    let cb_client = ConnectBoxClient::new(
        Url::parse(BASE_URL).unwrap(),
        &std::env::var("CONNECTBOX_PWD").unwrap(),
        Duration::seconds(60 * 8)
    )?;

    let db_pool = SqlitePool::connect(&std::env::var("DATABASE_URL").expect("a DATABASE_URL env needs to be set")).await?;
    sqlx::migrate!().run(&db_pool).await?;

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    let app = make_naive_api(AppState::new(cb_client, db_pool));
    axum::serve(listener, app).await.unwrap();
    Ok(())
}

