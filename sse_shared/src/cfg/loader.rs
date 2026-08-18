use crate::error::global_error::ConfigError;
use dotenvy::dotenv;

pub fn load_env() -> Result<(), ConfigError>{
    dotenv().map_err(ConfigError::DotEnvLoad)?;
    Ok(())
}

pub fn get_env(key: &str) -> Result<String, ConfigError> {
    std::env::var(key).map_err(|e| {
        tracing::error!(key = key , "missing env variable");
        ConfigError::EnvVar(e)
    })
}

pub fn get_env_or(key: &str, default: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| default.to_string())
}


// EXAMPLE USE CASE on service/config service:
// // sse_auth/src/cfg/mod.rs
// use sse_shared::cfg::{ServiceConfig, loader::get_env};
// use sse_shared::error::global_error::ConfigError;

// pub struct AuthConfig {
//     pub database_url: String,
//     pub redis_url: String,
//     pub jwt_secret: String,
// }

// impl ServiceConfig for AuthConfig {
//     fn from_env() -> Result<Self, ConfigError> {
//         Ok(Self {
//             database_url: get_env("AUTH_DATABASE_URL")?,
//             redis_url: get_env("REDIS_URL")?,
//             jwt_secret: get_env("JWT_SECRET")?,
//         })
//     }
// }


// EXAMPLE USECASE on main
// use sse_shared::cfg::{ServiceConfig, loader::load_env};

// #[tokio::main]
// async fn main() -> Result<(), AppError> {
//     load_env()?;
//     sse_shared::logging::init(LogFormat::Json, "sse_auth")?;
    
//     let config = AuthConfig::from_env()?;
//     let db = sse_shared::postgres::pg::connect(&config.database_url).await?;
//     let redis = sse_shared::redis::rd::heavy_connect(&config.redis_url).await?;
    
//     Ok(())
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_env_missing() {
        let result = get_env("PASTI_GA_ADA_ENV_INI");
        assert!(result.is_err());
    }

    #[test]
    fn test_get_env_or_default() {
        let val = get_env_or("PASTI_GA_ADA_ENV_INI", "default_value");
        assert_eq!(val, "default_value");
    }

    #[test]
    fn test_get_env_found() {
        unsafe {
            std::env::set_var("TEST_KEY", "test_value");
        }
        let val = get_env("TEST_KEY").unwrap();
        assert_eq!(val, "test_value");
    }
}
