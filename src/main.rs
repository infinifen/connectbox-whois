use connectbox_whois::ConnectBoxClient;
use reqwest::Url;

const BASE_URL: &'static str = "http://192.168.0.1/";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    env_logger::init();

    let szpont = include_str!("/tmp/szpont.xml");

    parse_lan_user_table(szpont)?;

    let cb_client = ConnectBoxClient::new(
        Url::parse(BASE_URL).unwrap(),
        &std::env::var("CONNECTBOX_PWD").unwrap(),
    )?;
    let connected = cb_client.get_connected_devices().await?;
    println!("{:?}", connected);
    Ok(())
}
