use appcore::{
    common::{AppResult, error::app::AppError},
    jwt::token::TokenPair,
    state::AppState,
};
use rand::{Rng, distributions::Alphanumeric};

use crate::{
    domain::constants::{RECOVER_PASSWORD_VALIDATION_KEY_PREFIX, REGISTER_VALIDATION_KEY_PREFIX},
    infrastructure::{
        models::{Account, User},
        repositories::{
            account_repository::{self, AccountRepository},
            user_repository::UserRepository,
        },
    },
};

pub struct AuthenticationService {
    app_state: AppState,
}

impl AuthenticationService {
    pub fn new(app_state: &AppState) -> Self {
        Self {
            app_state: app_state.clone(),
        }
    }
}

impl AuthenticationService {
    pub async fn create_user(&self, email: &str, password: &str) -> AppResult<User> {
        let di_container = self.app_state.clone().di.clone();

        let user_repository = di_container.resolve::<UserRepository>().unwrap();

        // Check if user exists and as not been activated
        if user_repository.user_exists(email).await? {
            return Err(AppError::Conflict("Email already registered".to_string()));
        }

        // Hash password (CPU-intensive, use spawn_blocking)
        let password_service = self.app_state.password_service.clone();
        let password = password.to_owned();

        let password_hash =
            tokio::task::spawn_blocking(move || password_service.hash_password(&password))
                .await
                .map_err(|_| AppError::Internal(anyhow::anyhow!("Password hashing failed")))??;

        // [START]
        // We won't generate token here, the token will be generated after user confrmed
        // the email used to create the account
        // Generate a random string
        let token: String = rand::thread_rng()
            .sample_iter(&Alphanumeric) // Use alphanumeric characters
            .take(30) // Limit to `length` characters
            .map(char::from) // Convert u8 -> char
            .collect();

        let u = user_repository
            .create_user(email, &password_hash)
            .await
            .map(|u| {
                tracing::info!("User account registered. Email Sent");

                u
            });

        self.app_state
            .cache
            .set(
                &format!("{}{}", REGISTER_VALIDATION_KEY_PREFIX, email).to_string(),
                token.to_string(),
                86400, // 24h (in secondes), TODO: use constant
            )
            .await?;

        self.app_state
            .mailer
            .send_register_verification(
                email,
                &format!(
                    "{}{}",
                    self.app_state.config.auth_register_validate_url, token
                ),
            )
            .await?;
        u
    }

    /// Validate the account creation for a user
    pub async fn create_user_validate(
        &self,
        email: &str,
        token: &str,
    ) -> AppResult<(User, Account)> {
        // Get the token from cache
        // if missed returned expired
        // else compared and if ok create an account for the user

        let di_container = self.app_state.clone().di.clone();
        let user_repository = di_container.resolve::<UserRepository>().unwrap();
        let acount_repository = di_container.resolve::<AccountRepository>().unwrap();

        let stored_token = self
            .app_state
            .cache
            .get::<String>(&format!("{}{}", REGISTER_VALIDATION_KEY_PREFIX, email).to_string())
            .await?;

        // TODO: improve this lines with ok_or_else
        if let Some(t) = stored_token {
            if t == token {
                let db_u = user_repository.find_user_by_email(email).await?;
                if let Some(u) = db_u {
                    let acc = acount_repository.create_account(&u.id).await?;

                    // Set the user to be active
                    user_repository.update_user(u.id, None, Some(true)).await?;

                    // Clear the account registration cache token
                    self.app_state
                        .cache
                        .delete(&format!("{}{}", REGISTER_VALIDATION_KEY_PREFIX, email).to_string())
                        .await?;

                    tracing::info!("User Account Verified");

                    return Ok((u, acc));
                } else {
                    tracing::warn!("User accessing non existed token");

                    return Err(AppError::Validation("Token is invalid".to_string()));
                }
            } else {
                return Err(AppError::Validation("Bad token".to_string()));
            }
        } else {
            tracing::warn!("Token has been missed from cache");

            return Err(AppError::Validation("Token is invalid".to_string()));
        }
    }

