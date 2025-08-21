use diesel::prelude::*;
use diesel::r2d2::{ConnectionManager, Pool};
use std::sync::Arc;

use crate::error::Result;

/// Database connection pool and operations
#[derive(Clone)]
pub struct Database {
    pool: Arc<Pool<ConnectionManager<PgConnection>>>,
}

impl Database {
    pub fn new(pool: Arc<Pool<ConnectionManager<PgConnection>>>) -> Self {
        Self { pool }
    }

    pub fn get_connection(&self) -> Result<diesel::r2d2::PooledConnection<ConnectionManager<PgConnection>>> {
        self.pool.get().map_err(|e| crate::error::AppError::Pool(e))
    }
}

impl From<&Arc<crate::AppState>> for Database {
    fn from(state: &Arc<crate::AppState>) -> Self {
        Self::new(state.db.pool.clone())
    }
} 