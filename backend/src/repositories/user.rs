use crate::{db::Database, error::Result, repositories::models::*};
use diesel::prelude::*;
use uuid::Uuid;
// Keep repository free from hashing logic

/// Repository for user data access
pub struct UserRepository {
    db: Database,
}

impl UserRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    /// Get a user by ID
    pub fn find_by_id(&self, user_id: Uuid) -> Result<Option<DbUser>> {
        let mut conn = self.db.get_connection()?;

        use crate::schema::users::dsl::*;

        users
            .filter(id.eq(user_id))
            .first::<DbUser>(&mut conn)
            .optional()
            .map_err(|e| crate::error::AppError::Database(e))
    }

    /// Get a user by email
    pub fn find_by_email(&self, user_email: &str) -> Result<Option<DbUser>> {
        let mut conn = self.db.get_connection()?;

        use crate::schema::users::dsl::*;

        users
            .filter(email.eq(user_email))
            .first::<DbUser>(&mut conn)
            .optional()
            .map_err(|e| crate::error::AppError::Database(e))
    }

    // Hashing/verification moved to service layer; repository stays data-only

    /// Create a new user
    pub fn create(&self, new_user: NewDbUser) -> Result<DbUser> {
        let mut conn = self.db.get_connection()?;

        diesel::insert_into(crate::schema::users::table)
            .values(&new_user)
            .get_result::<DbUser>(&mut conn)
            .map_err(|e| crate::error::AppError::Database(e))
    }

     /// Update password_hash directly (service produces the stored string)
     pub fn update_password_hash(&self, user_id_param: Uuid, stored_hash: &str) -> Result<()> {
         let mut conn = self.db.get_connection()?;
         use crate::schema::users::dsl::*;
         diesel::update(users.filter(id.eq(user_id_param)))
             .set(password_hash.eq(Some(stored_hash.to_string())))
             .execute(&mut conn)
             .map_err(|e| crate::error::AppError::Database(e))?;
         Ok(())
     }

     /// Fetch user by id (to get stored password_hash)
     pub fn get_user_with_password(&self, user_id_param: Uuid) -> Result<Option<DbUser>> {
         self.find_by_id(user_id_param)
     }

    /// Update a user
    pub fn update(&self, user_id: Uuid, updates: UserUpdates) -> Result<DbUser> {
        let mut conn = self.db.get_connection()?;

        use crate::schema::users::dsl::*;

        let query = diesel::update(users).filter(id.eq(user_id)).set(updates);

        query
            .get_result::<DbUser>(&mut conn)
            .map_err(|e| crate::error::AppError::Database(e))
    }

    /// Delete a user
    pub fn delete(&self, user_id: Uuid) -> Result<Option<DbUser>> {
        let mut conn = self.db.get_connection()?;

        use crate::schema::users::dsl::*;

        diesel::delete(users.filter(id.eq(user_id)))
            .get_result::<DbUser>(&mut conn)
            .optional()
            .map_err(|e| crate::error::AppError::Database(e))
    }

    /// Get user accounts
    pub fn get_accounts(&self, account_user_id: Uuid) -> Result<Vec<AccountDTO>> {
        let mut conn = self.db.get_connection()?;

        use crate::schema::accounts::dsl::*;
        use crate::schema::users;

        let result = accounts
            .filter(user_id.eq(account_user_id))
            .inner_join(users::table)
            .select((accounts::all_columns(), users::all_columns))
            .load::<(DbAccount, DbUser)>(&mut conn)
            .map_err(|e| crate::error::AppError::Database(e))?;

        Ok(result
            .into_iter()
            .map(|(account, user)| AccountDTO { account, user })
            .collect())
    }

    /// Get user reviews
    pub fn get_reviews(&self, review_user_id: Uuid) -> Result<Vec<DbReview>> {
        let mut conn = self.db.get_connection()?;

        use crate::schema::reviews::dsl::*;

        reviews
            .filter(user_id.eq(review_user_id))
            .load::<DbReview>(&mut conn)
            .map_err(|e| crate::error::AppError::Database(e))
    }

    /// Get session by token
    pub fn get_session(&self, session_token_param: &str) -> Result<Option<SessionDTO>> {
        let mut conn = self.db.get_connection()?;

        use crate::schema::sessions::dsl::*;
        use crate::schema::users;

        let result = sessions
            .inner_join(users::table)
            .filter(session_token.eq(session_token_param))
            .select((sessions::all_columns(), users::all_columns))
            .first::<(DbSession, DbUser)>(&mut conn)
            .optional()
            .map_err(|e| crate::error::AppError::Database(e))?;
        match result {
            Some((session, user)) => Ok(Some(SessionDTO { session, user })),
            None => Ok(None),
        }
    }

    /// Create a new session
    pub fn create_session(&self, new_session: NewDbSession) -> Result<SessionDTO> {
        let mut conn = self.db.get_connection()?;

        let user = self.find_by_id(new_session.user_id)?;
        let user =
            user.ok_or_else(|| crate::error::AppError::NotFound("User not found".to_string()))?;

        let result = diesel::insert_into(crate::schema::sessions::table)
            .values(&new_session)
            .get_result::<DbSession>(&mut conn)
            .map_err(|e| crate::error::AppError::Database(e))?;

        Ok(SessionDTO {
            session: result,
            user: user,
        })
    }

    /// Get account by provider and provider account ID
    pub fn get_account(
        &self,
        provider_param: &str,
        provider_account_id_param: &str,
    ) -> Result<Option<AccountDTO>> {
        let mut conn = self.db.get_connection()?;

        use crate::schema::accounts::dsl::*;
        use crate::schema::users;

        let result = accounts
            .inner_join(users::table)
            .filter(provider.eq(provider_param))
            .filter(provider_account_id.eq(provider_account_id_param))
            .select((accounts::all_columns(), users::all_columns))
            .first::<(DbAccount, DbUser)>(&mut conn)
            .optional()
            .map_err(|e| crate::error::AppError::Database(e))?;

        match result {
            Some((account, user)) => Ok(Some(AccountDTO { account, user })),
            None => Ok(None),
        }
    }

    /// Create a new account
    pub fn create_account(&self, new_account: NewDbAccount) -> Result<AccountDTO> {
        let mut conn = self.db.get_connection()?;

        let user = self.find_by_id(new_account.user_id)?;
        let user =
            user.ok_or_else(|| crate::error::AppError::NotFound("User not found".to_string()))?;

        let result = diesel::insert_into(crate::schema::accounts::table)
            .values(&new_account)
            .get_result::<DbAccount>(&mut conn)
            .map_err(|e| crate::error::AppError::Database(e))?;

        Ok(AccountDTO {
            account: result,
            user: user,
        })
    }

    /// Delete an account by provider and provider account ID, returning the deleted record joined with user
    pub fn delete_account(&self, provider_param: &str, provider_account_id_param: &str) -> Result<Option<AccountDTO>> {
        let mut conn = self.db.get_connection()?;

        use crate::schema::accounts::dsl as acc;
        use crate::schema::users::dsl as usr;

        // Fetch the account with joined user before deletion
        let to_delete = acc::accounts
            .inner_join(usr::users)
            .filter(acc::provider.eq(provider_param))
            .filter(acc::provider_account_id.eq(provider_account_id_param))
            .select((acc::accounts::all_columns(), usr::users::all_columns()))
            .first::<(DbAccount, DbUser)>(&mut conn)
            .optional()
            .map_err(|e| crate::error::AppError::Database(e))?;

        if let Some((account_row, user_row)) = to_delete {
            // Delete the account
            diesel::delete(acc::accounts.filter(acc::id.eq(account_row.id)))
                .execute(&mut conn)
                .map_err(|e| crate::error::AppError::Database(e))?;

            Ok(Some(AccountDTO { account: account_row, user: user_row }))
        } else {
            Ok(None)
        }
    }

    /// Update a session's fields and return the updated session with user
    pub fn update_session(
        &self,
        session_token_param: &str,
        updates: crate::repositories::models::SessionUpdates,
    ) -> Result<Option<SessionDTO>> {
        let mut conn = self.db.get_connection()?;
        use crate::schema::sessions::dsl as ses;
        use crate::schema::users::dsl as usr;

        let updated = diesel::update(ses::sessions.filter(ses::session_token.eq(session_token_param)))
            .set(updates)
            .get_result::<DbSession>(&mut conn)
            .optional()
            .map_err(|e| crate::error::AppError::Database(e))?;

        if let Some(session_row) = updated {
            let user_row = usr::users
                .filter(usr::id.eq(session_row.user_id))
                .first::<DbUser>(&mut conn)
                .map_err(|e| crate::error::AppError::Database(e))?;
            Ok(Some(SessionDTO { session: session_row, user: user_row }))
        } else {
            Ok(None)
        }
    }

    /// Delete a session by token and return the deleted session with user
    pub fn delete_session(&self, session_token_param: &str) -> Result<Option<SessionDTO>> {
        let mut conn = self.db.get_connection()?;
        use crate::schema::sessions::dsl as ses;
        use crate::schema::users::dsl as usr;

        let existing = ses::sessions
            .filter(ses::session_token.eq(session_token_param))
            .first::<DbSession>(&mut conn)
            .optional()
            .map_err(|e| crate::error::AppError::Database(e))?;

        if let Some(session_row) = existing {
            let user_row = usr::users
                .filter(usr::id.eq(session_row.user_id))
                .first::<DbUser>(&mut conn)
                .map_err(|e| crate::error::AppError::Database(e))?;

            diesel::delete(ses::sessions.filter(ses::id.eq(session_row.id)))
                .execute(&mut conn)
                .map_err(|e| crate::error::AppError::Database(e))?;

            Ok(Some(SessionDTO { session: session_row, user: user_row }))
        } else {
            Ok(None)
        }
    }

    /// Create a new verification token
    pub fn create_verification_token(
        &self,
        new_verification_token: NewDbVerificationToken,
    ) -> Result<DbVerificationToken> {
        let mut conn = self.db.get_connection()?;

        diesel::insert_into(crate::schema::verification_tokens::table)
            .values(&new_verification_token)
            .get_result::<DbVerificationToken>(&mut conn)
            .map_err(|e| crate::error::AppError::Database(e))
    }

    pub fn delete_verification_token(
        &self,
        identifier_param: &str,
        token_param: &str,
    ) -> Result<DbVerificationToken> {
        let mut conn = self.db.get_connection()?;
        use crate::schema::verification_tokens::dsl::*;

        diesel::delete(verification_tokens)
            .filter(identifier.eq(identifier_param))
            .filter(token.eq(token_param))
            .get_result::<DbVerificationToken>(&mut conn)
            .map_err(|e| crate::error::AppError::Database(e))
    }
}

#[derive(Debug, Clone)]
pub struct SessionDTO {
    pub session: DbSession,
    pub user: DbUser,
}

#[derive(Debug, Clone)]
pub struct AccountDTO {
    pub account: DbAccount,
    pub user: DbUser,
}
