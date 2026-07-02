pub mod domain;
pub mod infrastructure;

use crate::{
    domain::{account::AccountService, authentication::AuthenticationService},
    infrastructure::repositories::{
        account_repository::AccountRepository, user_repository::UserRepository,
    },
};
use appcore::state::AppState;

pub async fn init(app_state: &AppState) {
    app_state
        .di
        .register::<UserRepository>(UserRepository::new(&app_state.db.pool));
    app_state
        .di
        .register::<AccountRepository>(AccountRepository::new(&app_state.db.pool));

    app_state
        .di
        .register::<AuthenticationService>(AuthenticationService::new(app_state));

    app_state
        .di
        .register::<AccountService>(AccountService::new(app_state));
}

