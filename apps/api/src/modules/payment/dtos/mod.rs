use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Deserialize, Validate)]
pub struct PaySubscriptionRequest {
    // todo add an uuid validator
    pub subscription_id: Uuid,
    pub account_id: Uuid
}

#[derive(Debug, Deserialize, Validate)]
pub struct PayOneTimeCreditRequest {
    pub quantity: u32,
    pub account_id: Uuid
}

#[derive(Debug, Serialize)]
pub struct PaySubscriptionResponse {
    pub url: String
}

#[derive(Debug, Serialize)]
pub struct PayOneTimeCreditResponse {
    pub url: String
}

#[derive(Debug, Deserialize, Validate)]
pub struct CancelSubscriptionPaymentsRequest {
    // todo add an uuid validator
    pub subscription_id: Uuid,
    pub account_id: Uuid
}