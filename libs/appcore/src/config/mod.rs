#[derive(Clone, Debug)]
pub struct Config {
    pub port: u16,
    pub environment: String,
    pub database_url: String,
    pub database_migrations_folder_path: String,
    pub memcache_uri: String,
    pub jwt_secret: String,
    pub jwt_access_token_ttl_minutes: i64,
    pub jwt_refresh_token_ttl_days: i64,
    pub mailer_host: String,
    pub mailer_port: u16,
    pub mailer_username: String,
    pub mailer_password: String,
    pub mailer_default_from: String,
    pub auth_register_validate_url: String,
    pub auth_recover_password_validate_url: String,
    pub payment_stripe_key: String,
    pub payment_stripe_success_url: String,
    pub payment_stripe_cancel_url: String,
    pub payment_stripe_webhook_secret: String,
    pub payment_stripe_webhook_enable_secret: bool,
    pub credit_trial_amount: u16,
    pub credit_unit_price_cents: u32,
    pub credit_unit_qte_max: u32,
    pub credit_unit_qte_min: u32,
    pub credit_unit_stripe_price_lookup_key: String,
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            port: std::env::var("PORT")
                .ok()
                .and_then(|p| p.parse().ok())
                .unwrap_or(8000),
            environment: std::env::var("ENVIRONMENT").unwrap_or_else(|_| "development".to_string()),
            database_migrations_folder_path: std::env::var("DATABASE_MIGRATION_FOLDER_PATH")
                .expect("env `DATABASE_MIGRATION_FOLDER_PATH` needs to be set"),
            database_url: std::env::var("DATABASE_URI").unwrap(),
            jwt_secret: std::env::var("JWT_SECRET").unwrap(),
            jwt_access_token_ttl_minutes: std::env::var("JWT_ACCESS_TOKEN_TTL")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(20),
            jwt_refresh_token_ttl_days: std::env::var("JWT_REFRESH_TOKEN_TTL")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(20),
            memcache_uri: std::env::var("MEMCACHE_URI").unwrap(),
            mailer_host: std::env::var("MAILER_HOST").unwrap(),
            mailer_port: std::env::var("MAILER_PORT")
                .ok()
                .and_then(|p| p.parse().ok())
                .unwrap(),
            mailer_username: std::env::var("MAILER_USERNAME").unwrap(),
            mailer_password: std::env::var("MAILER_PASSWORD").unwrap(),
            mailer_default_from: std::env::var("MAILER_DEFAULT_FROM").unwrap(),
            auth_register_validate_url: std::env::var("AUTH_REGISTER_VALIDATE_URL").unwrap(),
            auth_recover_password_validate_url: std::env::var("AUTH_RECOVER_PASSWORD_VALIDATE_URL")
                .unwrap(),
            payment_stripe_key: std::env::var("PAYMENT_STRIPE_KEY").unwrap(),
            payment_stripe_success_url: std::env::var("PAYMENT_STRIPE_SUCCESS_URL").unwrap(),
            payment_stripe_cancel_url: std::env::var("PAYMENT_STRIPE_CANCEL_URL").unwrap(),
            payment_stripe_webhook_secret: std::env::var("PAYMENT_STRIPE_WEBHOOK_SECRET").unwrap(),
            payment_stripe_webhook_enable_secret: std::env::var(
                "PAYMENT_STRIPE_WEBHOOK_ENABLE_SECRET",
            )
            .ok()
            .and_then(|p| p.parse::<bool>().ok())
            .unwrap(),
            credit_trial_amount: std::env::var("CREDIT_TRIAL_AMOUNT")
                .ok()
                .and_then(|p| p.parse().ok())
                .unwrap(),
            credit_unit_price_cents: std::env::var("CREDIT_UNIT_PRICE_CENTS")
                .ok()
                .and_then(|p| p.parse().ok())
                .unwrap(),
            credit_unit_qte_max: std::env::var("CREDIT_UNIT_QTE_MAX")
                .ok()
                .and_then(|p| p.parse().ok())
                .unwrap(),
            credit_unit_qte_min: std::env::var("CREDIT_UNIT_QTE_MIN")
                .ok()
                .and_then(|p| p.parse().ok())
                .unwrap(),
            credit_unit_stripe_price_lookup_key: std::env::var(
                "CREDIT_UNIT_STRIPE_PRICE_LOOKUP_KEY",
            )
            .unwrap(),
        }
    }

    pub fn is_production(&self) -> bool {
        self.environment == "production"
    }
}
