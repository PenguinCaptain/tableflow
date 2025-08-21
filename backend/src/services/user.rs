use std::sync::{Arc, Mutex};

use crate::{
    error::Result,
    repositories::{models::*, user::UserRepository},
    services::models::*,
};
use base64::Engine;
use pbkdf2::pbkdf2_hmac_array;
use rand::{rngs::StdRng, RngCore, SeedableRng};
use sha2::Sha256;
use tracing::{warn, instrument};
use subtle::ConstantTimeEq;
use uuid::Uuid;

/// User service for managing user data and operations
pub struct UserService {
    repository: Arc<UserRepository>,
    rng: Arc<Mutex<StdRng>>,
}

impl UserService {
    #[instrument(level = "info", skip(repository))]
    pub fn new(repository: Arc<UserRepository>) -> Self {
        let rng = StdRng::from_os_rng();
        Self {
            repository,
            rng: Arc::new(Mutex::new(rng)),
        }
    }

    /// Get a user by ID
    #[instrument(skip(self))]
    pub fn get_user(&self, id: Uuid) -> Result<Option<User>> {
        self.repository.find_by_id(id).map(|user| user.map(|u| u.into()))
    }

    /// Get a user as GraphQL type
    pub fn get_user_graphql(&self, id: Uuid) -> Result<Option<User>> {
        self.get_user(id)
            .map(|user_opt| user_opt.map(|user| user.into()))
    }

    /// Get a user by email
    #[instrument(skip(self))]
    pub fn get_user_by_email(&self, email: &str) -> Result<Option<User>> {
        self.repository.find_by_email(email).map(|u| u.map(|u| u.into()))
    }

    /// Verify a user by id and plaintext password (PBKDF2 in the backend)
    #[instrument(skip_all, fields(user_id = %id))]
    pub fn verify_user_password(&self, id: Uuid, password: &str) -> Result<Option<User>> {
        let user_opt = self.repository.get_user_with_password(id)?;
        if let Some(user_row) = user_opt {
            if let Some(ph) = user_row.password_hash.clone() {
                let parts: Vec<&str> = ph.split('$').collect();
                if parts.len() == 5 && parts[0] == "pbkdf2" && parts[1] == "sha256" {
                    let iterations: u32 = parts[2].parse().unwrap_or(150_000);
                    let salt = match base64::engine::general_purpose::STANDARD.decode(parts[3]) {
                        Ok(s) => s,
                        Err(_) => {
                            warn!("Invalid salt encoding for user {id}");
                            return Ok(None);
                        }
                    };
                    let expected = match base64::engine::general_purpose::STANDARD.decode(parts[4]) {
                        Ok(h) => h,
                        Err(_) => {
                            warn!("Invalid hash encoding for user {id}");
                            return Ok(None);
                        }
                    };
                    let dk = pbkdf2_hmac_array::<Sha256, 32>(password.as_bytes(), &salt, iterations);
                    if dk.as_slice().ct_eq(&expected).into() {
                        return Ok(Some(user_row.into()));
                    }
                }
            }
            return Ok(None);
        }
        Ok(None)
    }

    /// Set/update password for a user
    #[instrument(skip(self, password), fields(user_id = %user_id))]
    pub fn set_user_password(&self, user_id: Uuid, password: &str) -> Result<()> {
        let mut salt = [0u8; 16];
        let mut rng = self
            .rng
            .lock()
            .map_err(|_| crate::error::AppError::Internal("RNG lock poisoned".into()))?;
        rng.fill_bytes(&mut salt);
        let iterations: u32 = 150_000;
        let dk = pbkdf2_hmac_array::<Sha256, 32>(password.as_bytes(), &salt, iterations);
        let salt_b64 = base64::engine::general_purpose::STANDARD.encode(salt);
        let dk_b64 = base64::engine::general_purpose::STANDARD.encode(dk);
        let stored = format!("pbkdf2$sha256${}${}${}", iterations, salt_b64, dk_b64);
        self.repository.update_password_hash(user_id, &stored)
    }

    /// Create a new user
    #[instrument(skip(self))]
    pub fn create_user(&self, input: CreateUserInput) -> Result<User> {
        let new_user = NewDbUser {
            name: input.name.unwrap_or_else(|| "TableFlow User".to_string()),
            email: input.email,
            email_verified: input.email_verified.map(|dt| dt.into()),
            image: input.image,
        };
        self.repository.create(new_user).map(|user| user.into())
    }

    /// Update a user
    #[instrument(skip(self))]
    pub fn update_user(&self, id: Uuid, input: UpdateUserInput) -> Result<User> {
        let updates = UserUpdates {
            name: input.name,
            email: input.email,
            password_hash: None,
            image: input.image,
            email_verified: input.email_verified.map(|dt| dt.into()),
        };
        self.repository.update(id, updates).map(|user| user.into())
    }

    /// Delete a user
    #[instrument(skip(self))]
    pub fn delete_user(&self, id: Uuid) -> Result<Option<User>> {
        self.repository
            .delete(id)
            .map(|user| user.map(|user| user.into()))
    }

}
