use chrono::{DateTime, Utc};
use sqlx::{Type, prelude::FromRow};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Type)]
#[sqlx(type_name = "payment_status", rename_all = "snake_case")]
pub enum PaymentStatus {
    Pending,
    Succeeded,
    Failed,
    Refunded,
    Canceled,
}


#[derive(Debug, Clone, FromRow)]
pub struct Payment {
    pub id: Uuid,
    pub account_id: Uuid,
    pub subscription_id: Option<Uuid>,

    pub amount_cents: i32,
    pub currency: String,

    pub credits_granted: i32,

    pub provider: String,              // stripe, paypal
    pub provider_payment_id: String,   // external ID

    pub status: PaymentStatus,

    pub created_at: DateTime<Utc>,
}