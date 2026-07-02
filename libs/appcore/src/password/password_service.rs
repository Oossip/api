// src/auth/password.rs
// Secure password hashing with Argon2

use argon2::{
    Argon2,
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString, rand_core::OsRng},
};

use crate::{common::AppResult, password::error::PasswordError};


/// Password Service
/// Provides utilities for handling password hashing and verification
#[derive(Debug, Clone)]
pub struct PasswordService {}

impl PasswordService {
    pub fn new() -> Self {
        Self {}    
    }
}


impl PasswordService {
    /// Hash a password using Argon2id
    pub fn hash_password(&self, password: &str) -> AppResult<String> {
        let salt = SaltString::generate(&mut OsRng);

        // Argon2id with default parameters (recommended for most use cases)
        let argon2 = Argon2::default();

        argon2
            .hash_password(password.as_bytes(), &salt)
            .map(|hash| hash.to_string())
            .map_err(|_| PasswordError::HashingFailed.into()) // TODO: test the presence of ? at the end
    }

    /// Verify a password against a stored hash
    pub fn verify_password(&self, password: &str, hash: &str) -> AppResult<bool> {
        let parsed_hash = PasswordHash::new(hash).map_err(|_| PasswordError::InvalidHash)?;

        Ok(Argon2::default()
            .verify_password(password.as_bytes(), &parsed_hash)
            .is_ok())
    }
}

#[cfg(test)]
mod tests {
    // use super::*;

    #[test]
    fn test_hash_and_verify() {
        //let password = "secure_password_123";
        //let hash = hash_password(password).unwrap();

        //assert!(verify_password(password, &hash).unwrap());
        //assert!(!verify_password("wrong_password", &hash).unwrap());
    }
}
