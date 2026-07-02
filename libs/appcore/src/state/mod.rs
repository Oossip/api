pub mod di;

use std::sync::Arc;

use axum::extract::FromRef;

use crate::{
    cache::memcached::CacheWithMemcache, config::Config, database::postgresql::ProgresqlDb, jwt::token_service::JwtTokenService, mailer::default::Mailer, password::password_service::PasswordService, state::di::DiContainer
};

#[derive(Clone, Debug, FromRef)]
pub struct AppState {
    pub config: Arc<Config>,
    pub db: Arc<ProgresqlDb>,
    pub cache: Arc<CacheWithMemcache>,
    pub mailer: Arc<Mailer>,

    // core services
    pub password_service: Arc<PasswordService>,
    pub jwt_service: Arc<JwtTokenService>,
    
    // TODO: database, redis, ...
    // all application lifetime services instances

    // Dynamic services
    pub di: Arc<DiContainer>
}

impl AppState {
    pub async fn new(config: &Config) -> Self {
        // Initialize components heres
        let db = ProgresqlDb::new(config).await;
        // TODO: add error map to handle the database error if needed

        Self {
            config: Arc::new(config.clone()),
            db: Arc::new(db),
            // TODO: After think if the container will be suitable
            cache: Arc::new(CacheWithMemcache::new(&config).await),
            mailer: Arc::new(Mailer::new(&config).await),
            
            password_service: Arc::new(PasswordService::new()),
            jwt_service: Arc::new(JwtTokenService::new(config)),

            di: Arc::new(DiContainer::new())
        }
    }
}
