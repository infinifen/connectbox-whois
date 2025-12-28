pub mod serve;
pub mod xml;

use std::sync::Arc;

use chrono::{DateTime, Duration, Local};
use indexmap::IndexMap;
use reqwest::{
    Url,
    header::{HeaderMap, HeaderValue},
};
use reqwest_cookie_store::{CookieStore, CookieStoreRwLock};
use sha2::{Digest, Sha256};
use std::sync::RwLock;
use thiserror::Error;
use xml::{LanUserTable, parse_lan_user_table};

pub type ConnectBoxResult<T> = Result<T, ConnectBoxError>;

pub struct ConnectBoxClient {
    base_url: Url,
    client: reqwest::Client,
    cookie_store: Arc<CookieStoreRwLock>,
    pwd_sha256: String,
    cache: Arc<RwLock<LanUserTableCache>>,
}

#[derive(Debug, Error)]
pub enum ConnectBoxError {
    #[error("reqwest error")]
    ReqwestError(#[from] reqwest::Error),
    #[error("invalid password provided")]
    IncorrectAuth,
    #[error("XML read error")]
    XMLError(#[from] quick_xml::DeError),
    #[error("SQL query error")]
    SQLError(#[from] sqlx::Error),
}

impl ConnectBoxClient {
    pub fn new(
        base_url: Url,
        pwd: &str,
        cache_duration: Duration,
    ) -> ConnectBoxResult<ConnectBoxClient> {
        let builder = reqwest::Client::builder();
        let cookie_store = CookieStore::new();
        let cookie_store = Arc::new(CookieStoreRwLock::new(cookie_store));
        let mut headers = HeaderMap::new();
        headers.insert("User-Agent", HeaderValue::from_static("urmom/69.420"));
        let client = builder
            .cookie_provider(Arc::clone(&cookie_store))
            .connection_verbose(true)
            .default_headers(headers)
            .build()?;

        let mut hasher = Sha256::new();
        hasher.update(pwd);

        Ok(Self {
            cookie_store,
            base_url,
            client,
            pwd_sha256: format!("{:x}", hasher.finalize()),
            cache: Arc::new(RwLock::new(LanUserTableCache::new(cache_duration))),
        })
    }

    pub async fn get_login_page(&self) -> Result<(), reqwest::Error> {
        let login_page_url = self.base_url.join("common_page/login.html").unwrap(); // this is a static string, we know this isn't going to fail
        self.client
            .get(login_page_url)
            .send()
            .await?
            .text()
            .await
            .map(|_| ()) // this is basically only here to populate the sessionToken cookie
    }

    pub fn get_form_with_stupid_token(&self) -> IndexMap<&'static str, String> {
        let mut form = IndexMap::new();
        let store = self.cookie_store.read().unwrap();
        if let Some(cookie) = store.iter_any().find(|c| c.name() == "sessionToken") {
            form.insert("token", cookie.value_trimmed().to_string());
        }
        form
    }

    pub async fn login(&self) -> ConnectBoxResult<()> {
        self.get_login_page().await?;
        let auth_url = self.base_url.join("xml/setter.xml").unwrap();
        let mut post_data = self.get_form_with_stupid_token();
        post_data.insert("fun", "15".to_string());
        post_data.insert("Username", "NULL".to_string());
        post_data.insert("Password", self.pwd_sha256.clone());
        let auth_res = self.client.post(auth_url).form(&post_data).send().await?;

        let text = auth_res.text().await?;
        if let Some(("successful", sid)) = text.split_once(';') {
            Ok(())
        } else {
            Err(ConnectBoxError::IncorrectAuth)
        }
    }

    pub async fn get_connected_devices_raw(&self) -> ConnectBoxResult<String> {
        self.login().await?;
        let auth_url = self.base_url.join("xml/getter.xml").unwrap();
        let mut post_data = self.get_form_with_stupid_token();
        post_data.insert("fun", "123".to_string());
        self.client
            .post(auth_url)
            .form(&post_data)
            .send()
            .await?
            .text()
            .await
            .map_err(Into::into)
    }

    async fn get_connected_devices_internal(
        &self,
        force_update: bool,
    ) -> ConnectBoxResult<LanUserTable> {
        let now = chrono::Local::now();
        // consider returning from cache at all only if force update is false
        if !force_update {
            let cache_guard = self.cache.read().expect("poisoned rwlock");
            let next_update = cache_guard.last_updated + cache_guard.max_allowed_age;
            if now < next_update {
                return Ok(cache_guard.cache.clone()); // just clone all the things i don't get paid enough to move out of a RwLock in any sensible way
            }
        }

        let xml_str = self.get_connected_devices_raw().await?;
        let new_table = parse_lan_user_table(&xml_str)?;
        let mut cache_guard = self.cache.write().expect("poisoned rwlock");
        cache_guard.last_updated = now;
        cache_guard.cache = new_table.clone();
        Ok(new_table)
    }

    pub async fn get_connected_devices(&self) -> ConnectBoxResult<LanUserTable> {
        self.get_connected_devices_internal(false).await
    }

    pub async fn force_refresh(&self) -> ConnectBoxResult<LanUserTable> {
        self.get_connected_devices_internal(true).await
    }

    pub fn last_updated(&self) -> DateTime<Local> {
        let cache_guard = self.cache.read().expect("poisoned rwlock");
        cache_guard.last_updated
    }
}

pub struct LanUserTableCache {
    pub(crate) cache: LanUserTable,
    pub(crate) last_updated: DateTime<Local>,
    pub(crate) max_allowed_age: Duration,
}

impl LanUserTableCache {
    pub fn new(max_allowed_age: Duration) -> Self {
        Self {
            cache: Default::default(),
            last_updated: DateTime::from_timestamp_nanos(0).with_timezone(&Local),
            max_allowed_age,
        }
    }
}
