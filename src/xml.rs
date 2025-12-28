use serde::{Deserialize, Serialize};

use crate::ConnectBoxResult;

#[derive(Clone, Default, Deserialize, Debug, Serialize)]
pub struct LanUserTable {
    #[serde(rename(deserialize = "Ethernet"))]
    pub ethernet: Devices,

    #[serde(rename(deserialize = "WIFI"))]
    pub wifi: Devices,
}

#[derive(Clone, Default, Debug, Deserialize, Serialize)]
pub struct Devices {
    #[serde(rename(deserialize = "clientinfo"))]
    #[serde(default)]
    pub devices: Vec<Device>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Device {
    #[serde(rename(deserialize = "IPv4Addr"))]
    pub ip_addr: Option<String>,
    #[serde(rename(deserialize = "IPv6Addr"))]
    pub ip6_addr: Option<String>,
    pub hostname: String,
    #[serde(rename(deserialize = "MACAddr"))]
    pub mac_addr: String,
}

pub fn parse_lan_user_table(xml_str: &str) -> ConnectBoxResult<LanUserTable> {
    println!("{}", xml_str);
    let lan_table = quick_xml::de::from_str(xml_str)?;
    Ok(lan_table)
}