    // [START] Login
    pub async fn login_user(&self, email: &str, password: &str) -> AppResult<(TokenPair, User)> {
        let di_container = self.app_state.clone().di.clone();
        let user_repository = di_container.resolve::<UserRepository>().unwrap();
        let account_repository = di_container.resolve::<AccountRepository>().unwrap();

        let db_u = user_repository.find_user_by_email(email).await?;
        if let Some(u) = db_u {
            let password_service = self.app_state.password_service.clone();
            let password = password.to_owned();
            let hash = u.password_hash.clone();

            let password_valid = tokio::task::spawn_blocking(move || {
                password_service.verify_password(&password, &hash)
            })
            .await
            .map_err(|_| AppError::Internal(anyhow::anyhow!("Password hashing failed")))??;

            if !password_valid {
                tracing::warn!("Invalid password attempt");

                return Err(AppError::Unauthorized);
            } else {
                let db_roles = user_repository.find_user_roles(&u.id).await?;
                let db_accounts_ids = account_repository
                    .find_accounts_by_user(&u.id)
                    .await?
                    .iter()
                    .map(|a| a.id.to_string())
                    .collect::<Vec<String>>();

                // Generate tokens and return the tokens pair and the user
                let tokens_pair = self.app_state.jwt_service.generate_token_pair(
                    u.id.clone(),
                    u.email.clone(),
                    db_roles,
                    db_accounts_ids,
                )?;

                // Store the refresh_token familly in cache
                // TODO

                return Ok((tokens_pair, u));
            }
        } else {
            return Err(AppError::Validation("Account does not exist".to_string()));
        }
    }

    /// Validate the OTP sent to the user
    /// When user tried to login an OTP would be sent to the email
    /// and a token sent back to the front which we also store in a cache for rapid access
    ///
    pub async fn login_user_validate(_token: &str, _otp: &str) {
        // TODO: implement this one later
    }
    // [END] Login

    // [START] refresh token
    /// Refresh a token
    pub async fn refresh_token(&self, refresh_token: &str) -> AppResult<(TokenPair, User)> {
        let di_container = self.app_state.clone().di.clone();
        let user_repository = di_container.resolve::<UserRepository>().unwrap();
        let account_repository = di_container.resolve::<AccountRepository>().unwrap();

        // Validate refresh token
        let claims = self
            .app_state
            .jwt_service
            .validate_refresh_token(refresh_token)?;

        // TODO
        // Check if token is revoked (should check database/cache)
        // if is_token_revoked(&claims.family).await {
        //     return Err(AppError::Unauthorized);
        // }

        let db_u = user_repository.find_user_by_id(claims.sub).await?;
        if let Some(u) = db_u {
            let db_roles = user_repository.find_user_roles(&u.id).await?;
            let db_accounts_ids = account_repository
                .find_accounts_by_user(&u.id)
                .await?
                .iter()
                .map(|a| a.id.to_string())
                .collect::<Vec<String>>();

            let tokens = self.app_state.jwt_service.generate_token_pair(
                u.id.clone(),
                u.email.clone(),
                db_roles, // user.roles.clone(),
                db_accounts_ids,
            )?;

            // Optionally: Revoke old refresh token family (rotation)
            // revoke_token_family(&claims.family).await;

            // Store the refresh_token familly in cache
            // TODO

            tracing::info!(user.id = %claims.sub, "Tokens refreshed");

            // Generate tokens and return the tokens pair and the user
            return Ok((tokens, u));
        } else {
            return Err(AppError::Validation("Invalid token".to_string()));
        }
    }

