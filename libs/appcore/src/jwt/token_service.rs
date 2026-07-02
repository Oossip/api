use std::fmt;

use jsonwebtoken::{DecodingKey, EncodingKey, Header, TokenData, Validation, decode, encode};
use uuid::Uuid;

use crate::{
    common::AppResult,
    config::Config,
    jwt::{
        error::TokenError,
        token::{AccessClaims, RefreshClaims, TokenPair},
    },
};

/// Service for JWT operations
#[derive(Clone)]
pub struct JwtTokenService {
    encoding_key: EncodingKey,
    decoding_key: DecodingKey,
    access_token_ttl: chrono::Duration,
    refresh_token_ttl: chrono::Duration,
}

impl fmt::Debug for JwtTokenService {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("JwtTokenService")
            .field("encoding_key", &"<redacted>")
            .field("decoding_key", &"<redacted>")
            .field("access_token_ttl", &self.access_token_ttl)
            .field("refresh_token_ttl", &self.refresh_token_ttl)
            .finish()
    }
}

impl JwtTokenService {
    pub fn new(config: &Config) -> Self {
        Self {
            encoding_key: EncodingKey::from_secret(config.jwt_secret.as_bytes()),
            decoding_key: DecodingKey::from_secret(config.jwt_secret.as_bytes()),
            access_token_ttl: chrono::Duration::minutes(config.jwt_access_token_ttl_minutes),
            refresh_token_ttl: chrono::Duration::days(config.jwt_refresh_token_ttl_days),
        }
    }

    /// Generate access token
    pub fn generate_access_token(
        &self,
        user_id: Uuid,
        email: String,
        roles: Vec<String>,
        accounts: Vec<String>
    ) -> AppResult<String> {
        let claims = AccessClaims::new(user_id, email, roles, accounts, self.access_token_ttl);

        encode(&Header::default(), &claims, &self.encoding_key)
            .map_err(|e| TokenError::EncodingFailed(e).into())
    }

    /// Generate refresh token
    pub fn generate_refresh_token(&self, user_id: Uuid) -> AppResult<String> {
        let claims = RefreshClaims::new(user_id, self.refresh_token_ttl);

        encode(&Header::default(), &claims, &self.encoding_key)
            .map_err(|e| TokenError::EncodingFailed(e).into())
    }

    /// Generate token pair (access + refresh)
    pub fn generate_token_pair(
        &self,
        user_id: Uuid,
        email: String,
        roles: Vec<String>,
        accounts: Vec<String>
    ) -> AppResult<TokenPair> {
        Ok(TokenPair {
            access_token: self.generate_access_token(user_id, email, roles, accounts)?,
            refresh_token: self.generate_refresh_token(user_id)?,
            token_type: "Bearer".to_string(),
            expires_in: self.access_token_ttl.num_seconds() as u64,
        })
    }

    /// Validate and decode access token
    pub fn validate_access_token(&self, token: &str) -> AppResult<AccessClaims> {
        let mut validation = Validation::default();
        validation.validate_exp = true;

        let token_data: TokenData<AccessClaims> = decode(token, &self.decoding_key, &validation)
            .map_err(|_| TokenError::ValidationFailed)?;

        // Verify token type
        if token_data.claims.typ != "access" {
            return Err(TokenError::InvalidType.into());
        }

        Ok(token_data.claims)
    }

    /// Validate and decode refresh token
    pub fn validate_refresh_token(&self, token: &str) -> AppResult<RefreshClaims> {
        let mut validation = Validation::default();
        validation.validate_exp = true;

        let token_data: TokenData<RefreshClaims> = decode(token, &self.decoding_key, &validation)
            .map_err(|_| TokenError::ValidationFailed)?;

        if token_data.claims.typ != "refresh" {
            return Err(TokenError::InvalidType.into());
        }

        Ok(token_data.claims)
    }
}
