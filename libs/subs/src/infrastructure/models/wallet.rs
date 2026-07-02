use sqlx::{Type, prelude::FromRow};
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, FromRow)]
pub struct CreditWallet {
    pub id: Uuid,
    pub account_id: Uuid,
    pub balance: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Type)]
#[sqlx(type_name = "credit_tx_type", rename_all = "snake_case")]
pub enum CreditTransactionType {
    Purchase,
    Consume,
    Refund,
    Adjustment,
}

#[derive(Debug, Clone, FromRow)]
pub struct CreditWalletTransaction {
    pub id: Uuid,
    pub wallet_id: Uuid,
    pub amount: i32,
    pub tx_type: CreditTransactionType,
    pub reference_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
}