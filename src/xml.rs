use serde::Deserialize;

use crate::ConnectBoxResult;

#[derive(Deserialize, Debug)]
pub struct LanUserTable {
    #[serde(rename = "Ethernet")]
    pub ethernet: Devices,

    #[serde(rename = "WIFI")]
    pub wifi: Devices,
}

#[derive(Debug, Deserialize)]
pub struct Devices {
    #[serde(rename = "clientinfo")]
    #[serde(default)]
    pub devices: Vec<Device>,
}

#[derive(Debug, Deserialize)]
pub struct Device {
    #[serde(rename = "IPv4Addr")]
    pub ip_addr: String,
    pub hostname: String,
    #[serde(rename = "MACAddr")]
    pub mac_addr: String,
}

pub(crate) fn parse_lan_user_table(xml_str: &str) -> ConnectBoxResult<LanUserTable> {
    println!("{}", xml_str);
    let lan_table = quick_xml::de::from_str(xml_str)?;
    Ok(lan_table)
}
