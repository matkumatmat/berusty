use thiserror::Error;

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("[ERR] : database connection failed: {0}")]
    Database(#[from] sea_orm::DbErr),

    #[error("[ERR] : redis connection failed: {0}")]
    Redis(#[from] redis::RedisError),

    #[error("[ERR] : redis pool error: {0}")]
    RedisPool(#[from] deadpool_redis::CreatePoolError),    

    #[error("[ERR] : env variable not found: {0}")]
    EnvVar(#[from] std::env::VarError),

    #[error("[ERR] : .env load failed: {0}")]
    DotEnvLoad(#[from] dotenvy::Error),

    #[error("[ERR] : invalid config value: {0}")]
    Parse(String),
}

#[derive(Debug, Error)]
pub enum AuthError{
    #[error("[ERR] : Invalid Credentials")]
    InvalidCredentials,

    #[error("[ERR] : Token Expired")]
    TokenExpired,

    #[error("[ERR] : Token invalid: {0}")]
    TokenInvalid(String),
    
    #[error("[ERR] : unauthorized actions")]
    Unauthorized,

    #[error("[ERR] : Forbidden Access")]
    Forbidden, 

    #[error("[ERR] : User Not Found Error")]
    UserNotFound,

    #[error("[ERR] : User already exists")]
    Conflict,

    #[error("[ERR] : Proxy Authentication Required")]
    Proxy,

    #[error("[ERR] : Encryption Error")]
    Hash(String),

    #[error("[ERR] : internal error: {0}")]
    Internal(String),    
}

#[derive(Debug, Error)]
pub enum RepositoryError{
    #[error("[ERR] : not found")]
    NotFound,
    
    #[error("[ERR] : record already exists")]
    Conflict,

    #[error("[ERR] : internal error: {0}")]
    Internal(String), 
}

#[derive(Debug,Error)]
pub enum ConnectionError{
    #[error("[ERR] : moved permanently")]
    MovedPermanent,

    #[error("[ERR] : Temporary Redirect")]
    TempRedirect,

    #[error("[ERR] : Permanent Redirect")]
    PermRedirect,

    #[error("[ERR] : Requests Timeout")]
    RequestTimeOut,
}

#[derive(Debug,Error)]
pub enum PaymentError{
    #[error("[ERR] : Payment Required")]
    PaymentRequired
}

#[derive(Debug, Error)]
pub enum AppError{
    #[error(transparent)]
    Config(#[from] ConfigError),

    #[error(transparent)]
    Connection(#[from] ConnectionError),
    
    #[error(transparent)]
    Auth(#[from] AuthError),

    #[error(transparent)]
    Payment(#[from]PaymentError),
    
    #[error(transparent)]
    Repository(#[from] RepositoryError),

    #[error("[ERR] : Method Not Allowed")]
    MethodRejected,

    #[error("[ERR] : internal error: {0}")]
    Internal(String), 
}