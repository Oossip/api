use dashmap::DashMap;
use std::{
    sync::Arc,
    time::{Duration, Instant},
};

#[derive(Clone, Debug)]
struct CacheEntryValue<V> {
    value: V,
    expires_at: Instant,
}

#[derive(Clone)]
pub struct InMemoryCache<V>
where
    V: Clone,
{
    map: DashMap<String, CacheEntryValue<V>>,
    ttl: Duration,
}

impl<V> InMemoryCache<V>
where
    V: Clone,
{
    pub fn new(ttl: Duration) -> Self {
        Self {
            map: DashMap::new(),
            ttl,
        }
    }

    pub fn insert(&self, key: String, value: V) {
        let entry = CacheEntryValue {
            value,
            expires_at: Instant::now() + self.ttl,
        };
        self.map.insert(key, entry);
    }

    pub fn get(&self, key: &str) -> Option<V> {
        println!("In cache memeory");
        if let Some(entry) = self.map.get(key) {
            if Instant::now() < entry.expires_at {
                return Some(entry.value.clone());
            } else {
                self.map.remove(key); // expired
            }
        }
        None
    }
}
