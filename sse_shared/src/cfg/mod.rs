pub mod loader;

use crate::error::global_error::ConfigError;

pub trait ServiceConfig: Sized {
    fn from_env() -> Result<Self, ConfigError>;
}