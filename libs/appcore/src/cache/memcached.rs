use std::fmt;

use memcache::{Client, FromMemcacheValueExt};

use crate::{
    common::{AppResult, error::app::AppError},
    config::Config,
};

#[derive(Clone)]
pub struct CacheWithMemcache {
    client: Client,
}

impl fmt::Debug for CacheWithMemcache {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CacheWithMemcache")
            .field("client", &"<redacted>")
            .finish()
    }
}

impl CacheWithMemcache {
    pub async fn new(config: &Config) -> Self {
        let config = config.clone();

        let client = memcache::connect(config.memcache_uri).unwrap();

        Self { client }
    }

    pub async fn set(&self, key: &str, value: String, exp: u32) -> AppResult<()> {
        self.client
            .set(key, value, exp)
            .map_err(|e| AppError::CacheMemcacheError(e))
    }

    pub async fn get<T: FromMemcacheValueExt>(&self, key: &str) -> AppResult<Option<T>> {
        self.client
            .get::<T>(key)
            .map_err(|e| AppError::CacheMemcacheError(e))
    }

    pub async fn delete(&self, key: &str) -> AppResult<bool> {
        self.client
            .delete(key)
            .map_err(|e| AppError::CacheMemcacheError(e))
    }
}
