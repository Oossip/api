use std::any::Any;

use appcore::{
    common::{AppResult, error::app::AppError},
    state::AppState,
};
use chrono::Utc;
use uuid::Uuid;

use crate::{
    domain::payment_gateway::stripe_gateway::StripeGateway,
    infrastructure::{
        models::{
            payment::PaymentStatus,
            subsctiption::{Plan, Subscription, SubscriptionStatus},
            wallet::{CreditTransactionType, CreditWallet},
        },
        repositories::{
            credit_wallet_repository::CreditWalletRepostory, payment_repository::PaymentRepository,
            subscription_repository::SubscriptionRepository,
            transactional_queries_repository::TransactionQueriesRepository,
        },
    },
};

#[derive(Debug)]
pub struct SubscriptionService {
    app_state: AppState,
    stripe_gateway: StripeGateway,
}

impl SubscriptionService {
    pub fn new(app_state: &AppState) -> Self {
        Self {
            app_state: app_state.clone(),
            stripe_gateway: StripeGateway::new(&app_state.config),
        }
    }
}

impl SubscriptionService {
    pub async fn create_plan(
        &self,
        name: String,
        monthly_price_cents: i32,
        monthly_credits: i32,
    ) -> AppResult<Plan> {
        let di_container = self.app_state.clone().di.clone();

        let subscription_repository = di_container.resolve::<SubscriptionRepository>().unwrap();

        subscription_repository
            .create_plan(name, monthly_price_cents, monthly_credits)
            .await
    }

    /// Subscribe a user to an account
    /// A given account can only have on active subscription. If user
    /// has pending payment subscription we cancel all of them.
    /// If user do have an active one we reject the request
    pub async fn subscribe_user_account(
        &self,
        account_id: &Uuid,
        plan_id: &Uuid,
        is_annual: bool,
    ) -> AppResult<Subscription> {
        let di_container = self.app_state.clone().di.clone();
        let subscription_repository = di_container.resolve::<SubscriptionRepository>().unwrap();

        // We do not allow user to subscribe twice
        let account_subscriptions = subscription_repository
            .find_subscriptions_by_account(account_id)
            .await?;

        for acc_subscription in &account_subscriptions {
            if acc_subscription.status == SubscriptionStatus::Active {
                tracing::warn!("Account {} attemps to subscribe twice", account_id);
                return Err(AppError::Validation(String::from(
                    "User has already a subscription",
                )));
            }

            if acc_subscription.status == SubscriptionStatus::PendingPayment {
                subscription_repository
                    .update_subscription(
                        &acc_subscription.id,
                        Some(SubscriptionStatus::Canceled),
                        None,
                        None,
                        None,
                    )
                    .await?;
                tracing::info!(
                    "System auto Cancelling Subscription {} because of a new subscription",
                    &acc_subscription.id
                );
            }
        }
        // [END] subscription verification

        // Get the plan
        subscription_repository
            .find_plan_by_id(plan_id)
            .await?
            .ok_or_else(|| AppError::Validation("Plan does not exist".to_string()))?;

        // Create the user subscription
        let current_period_start = Utc::now();
        let current_period_end = current_period_start
            + match is_annual {
                true => chrono::Duration::days(365),
                false => chrono::Duration::days(30),
            };

        // TODO: later take into consideration "remise on prices" if annualy billed
        let subs = subscription_repository
            .create_subscription(
                account_id,
                plan_id,
                &current_period_start,
                &current_period_end,
            )
            .await?;

        // Create the wallet account for the user if not already exist
        self.init_account_wallet(account_id).await?;

        Ok(subs)
    }

    /// Initialize user account wallet
    /// If no wallet has been attached to the account we create
    /// a new one and and add trial credit to it (create the first credit transaction)
    /// But if one already exist, we just return it
    pub async fn init_account_wallet(&self, account_id: &Uuid) -> AppResult<CreditWallet> {
        let di_container = self.app_state.clone().di.clone();
        let credit_wallet_repository = di_container.resolve::<CreditWalletRepostory>().unwrap();
        let transaction_queries_repository = di_container
            .resolve::<TransactionQueriesRepository>()
            .unwrap();

        let db_credit_wallet = credit_wallet_repository
            .find_credit_wallet_by_account(account_id)
            .await?;

        let credit_wallet = match db_credit_wallet {
            None => {
                let mut trx = transaction_queries_repository.start_transaction().await?;

                // Create the wallet for user
                let wallet =
                    TransactionQueriesRepository::create_credit_wallet(&mut trx, account_id)
                        .await?;

                // Create the trial credit as transaction
                TransactionQueriesRepository::create_wallet_transaction(
                    &mut trx,
                    &wallet.id,
                    self.app_state.config.credit_trial_amount.into(), // TODO: use env
                    CreditTransactionType::Purchase,
                    None,
                    String::from("Trial Set"),
                )
                .await?;

                // Update the walet balace balance
                TransactionQueriesRepository::update_credit_wallet(
                    &mut trx,
                    &wallet.id,
                    Some(wallet.balance + i32::from(self.app_state.config.credit_trial_amount)),
                )
                .await?;

                // commit
                TransactionQueriesRepository::commit_transaction(trx).await?;

                tracing::info!(
                    "Credit Wallet Created for Account {} / Trial credit: {}",
                    account_id,
                    self.app_state.config.credit_trial_amount
                );

                // return the wallet that has been created
                wallet
            }
            Some(w) => w,
        };

        Ok(credit_wallet)
    }

