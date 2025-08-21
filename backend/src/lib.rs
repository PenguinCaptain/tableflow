//! TableFlow GraphQL Backend
//!
//! A modular GraphQL backend built with Axum, Diesel, and Async-GraphQL.

pub mod config;
pub mod db;
pub mod error;
pub mod graphql;
pub mod repositories;
pub mod services;
pub mod bootstrap;

pub use config::Config;
pub use db::*;
pub use error::{AppError, Result};
pub use graphql::*;
pub use services::*;
pub use repositories::schema;

use crate::config::EnvVars;

/// Application state shared across all handlers
#[derive(Clone)]
pub struct AppState {
    pub db: Database,
    pub config: Config,
    pub env_vars: EnvVars,
}

