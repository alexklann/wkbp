use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

const CACHE_PATH: &str = ".cache/wkbp/bunpro_token.toml";

#[derive(Deserialize, Serialize)]
struct TokenCache {
    token: String,
    expires_at: u64, // unix timestamp
}

pub fn save_token(token: &str, ttl_secs: u64) {
    let expires_at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
        + ttl_secs;

    let cache = TokenCache {
        token: token.to_string(),
        expires_at,
    };

    let path = dirs::home_dir().unwrap().join(CACHE_PATH);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, toml::to_string(&cache).unwrap()).unwrap();
}

pub fn load_token() -> Option<String> {
    let path = dirs::home_dir().unwrap().join(CACHE_PATH);
    let contents = std::fs::read_to_string(&path).ok()?;
    let cache: TokenCache = toml::from_str(&contents).ok()?;

    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();

    if now < cache.expires_at {
        Some(cache.token)
    } else {
        None
    }
}
