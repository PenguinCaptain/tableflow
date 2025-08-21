use std::sync::Arc;

use chrono::{DateTime, Utc};
use uuid::Uuid;
use tracing::{instrument, warn};

use crate::{
    error::Result, repositories::{models::*, UserRepository}, services::{models::*, user::UserService},
};

/// Authentication service for managing users, sessions, and accounts
pub struct AuthService {
    repository: Arc<UserRepository>,
    user_service: Arc<UserService>,
}

impl AuthService {
    pub fn new(repository: Arc<UserRepository>, user_service: Arc<UserService>) -> Self {
        Self {
            repository,
            user_service,
        }
    }

    /// Get a session by token
    #[instrument(skip(self))]
    pub fn get_session(&self, session_token: &str) -> Result<Option<Session>> {
        self.repository
            .get_session(session_token)
            .map(|session| session.map(|session| session.into()))
    }

    /// Create a new session
    #[instrument(skip(self))]
    pub fn create_session(&self, input: CreateSessionInput) -> Result<Session> {
        let new_session = NewDbSession {
            user_id: Uuid::try_from(input.user_id).map_err(|_| {
                crate::error::AppError::Validation("Invalid user ID".to_string())
            })?,
            session_token: input.session_token,
            expires: input.expires.into(),
        };
        self.repository
            .create_session(new_session)
            .map(|session| session.into())
    }

    /// Update a session
    #[instrument(skip(self))]
    pub fn update_session(&self, session_token: &str, updates: SessionUpdates) -> Result<Option<Session>> {
        self.repository
            .update_session(session_token, updates)
            .map(|opt| opt.map(|dto| dto.into()))
    }

    /// Delete a session
    #[instrument(skip(self))]
    pub fn delete_session(&self, session_token: &str) -> Result<Option<Session>> {
        self.repository
            .delete_session(session_token)
            .map(|opt| opt.map(|dto| dto.into()))
    }

        /// Get user accounts
    #[instrument(skip(self))]
    pub fn get_user_accounts(&self, id: Uuid) -> Result<Vec<Account>> {
            self.repository
                .get_accounts(id)
                .map(|accounts| accounts.into_iter().map(|account| account.into()).collect())
        }

    /// Get an account by provider and provider account ID
    #[instrument(skip(self))]
    pub fn get_account(
        &self,
        provider: &str,
        provider_account_id: &str,
    ) -> Result<Option<Account>> {
        self.repository
            .get_account(provider, provider_account_id)
            .map(|account| account.map(|account| account.into()))
    }

    /// Create a new account
    #[instrument(skip(self))]
    pub fn create_account(&self, input: LinkAccountInput) -> Result<Account> {
        let new_account = NewDbAccount {
            user_id: Uuid::try_from(input.user_id).map_err(|_| {
                crate::error::AppError::Validation("Invalid user ID".to_string())
            })?,
            type_: input.type_,
            provider: input.provider,
            provider_account_id: input.provider_account_id,
            refresh_token: input.refresh_token,
            access_token: input.access_token,
            expires_at: input.expires_at,
            token_type: input.token_type,
            scope: input.scope,
            session_state: input.session_state,
            id_token: input.id_token,
        };
        self.repository
            .create_account(new_account)
            .map(|account| account.into())
    }

    /// Delete an account
    #[instrument(skip(self))]
    pub fn delete_account(&self, provider: &str, provider_account_id: &str) -> Result<Option<Account>> {
        self.repository
            .delete_account(provider, provider_account_id)
            .map(|opt| opt.map(|dto| dto.into()))
    }

    /// Create verification token
    #[instrument(skip(self))]
    pub fn create_verification_token(&self, input: CreateVerificationTokenInput) -> Result<VerificationToken> {
        let new_token = NewDbVerificationToken {
            identifier: input.identifier,
            token: input.token,
            expires: input.expires.into(),
        };
        self.repository
            .create_verification_token(new_token)
            .map(|vt| vt.into())
    }

    /// Consume (delete) verification token
    #[instrument(skip(self))]
    pub fn consume_verification_token(&self, identifier: &str, token: &str) -> Result<VerificationToken> {
        self.repository
            .delete_verification_token(identifier, token)
            .map(|vt| vt.into())
    }

    /// Validate a session token and return the associated user
    #[instrument(skip(self))]
    pub fn validate_session(&self, session_token: &str) -> Result<Option<User>> {
        if let Some(session) = self.get_session(session_token)? {
            if DateTime::<Utc>::from(session.expires) > Utc::now() {
                let user_id = Uuid::try_from(session.user.id).map_err(|_| {
                    crate::error::AppError::Validation("Invalid user ID".to_string())
                })?;
                return self.user_service.get_user(user_id);
            }
            warn!("Session expired");
        }
        Ok(None)
    }
}
