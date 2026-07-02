use app_auth::infrastructure::models::Account;
use serde::{Deserialize, Serialize};
use validator::Validate;

#[derive(Debug, Deserialize, Validate)]
pub struct UpdatePasswordRequest {
    #[validate(length(min = 8, message = "Password 8 minimum characters"))]
    pub old_password: String,

    #[validate(length(min = 8, message = "Password 8 minimum characters"))]
    pub password: String,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateUserInfosRequest {
    pub lastname: String,
    pub firstname: String
}


#[derive(Debug, Serialize, Validate)]
pub struct GetAccountsResponse {
    pub data: Vec<Account>,
}
