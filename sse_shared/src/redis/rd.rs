use redis::{
    Client,
    aio::ConnectionManager
};
use crate::error::global_error::ConfigError;
use deadpool_redis::{
    Config,
    Pool,
    Runtime
};

pub async fn light_connect(redis_url : &str) -> Result<ConnectionManager, ConfigError>{
    let client = Client::open(redis_url)?;
    let manager = ConnectionManager::new(client).await?;
    Ok(manager)
}

pub async fn heavy_connect(redis_url : &str) -> Result<Pool, ConfigError> {
    let cfg = Config::from_url(redis_url);
    let pool = cfg
        .create_pool(Some(Runtime::Tokio1))
        .map_err(|e|ConfigError::Parse(e.to_string()))?;
    Ok(pool)
}


#[cfg(test)]
mod tests {
    use super::*;

    fn init_tracing() {
        let _ = tracing_subscriber::fmt()
            .with_test_writer()  // ← output ke test console
            .try_init();         // ← try_ biar ga panic kalau dipanggil berkali-kali
    }

    #[tokio::test]
    async fn test_heavy_connect_invalid_url() {
        init_tracing();
        let result = heavy_connect("bukan_url").await;
        if let Err(ref e) = result {
            tracing::error!("connect failed: {}", e); // ← sekarang keliatan
        }
        assert!(result.is_err());
    }

    // ✓ test error path tanpa redis
    #[tokio::test]
    async fn test_light_connect_invalid_url() {
        let result = light_connect("bukan_url").await;
        assert!(result.is_err());
    }

    // ⚠ butuh redis beneran
    #[tokio::test]
    async fn test_light_connect_butuh_redis() {
        let url = std::env::var("REDIS_URL");
        if url.is_err() {
            println!("skip: REDIS_URL not set");
            return;
        }
        let result = light_connect(&url.unwrap()).await;
        assert!(result.is_ok());
    }
}