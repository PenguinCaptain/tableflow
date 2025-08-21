use async_graphql::Guard;
use async_graphql::{Context, FieldResult, Object, ID};
use std::sync::Arc;

use crate::AppState;
use crate::{
    repositories::models::SessionUpdates,
    services::{models::*, AuthService, UserService},
};

#[derive(Default)]
pub struct UserQuery;

#[Object(cache_control(max_age = 0), guard = "InternalGuard")]
impl UserQuery {
    async fn user(&self, ctx: &Context<'_>, id: ID) -> FieldResult<Option<User>> {
        let user_service = ctx.data::<Arc<UserService>>()?;
        let id = uuid::Uuid::try_from(id).map_err(|_| async_graphql::Error::new("Invalid ID"))?;
        Ok(user_service.get_user(id)?)
    }

    async fn user_by_email(&self, ctx: &Context<'_>, email: String) -> FieldResult<Option<User>> {
        let user_service = ctx.data::<Arc<UserService>>()?;
        Ok(user_service.get_user_by_email(&email)?)
    }

    async fn verify_user(
        &self,
        ctx: &Context<'_>,
        id: ID,
        password: String,
    ) -> FieldResult<Option<User>> {
        let user_service = ctx.data::<Arc<UserService>>()?;
        let uid = uuid::Uuid::try_from(id).map_err(|_| async_graphql::Error::new("Invalid ID"))?;
        Ok(user_service.verify_user_password(uid, &password)?)
    }

    async fn account(
        &self,
        ctx: &Context<'_>,
        provider: String,
        provider_account_id: String,
    ) -> FieldResult<Option<Account>> {
        let auth_service = ctx.data::<Arc<AuthService>>()?;
        Ok(auth_service.get_account(&provider, &provider_account_id)?)
    }

    async fn session_by_token(
        &self,
        ctx: &Context<'_>,
        session_token: String,
    ) -> FieldResult<Option<Session>> {
        let auth_service = ctx.data::<Arc<AuthService>>()?;
        Ok(auth_service.get_session(&session_token)?)
    }
}

#[derive(Default)]
pub struct UserMutation;

#[Object(cache_control(no_cache), guard = "InternalGuard")]
impl UserMutation {
    async fn create_user(&self, ctx: &Context<'_>, input: CreateUserInput) -> FieldResult<User> {
        let user_service = ctx.data::<Arc<UserService>>()?;
        Ok(user_service.create_user(input)?)
    }

    async fn update_user(
        &self,
        ctx: &Context<'_>,
        id: ID,
        input: UpdateUserInput,
    ) -> FieldResult<User> {
        let user_service = ctx.data::<Arc<UserService>>()?;
        let id = uuid::Uuid::try_from(id)?;
        Ok(user_service.update_user(id, input)?)
    }

    async fn delete_user(&self, ctx: &Context<'_>, id: ID) -> FieldResult<Option<User>> {
        let user_service = ctx.data::<Arc<UserService>>()?;
        let id = uuid::Uuid::try_from(id)?;
        Ok(user_service.delete_user(id)?)
    }

    async fn set_user_password(
        &self,
        ctx: &Context<'_>,
        id: ID,
        password: String,
    ) -> FieldResult<bool> {
        let user_service = ctx.data::<Arc<UserService>>()?;
        let id = uuid::Uuid::try_from(id)?;
        user_service.set_user_password(id, &password)?;
        Ok(true)
    }

    // Session mutations
    async fn create_session(
        &self,
        ctx: &Context<'_>,
        input: CreateSessionInput,
    ) -> FieldResult<Session> {
        let auth_service = ctx.data::<Arc<AuthService>>()?;
        let session = auth_service.create_session(input)?;
        Ok(session)
    }

    async fn update_session(
        &self,
        ctx: &Context<'_>,
        session_token: String,
        input: UpdateSessionInput,
    ) -> FieldResult<Session> {
        let auth_service = ctx.data::<Arc<AuthService>>()?;
        let updates = SessionUpdates {
            expires: input.expires.map(|d| d.into()),
        };
        let updated = auth_service
            .update_session(&session_token, updates)?
            .ok_or_else(|| async_graphql::Error::new("Session not found"))?;
        Ok(updated)
    }

    async fn delete_session(
        &self,
        ctx: &Context<'_>,
        session_token: String,
    ) -> FieldResult<Option<Session>> {
        let auth_service = ctx.data::<Arc<AuthService>>()?;
        let deleted = auth_service.delete_session(&session_token)?;
        Ok(deleted)
    }

    // Account mutations
    async fn create_account(
        &self,
        ctx: &Context<'_>,
        input: LinkAccountInput,
    ) -> FieldResult<Account> {
        let auth_service = ctx.data::<Arc<AuthService>>()?;
        let account = auth_service.create_account(input)?;
        Ok(account)
    }

    async fn delete_account(
        &self,
        ctx: &Context<'_>,
        provider: String,
        provider_account_id: String,
    ) -> FieldResult<Option<Account>> {
        let auth_service = ctx.data::<Arc<AuthService>>()?;
        let account = auth_service.delete_account(&provider, &provider_account_id)?;
        Ok(account)
    }

    // Verification token mutations
    async fn create_verification_token(
        &self,
        ctx: &Context<'_>,
        input: CreateVerificationTokenInput,
    ) -> FieldResult<VerificationToken> {
        let auth_service = ctx.data::<Arc<AuthService>>()?;
        let vt = auth_service.create_verification_token(input)?;
        Ok(vt)
    }

    async fn consume_verification_token(
        &self,
        ctx: &Context<'_>,
        identifier: String,
        token: String,
    ) -> FieldResult<VerificationToken> {
        let auth_service = ctx.data::<Arc<AuthService>>()?;
        let vt = auth_service.consume_verification_token(&identifier, &token)?;
        Ok(vt)
    }
}

pub struct InternalGuard;

impl Guard for InternalGuard {
    async fn check(&self, ctx: &Context<'_>) -> async_graphql::Result<()> {
        let state = ctx.data::<Arc<AppState>>()?;
        if !state.config.internal_auth_enabled {
            return Ok(());
        }

        let err = || async_graphql::Error::new("Unauthorized");

        let headers = ctx.data_opt::<axum::http::HeaderMap>().ok_or_else(err)?;

        let header = headers
            .get("x-internal-auth")
            .and_then(|v| v.to_str().ok())
            .map(str::to_owned);

        let header = header.ok_or_else(err)?;
        if header == state.env_vars.internal_auth_secret {
            return Ok(());
        }

        Err(err())
    }
}

// pub type UserAppSchema = Schema<UserQuery, UserMutation, EmptySubscription>;

// pub fn create_user_schema(
//     user_service: Arc<UserService>,
//     auth_service: Arc<AuthService>,
//     state: Arc<AppState>,
// ) -> UserAppSchema {
//     Schema::build(UserQuery, UserMutation, EmptySubscription)
//         .data(state)
//         .data(user_service)
//         .data(auth_service)
//         .finish()
// }
