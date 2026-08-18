use sea_orm::{Database,DatabaseConnection,ConnectOptions};
use std::time::Duration;
use crate::error::global_error::ConfigError;
use crate::constants::db::{DEFAULT_CONN_TIMEOUT, DEFAULT_IDLE_TIMEOUT, DEFAULT_POOL_MAX_CONN, DEFAULT_POOL_MIN_CONN, DEFAULT_VERBOSITY_LOGGING};

pub async fn connect(databse_url: &str) -> Result<DatabaseConnection, ConfigError>{
    let mut opt = ConnectOptions::new(databse_url);
    opt
        .max_connections(DEFAULT_POOL_MAX_CONN)
        .min_connections(DEFAULT_POOL_MIN_CONN)
        .connect_timeout(Duration::from_secs(DEFAULT_CONN_TIMEOUT))
        .idle_timeout(Duration::from_secs(DEFAULT_IDLE_TIMEOUT))
        .sqlx_logging(DEFAULT_VERBOSITY_LOGGING);
    let db = Database::connect(opt).await?;
    Ok(db)
}

#[cfg(test)]
mod tests {
    use sea_orm::{
        DatabaseBackend, MockDatabase, MockExecResult,
    };

    #[tokio::test]
    async fn test_mock_connection() {
        // bikin fake DatabaseConnection tanpa connect ke postgres beneran
        let db = MockDatabase::new(DatabaseBackend::Postgres)
            .append_exec_results(vec![
                MockExecResult {
                    last_insert_id: 1,
                    rows_affected: 1,
                },
            ])
            .into_connection();

        // db ini bisa dipake layaknya DatabaseConnection normal
        assert_eq!(db.get_database_backend(), DatabaseBackend::Postgres);
    }

    #[tokio::test]
    async fn test_connect_butuh_env() {
        // kalau mau test connect() beneran, butuh DATABASE_URL
        // ini lebih ke integration test, bukan unit test
        let url = std::env::var("DATABASE_URL");
        if url.is_err() {
            println!("skip: DATABASE_URL not set");
            return;
        }
        let result = super::connect(&url.unwrap()).await;
        assert!(result.is_ok());
    }
}