    /// Request a password recovering
    /// After confirmed the existence of the user and it's active state
    /// we store a token with expiration a cache and send it to the user
    /// email
    pub async fn recover_password_reset(&self, email: &str) -> AppResult<()> {
        let di_container = self.app_state.clone().di.clone();
        let user_repository = di_container.resolve::<UserRepository>().unwrap();

        let db_u = user_repository.find_user_by_email_active(email).await?;
        if let Some(_u) = db_u {
            let token: String = rand::thread_rng()
                .sample_iter(&Alphanumeric) // Use alphanumeric characters
                .take(30) // Limit to `length` characters
                .map(char::from) // Convert u8 -> char
                .collect();

            self.app_state
                .cache
                .set(
                    &format!("{}{}", RECOVER_PASSWORD_VALIDATION_KEY_PREFIX, token).to_string(),
                    email.to_string(),
                    3600, // 1h (in secondes), TODO: use constant
                )
                .await?;

            self.app_state
                .mailer
                .send_recover_password_verification(
                    email,
                    &format!(
                        "{}{}",
                        self.app_state.config.auth_recover_password_validate_url, token
                    ),
                )
                .await?;

            Ok(())
        } else {
            return Err(AppError::Validation("Account does not exist".to_string()));
        }
    }

    /// Validate the token sent to the user by email
    /// We fetch the token from cache and compute another
    /// token for the client
    pub async fn recover_password_reset_validate(
        &self,
        token: &str,
        password: &str,
    ) -> AppResult<()> {
        let di_container = self.app_state.clone().di.clone();
        let user_repository = di_container.resolve::<UserRepository>().unwrap();

        let stored_email = self
            .app_state
            .cache
            .get::<String>(
                &format!("{}{}", RECOVER_PASSWORD_VALIDATION_KEY_PREFIX, token).to_string(),
            )
            .await?;

        if let Some(email) = stored_email {
            let db_u = user_repository.find_user_by_email_active(&email).await?;
            if let Some(u) = db_u {
                // Hash password (CPU-intensive, use spawn_blocking)
                let password_service = self.app_state.password_service.clone();
                let password = password.to_owned();

                let password_hash =
                    tokio::task::spawn_blocking(move || password_service.hash_password(&password))
                        .await
                        .map_err(|_| {
                            AppError::Internal(anyhow::anyhow!("Password hashing failed"))
                        })??;

                user_repository
                    .update_user_password(&u.id, &password_hash)
                    .await?;

                // Send the notification mail of password changed
                self.app_state
                    .mailer
                    .send_recover_password_done(&email)
                    .await?;

                Ok(())
            } else {
                tracing::warn!("No email account associated to the recover password token");

                return Err(AppError::Validation("Invalid token".to_string()));
            }
        } else {
            return Err(AppError::Validation(
                "Invalid token or Expired Token".to_string(),
            ));
        }
    }
    // [END] refresh token

    // [START] update password
    /// Update a user password using a given email
    /// @param old_password
    /// @param password the new password
    pub async fn update_password(
        &self,
        email: &str,
        old_password: &str,
        password: &str,
    ) -> AppResult<()> {
        if (old_password == password) {
            return Err(AppError::Validation(
                "Passwords must be different".to_string(),
            ));
        }

        let di_container = self.app_state.clone().di.clone();
        let user_repository = di_container.resolve::<UserRepository>().unwrap();

        let db_u = user_repository.find_user_by_email_active(&email).await?;
        if let Some(u) = db_u {
            // Hash password (CPU-intensive, use spawn_blocking)
            let password_service = self.app_state.password_service.clone();

            // [START] validate the old password
            let old_password = old_password.to_owned();
            let old_pw_hash = u.password_hash.clone();

            let password_valid = tokio::task::spawn_blocking(move || {
                password_service.verify_password(&old_password, &old_pw_hash)
            })
            .await
            .map_err(|_| AppError::Internal(anyhow::anyhow!("Password hashing failed")))??;

            if !password_valid {
                tracing::warn!("Invalid old password password update attempt");

                return Err(AppError::Unauthorized);
            }
            // [END]

            // [START] update password with the new password
            let password_service = self.app_state.password_service.clone();
            let password = password.to_owned();

            let password_hash =
                tokio::task::spawn_blocking(move || password_service.hash_password(&password))
                    .await
                    .map_err(|_| {
                        AppError::Internal(anyhow::anyhow!("Password hashing failed"))
                    })??;

            user_repository
                .update_user_password(&u.id, &password_hash)
                .await?;

            Ok(())
        } else {
            tracing::warn!("No email account associated to the recover password token");

            return Err(AppError::Validation(
                "Invalid information or account blocked".to_string(),
            ));
        }
    }

    // [END]
}
