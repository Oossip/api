use appcore::{common::AppResult, state::AppState};
use uuid::Uuid;

use crate::infrastructure::{models::Account, repositories::account_repository::AccountRepository};

pub struct AccountService {
    app_state: AppState,
}

impl AccountService {
    pub fn new(app_state: &AppState) -> Self {
        Self {
            app_state: app_state.clone(),
        }
    }
}

impl AccountService {

    /// Update user informations: lastname, firstname
    pub async fn update_user_info(
        &self,
        user_id: &Uuid,
        lastname: Option<String>,
        firstname: Option<String>,
    ) -> AppResult<()> {
        let di_container = self.app_state.clone().di.clone();
        let account_repository = di_container.resolve::<AccountRepository>().unwrap();

        account_repository
            .update_account(user_id.clone(), firstname, lastname, None)
            .await?;

        Ok(())
    }

    /// Update user avatar url
    pub async fn update_user_avatar(
        &self,
        user_id: &Uuid,
        avatar_url: String,
    ) -> AppResult<()> {
        let di_container = self.app_state.clone().di.clone();
        let account_repository = di_container.resolve::<AccountRepository>().unwrap();

        account_repository
            .update_account(user_id.clone(), None, None, Some(avatar_url))
            .await?;

        Ok(())
    }

    /// Get all accounts
    pub async fn get_accounts(&self, user_id: &Uuid) -> AppResult<Vec<Account>> {
        let di_container = self.app_state.clone().di.clone();
        let account_repository = di_container.resolve::<AccountRepository>().unwrap();

        account_repository
            .find_accounts_by_user(user_id)
            .await
    }
}
