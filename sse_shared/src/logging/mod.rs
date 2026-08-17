use tracing_subscriber::{
    layer::SubscriberExt,
    util::SubscriberInitExt,
    EnvFilter,
    fmt
};

use crate::error::global_error::AppError;

pub enum LogFormat {
    Pretty,
    Json
}

pub fn init(format:LogFormat, service: &'static str)-> Result<(), AppError>{
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| "info".into());

    match format{
        LogFormat::Pretty => {
            tracing_subscriber::registry()
                .with(filter)
                .with(fmt::layer()
                    .pretty()
                    .with_target(true)
                )
                .try_init()
                .map_err(|e| AppError::Internal(e.to_string()))?;
        },
        LogFormat::Json => {
            tracing_subscriber::registry()
                .with(filter)
                .with(fmt::layer()
                    .json()
                    .with_target(true))
                .try_init()
                .map_err(|e| AppError::Internal(e.to_string()))?;                
        }
    }         
    tracing::info!(service = service, "logging initialized");
    Ok(())
}

#[cfg(test)]
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_init_pretty() {
        init(LogFormat::Pretty, "test_service").ok();
        tracing::info!("pretty format initialized");
    }

    #[test]
    fn test_init_json() {
        init(LogFormat::Json, "test_service").ok();
        tracing::info!("json format initialized");
    }

    #[test]
    fn test_log_levels() {
        init(LogFormat::Pretty, "test_service").ok();
        tracing::debug!("debug message");
        tracing::info!("info message");
        tracing::warn!("warn message");
        tracing::error!("error message");
    }
}