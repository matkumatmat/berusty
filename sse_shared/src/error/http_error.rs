use axum::{
    http::StatusCode,
    response::{IntoResponse,Response},
    Json
};
use serde_json::json;
use crate::error::global_error::{
    AppError, AuthError, ConnectionError, PaymentError, RepositoryError
};

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, msg) = match &self {
            AppError::Auth(e)=> auth_status(e),
            AppError::Repository(e) => repo_status(e),
            AppError::Payment(e) => payment_status(e),
            AppError::Connection(e) => connection_status(e),
            AppError::MethodRejected => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Method Not Allowed".to_string()
            ),
            AppError::Config(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Service Configuration Error".to_string()
            ),
            AppError::Internal(msg) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                msg.clone()
            )
        };
        tracing::error!(status = status.as_u16(), error = %self, "request error");
        (status, Json(json!({ "error": msg }))).into_response() // ← ini yang build Response-nya        
    }
}

fn connection_status(e:&ConnectionError) -> (StatusCode, String) {
    match e {
        ConnectionError::MovedPermanent => (StatusCode::MOVED_PERMANENTLY, e.to_string()),
        ConnectionError::PermRedirect => (StatusCode::PERMANENT_REDIRECT, e.to_string()),
        ConnectionError::TempRedirect => (StatusCode::TEMPORARY_REDIRECT, e.to_string()),
        ConnectionError::RequestTimeOut => (StatusCode::REQUEST_TIMEOUT, e.to_string())
    }
}

fn payment_status(e:&PaymentError) -> (StatusCode, String){
    match e {
        PaymentError::PaymentRequired => (StatusCode::PAYMENT_REQUIRED, e.to_string())
    }
}

fn auth_status(e:&AuthError) -> (StatusCode, String){
    match e {
        AuthError::InvalidCredentials => (StatusCode::UNAUTHORIZED, e.to_string()),
        AuthError::TokenExpired => (StatusCode::UNAUTHORIZED, e.to_string()),
        AuthError::TokenInvalid(_) => (StatusCode::UNAUTHORIZED, e.to_string()),
        AuthError::Unauthorized => (StatusCode::UNAUTHORIZED, e.to_string()),
        AuthError::Forbidden => (StatusCode::FORBIDDEN, e.to_string()),
        AuthError::UserNotFound => (StatusCode::CONFLICT, e.to_string()),
        AuthError::Conflict => (StatusCode::NOT_FOUND, e.to_string()),
        AuthError::Proxy => (StatusCode::PROXY_AUTHENTICATION_REQUIRED, e.to_string()),
        AuthError::Hash(_) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
        AuthError::Internal(_) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string())
    }
}

fn repo_status(e:&RepositoryError) -> (StatusCode, String){
    match e {
        RepositoryError::Internal(_) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
        RepositoryError::Conflict => (StatusCode::CONFLICT, e.to_string()),
        RepositoryError::NotFound => (StatusCode::NOT_FOUND, e.to_string())
    }
}
