use appsubs::infrastructure::models::subsctiption::Subscription;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Deserialize, Validate)]
pub struct CreateSubscriptionRequest {
    // todo add an uuid validator
    pub plan_id: Uuid,
    pub account_id: Uuid
}

#[derive(Debug, Serialize, Validate)]
pub struct CreateSubscriptionResponse {
    pub id: String,
}

#[derive(Debug, Deserialize, Validate)]
pub struct GetSubscriptionRequest {
    pub account_id: Uuid
}

#[derive(Debug, Serialize, Validate)]
pub struct GetSubscriptionResponse {
    pub data: Vec<Subscription>,
}
#[derive(Debug, Deserialize, Validate)]
pub struct CancelSubscriptionRequest {
    // todo add an uuid validator
    pub subscription_id: Uuid,
    pub account_id: Uuid
}