    /// Cancel the current subscription
    #[tracing::instrument(skip(self))]
    pub async fn cancel_subscription(
        &self,
        subscription_id: &Uuid,
        account_id: &Uuid,
    ) -> AppResult<()> {
        // Retrive the the subscription
        let di_container = self.app_state.clone().di.clone();
        let subscription_repository = di_container.resolve::<SubscriptionRepository>().unwrap();
        let payment_repository = di_container.resolve::<PaymentRepository>().unwrap();
        let transaction_queries_repository = di_container
            .resolve::<TransactionQueriesRepository>()
            .unwrap();

        let subscription = subscription_repository
            .find_subscription_by_id_and_account(subscription_id, account_id)
            .await?
            .ok_or_else(|| {
                AppError::Validation(String::from("No subscription with the provided account"))
            })?;

        if subscription.account_id.ne(account_id) {
            tracing::warn!(
                "Account {} is trying to access not owned subscription {}",
                account_id,
                subscription_id
            );
            return Err(AppError::Unauthorized);
        }

        // Retrieve the invoice with the last accepted payment on the given subscriotion
        let last_payment =  payment_repository.find_payment_last_by_subscription(
                subscription_id
            ).await?.ok_or_else(|| {
                tracing::warn!("Account {} tried to cancen non pending/paid subscription {}", account_id, subscription_id);
                AppError::Validation(String::from("Can't cancel the subscription. Please check the subscription is paid or pending"))
            })?;

        if last_payment.status != PaymentStatus::Succeeded {
            return Err(AppError::Validation(String::from(
                "Can't cancel a non pad subcription",
            )));
        }

        let invoice = self
            .stripe_gateway
            .retrieve_invoice(&last_payment.provider_payment_id)
            .await?;

        println!("Found invoice");

        // This is the format
        // ...
        //"parent": {
        //    "quote_details": null,
        //    "subscription_details": {
        //    "metadata": {
        //        "client_reference_id": "1145385e-e08a-4501-80d1-3746327530c7"
        //    },
        //    "subscription": "sub_1SriP0R2RvGW4zflSeroLo0z"
        //    },
        //    "type": "subscription_details"
        //}
        // ...
        let remote_subscription_id = invoice
            .parent
            .ok_or_else(|| AppError::Validation("Missing Invoice Parent".into()))
            .and_then(|p| {
                p.subscription_details.ok_or_else(|| {
                    AppError::Validation("Missing Invoice subscription details".into())
                })
            })
            .and_then(|s| {
                Ok( s.subscription.id().clone())
            })?;

        // [START] Transaction for updating subscriptionstatus and cancel
        let mut trx = transaction_queries_repository.start_transaction().await?;

        TransactionQueriesRepository::update_subscription(
            &mut trx,
            &subscription.id,
            Some(SubscriptionStatus::Canceled),
            None,
            None,
            None, // This parameter will be reviewed
        )
        .await?;

        self.stripe_gateway
            .cancel_subscription(&remote_subscription_id)
            .await?;

        TransactionQueriesRepository::commit_transaction(trx).await?;
        // [END]

        tracing::info!("Subscription {} cancelled success", subscription_id);

        Ok(())
    }

    /// Get account subscription
    /// Since only one active subscription is allowed
    /// We retuned only the active
    pub async fn get_account_active_subscription(
        &self,
        account_id: &Uuid,
    ) -> AppResult<Option<Subscription>> {
        let di_container = self.app_state.clone().di.clone();
        let subscription_repository = di_container.resolve::<SubscriptionRepository>().unwrap();

        // We do not allow user to subscribe twice
        subscription_repository
            .find_active_subscription_by_account(account_id)
            .await
    }
}
