use std::collections::HashMap;

use appcore::{
    common::{AppResult, error::app::AppError},
    state::AppState,
};
use stripe_core::{PaymentIntent, PaymentIntentStatus};
use stripe_shared::{Invoice, InvoiceBillingReason, InvoiceStatus};
use stripe_webhook::EventObject;
use uuid::Uuid;

use crate::{
    domain::{payment_gateway::stripe_gateway::StripeGateway, subscription::SubscriptionService},
    infrastructure::{
        models::{
            payment::PaymentStatus, subsctiption::SubscriptionStatus, wallet::CreditTransactionType,
        },
        repositories::{
            payment_repository::PaymentRepository, subscription_repository::SubscriptionRepository,
            transactional_queries_repository::TransactionQueriesRepository,
        },
    },
};

/// It a composition of the subscription and the initial payment
/// that make the user subscribe
pub const METADATA_SUBSCRIPTION_REFERENCE_ID_KEY: &str = "client_reference_id";
pub const METADATA_PAYMENT_REFERENCE_ID_KEY: &str = "client_reference_id";

pub const METADATA_PAYMENT_TYPE_KEY: &str = "client_payment_type";
pub const METADATA_PAYMENT_TYPE_VALUE_PAYMENT: &str = "payment";
pub const METADATA_PAYMENT_TYPE_VALUE_SUBSCRIPTION: &str = "subscription";

pub struct PaymentService {
    app_state: AppState,
    stripe_gateway: StripeGateway,
}

impl PaymentService {
    pub fn new(app_state: &AppState) -> Self {
        Self {
            app_state: app_state.clone(),
            stripe_gateway: StripeGateway::new(&app_state.config),
        }
    }
}

impl PaymentService {
    /// Initialise a payment for a subscription
    /// It takes a pending payment subscription that do not have payment
    /// and initialize a payment
    /// Todo: While init payment we have monthly subscription, one month subscription or anuual
    /// (With stripe we can create automatic price for non existing price or something like that)
    pub async fn init_subscription_payment(
        &self,
        subscription_id: &Uuid,
        user_email: &str,
        account_id: &Uuid,
    ) -> AppResult<String> {
        let di_container = self.app_state.clone().di.clone();
        let subscription_repository = di_container.resolve::<SubscriptionRepository>().unwrap();
        let payment_repository = di_container.resolve::<PaymentRepository>().unwrap();

        let subscription = subscription_repository
            .find_subscription_by_id(subscription_id)
            .await?
            .ok_or_else(|| AppError::Validation(String::from("Subscription does not exists")))
            .unwrap();

        if subscription.account_id != account_id.clone() {
            tracing::warn!(
                "Account {} was trying to pay unowned subscription {}",
                account_id,
                subscription.id
            );
            return Err(AppError::Unauthorized);
        }

        if subscription.status != SubscriptionStatus::PendingPayment {
            return Err(AppError::Validation(String::from(
                "Non payment pending Subscription",
            )));
        }

        let plan = subscription_repository
            .find_plan_by_id(&subscription.plan_id)
            .await?
            .ok_or_else(|| AppError::Validation(String::from("Subscription is invalid")))
            .unwrap();

        println!("Before existing payment");

        // [START] Handling existing payments
        let existing_payments = payment_repository
            .find_payment_by_subscription_and_status(&subscription.id, PaymentStatus::Pending)
            .await?;

        // We do not allow new payment while a payment is
        // in processing/pending state
        if existing_payments.len() != 0 {
            return Err(AppError::Validation(String::from(
                "A payment is already waiting. You can cancel it and retry if necessary",
            )));
        }

        // Create a pending payment
        let payment = payment_repository
            .create_payment(
                &account_id,
                Some(subscription_id),
                plan.monthly_price_cents,
                String::from("USD"),
                plan.monthly_credits,
                String::from("STRIPE"),
                format!("#waiting_subscribing_{}", Uuid::new_v4().to_string()), // Will be updated after
                PaymentStatus::Pending,
            )
            .await?;

        // Create the checkout session for the payment (A SUBSCRIPTION)
        let checkout_session = self
            .stripe_gateway
            .create_subscription(
                user_email,
                &payment.id.to_string(),
                HashMap::from([
                    (
                        String::from(METADATA_SUBSCRIPTION_REFERENCE_ID_KEY),
                        payment.id.to_string(),
                    ),
                    (
                        String::from(METADATA_PAYMENT_TYPE_KEY),
                        String::from(METADATA_PAYMENT_TYPE_VALUE_SUBSCRIPTION),
                    ),
                ]),
                &plan.lookup_key,
            )
            .await?;
        println!("After init checkout session");

        // TODO: [THINK] Will we have to think about reuse session
        // since Stripe can maintain a session by default for 24h

        // TODO: think if we can optimize this move/borrow
        checkout_session.url.clone().ok_or_else(|| {
            tracing::error!(
                "No checkout url has been provided: Checkout session id {}",
                checkout_session.id,
            );
            AppError::Unknow
        })
    }

    /// If user subscription montly ends and want to add some credit
    /// he can pay a given quantity of credit.
    /// The user dos not need to have an active subcription before paying
    /// for credit
    pub async fn init_onetime_payment(
        &self,
        user_email: &str,
        account_id: &Uuid,
        quantity: u32,
    ) -> AppResult<String> {
        let di_container = self.app_state.clone().di.clone();
        let payment_repository = di_container.resolve::<PaymentRepository>().unwrap();

        // Validate the maximum quantity
        if quantity > self.app_state.config.credit_unit_qte_max {
            return Err(AppError::Validation(String::from(
                "Credits quantity can not be greater than the maximum",
            )));
        }

        if quantity < self.app_state.config.credit_unit_qte_min {
            return Err(AppError::Validation(String::from(
                "Credits quantity can not be lower than the minimum",
            )));
        }
        // [END] quantity range validation

        //[START] Avoid having multiple payment non completed
        let existing_payments = payment_repository
            .find_payments_account_id_and_by_status(account_id, PaymentStatus::Pending)
            .await?;

        for pyt in &existing_payments {
            payment_repository
                .update_payment(
                    pyt.id,
                    None,
                    None,
                    None,
                    None,
                    None,
                    Some(PaymentStatus::Canceled),
                )
                .await?;
        }
        // [END]

        let total_amount_cents = self.app_state.config.credit_unit_price_cents * quantity;

        // Create a pending payment
        let payment = payment_repository
            .create_payment(
                &account_id,
                None,
                total_amount_cents as i32,
                String::from("USD"),
                quantity as i32,
                String::from("STRIPE"),
                format!("#waiting_one_time_{}", Uuid::new_v4().to_string()), // Will be updated after
                PaymentStatus::Pending,
            )
            .await?;

        // Create the checkout session for one time payment
        let checkout_session = self
            .stripe_gateway
            .create_one_time_payment(
                user_email,
                &payment.id.to_string(),
                HashMap::from([
                    (
                        String::from(METADATA_PAYMENT_REFERENCE_ID_KEY),
                        payment.id.to_string(),
                    ),
                    (
                        String::from(METADATA_PAYMENT_TYPE_KEY),
                        String::from(METADATA_PAYMENT_TYPE_VALUE_PAYMENT),
                    ),
                ]),
                &self.app_state.config.credit_unit_stripe_price_lookup_key,
                quantity,
            )
            .await?;
        println!("After init checkout session");

        // TODO: [THINK] Will we have to think about reuse session
        // since Stripe can maintain a session by default for 24h

        // TODO: think if we can optimize this move/borrow
        checkout_session.url.clone().ok_or_else(|| {
            tracing::error!(
                "No checkout url has been provided: Checkout session id {}",
                checkout_session.id,
            );
            AppError::Unknow
        })
    }

    /// Cancel all pending/processing payment
    /// on a subscription
    pub async fn cancel_payment(&self, subscription_id: &Uuid, account_id: &Uuid) -> AppResult<()> {
        let di_container = self.app_state.clone().di.clone();
        let subscription_repository = di_container.resolve::<SubscriptionRepository>().unwrap();
        let payment_repository = di_container.resolve::<PaymentRepository>().unwrap();

        let subscription = subscription_repository
            .find_subscription_by_id(subscription_id)
            .await?
            .ok_or_else(|| AppError::Validation(String::from("Subscription does not exists")))
            .unwrap();

        if subscription.account_id != account_id.clone() {
            tracing::warn!(
                "Account {} was trying to pay unowned subscription {}",
                account_id,
                subscription.id
            );
            return Err(AppError::Unauthorized);
        }

        let pending_payments = payment_repository
            .find_payment_by_subscription_and_status(&subscription.id, PaymentStatus::Pending)
            .await?;

        for pmt in &pending_payments {
            payment_repository
                .update_payment(
                    pmt.id,
                    None,
                    None,
                    None,
                    None,
                    None,
                    Some(PaymentStatus::Canceled),
                )
                .await?;
        }

        tracing::info!(
            "Account {} has cancel pending payment on subscription {}",
            account_id,
            subscription_id
        );

        Ok(())
    }

    pub async fn handle_stripe_webhook(&self, event: stripe_webhook::Event) -> AppResult<()> {
        match event.data.object {
            EventObject::CheckoutSessionCompleted(session) => {
                tracing::info!(
                    "Received checkout session completed webhook with id: {:?}",
                    session.id
                );
            }
            EventObject::InvoicePaid(invoice) => {
                tracing::info!("Receive Invoice Paid From Stripe");
                // [NOTE] No need for checking here

                self.handle_stripe_subscribcription_invoice_payment_paid(*invoice)
                    .await?;
            }
            EventObject::PaymentIntentSucceeded(intent) => {
                tracing::info!("Receive Invoice Paid From Stripe");

                let payment_type_wrp = intent.metadata.get(METADATA_PAYMENT_TYPE_KEY);
                if let Some(t) = payment_type_wrp {
                    if t == METADATA_PAYMENT_TYPE_VALUE_PAYMENT {
                        self.handle_stripe_one_time_intent_payment_paid(*intent)
                            .await?;
                    }
                }
            }
            _ => println!("Unknown event encountered in webhook: {:?}", event.type_),
        }

        Ok(())
    }

    /// Handle the first completed subscription of the user
    pub async fn handle_stripe_checkout_session_successful(&self) {}

    /// Handle each time we do have a payment from client
    /// Subscription creation and recurring payment
    #[tracing::instrument(skip(self, invoice))]
    pub async fn handle_stripe_subscribcription_invoice_payment_paid(
        &self,
        invoice: Invoice,
    ) -> AppResult<()> {
        let di_container = self.app_state.clone().di.clone();
        let subscription_repository = di_container.resolve::<SubscriptionRepository>().unwrap();
        let payment_repository = di_container.resolve::<PaymentRepository>().unwrap();
        let subscription_service = di_container.resolve::<SubscriptionService>().unwrap();
        let transaction_queries_repository = di_container
            .resolve::<TransactionQueriesRepository>()
            .unwrap();

        let invoice_status = invoice
            .status
            .ok_or_else(|| AppError::Validation(String::from("Missing Invoice Status")))?;

        /*let invoice_metadata = invoice
            .parent
            .ok_or_else(|| AppError::Validation(String::from("Missing Invoice Parent")))?
            .subscription_details
            .ok_or_else(|| {
                AppError::Validation(String::from("Missing Invoice subscription details"))
            })?
            .metadata
            .ok_or_else(|| {
                AppError::Validation(String::from(
                    "Missing Invoice subscription details metadata",
                ))
            })?;
        */

        let subscription_metadata_checking_result: Result<_, AppError> = invoice
            .parent
            .ok_or_else(|| AppError::Validation("Missing Invoice Parent".into()))
            .and_then(|p| {
                p.subscription_details.ok_or_else(|| {
                    AppError::Validation("Missing Invoice subscription details".into())
                })
            })
            .and_then(|s| {
                s.metadata.ok_or_else(|| {
                    AppError::Validation("Missing Invoice subscription details metadata".into())
                })
            });

        let (ok_for_subscription, invoice_metadata_wrp, _error) =
            match subscription_metadata_checking_result {
                Ok(metadata) => (true, Some(metadata), None),
                Err(e) => (false, None, Some(e)),
            };

        let invoice_metadata = invoice_metadata_wrp.unwrap();
        if ok_for_subscription {
            // The payment id that we have created before checking out on stripe
            let payment_id = invoice_metadata
                .get(METADATA_SUBSCRIPTION_REFERENCE_ID_KEY)
                .ok_or_else(|| {
                    AppError::Validation(String::from("Missing custom reference in metadata"))
                })?;

            // We get the original payment
            // the subscription creation payment
            let mut payment = payment_repository
                .find_payment_by_id(Uuid::try_parse(payment_id).map_err(|e| {
                    tracing::error!("Failed to parse uid {}", payment_id);
                    tracing::error!("Uuid Parsing error {}", e);

                    AppError::Validation(String::from("Client reference id mal formatted"))
                })?)
                .await?
                .ok_or_else(|| {
                    AppError::Validation(String::from("Payment not recognized by the system"))
                })?;

            // We won't process succeeded payment
            // For unit quantified payment
            // But for recurring payment we will process again and create
            // a new payment

            if payment.status == PaymentStatus::Succeeded {
                tracing::info!("Payment already paid");
            }

            if invoice_status == InvoiceStatus::Paid {
                // Find the account wallet
                let credit_wallet = subscription_service
                    .init_account_wallet(&payment.account_id)
                    .await?;

                // Create the wallet account for the user if not already exist
                // todo: use subscription_service init wallet here

                // TODO: After make the difference between reccuring payment and
                // one time credit payment
                // [START] Begin Transaction
                let mut trx = transaction_queries_repository.start_transaction().await?;

                // If we do have a subscription creation
                // the first subscription payment we update the payment and the subscription
                let invoice_billing_reason = invoice.billing_reason.unwrap();
                let invoice_id = invoice.id.map(|id| id.to_string()).unwrap(); // TODO: Yes we know

                if invoice_billing_reason == InvoiceBillingReason::SubscriptionCreate {
                    // Avoid replay on payment status
                    if payment.status != PaymentStatus::Succeeded {
                        // update payment
                        TransactionQueriesRepository::update_payment(
                            &mut trx,
                            &payment_id.parse::<Uuid>().map_err(|e| {
                                tracing::error!("{}", e);

                                AppError::Internal(anyhow::anyhow!("Bad payment id"))
                            })?,
                            None,
                            None,
                            None,
                            None,
                            Some(invoice_id.clone()),
                            Some(PaymentStatus::Succeeded),
                        )
                        .await?;

                        // update subscription
                        TransactionQueriesRepository::update_subscription(
                            &mut trx,
                            &(payment.subscription_id.unwrap()),
                            Some(SubscriptionStatus::Active),
                            None,
                            None,
                            None,
                        )
                        .await?
                        .ok_or_else(|| {
                            tracing::error!("Missing subscription from payment");

                            AppError::Validation(String::from(
                                "App payment is invalid on subscription",
                            ))
                        })?;
                    }
                }

                // Get the subscription to find the associated plan
                let subs = subscription_repository
                    .find_subscription_by_id(&payment.subscription_id.unwrap())
                    .await?
                    .ok_or_else(|| {
                        tracing::error!(
                            "Missing  Subscription {}",
                            payment.subscription_id.unwrap()
                        );

                        AppError::Validation(String::from("App payment is invalid on subscription"))
                    })?;

                let plan = subscription_repository
                    .find_plan_by_id(&subs.plan_id)
                    .await?
                    .ok_or_else(|| {
                        tracing::error!("Missing Plan from subscription {}", subs.plan_id);

                        AppError::Validation(String::from("App payment is invalid on subscription"))
                    })?;

                // We create a payment to maintainuser history
                // In case we are in a cyclic payment,
                // The user has paid another month
                if invoice_billing_reason == InvoiceBillingReason::SubscriptionCycle {
                    // NOTE: We use a mut payment because we want to regroup
                    // the transaction and credit action in same block a few line lower down
                    payment = TransactionQueriesRepository::create_payment(
                        &mut trx,
                        &payment.account_id,
                        Some(&payment.subscription_id.unwrap()),
                        invoice.amount_paid.clamp(i32::MIN as i64, i32::MAX as i64) as i32,
                        String::from("USD"),
                        plan.monthly_credits,
                        String::from("STRIPE"),
                        invoice_id.clone(),
                        PaymentStatus::Succeeded,
                    )
                    .await?;
                } // [END] Handled cycle payment for a subcription

                // Create wallet transaction and avoid payment status replay
                if payment.status != PaymentStatus::Succeeded {
                    // create wallet transaction
                    TransactionQueriesRepository::create_wallet_transaction(
                        &mut trx,
                        &credit_wallet.id,
                        plan.monthly_credits, // TODO: use env
                        CreditTransactionType::Purchase,
                        Some(payment.id),
                        String::from("Payment from stripe"),
                    )
                    .await?;

                    // Update the walet balace balance
                    TransactionQueriesRepository::update_credit_wallet(
                        &mut trx,
                        &credit_wallet.id,
                        Some(credit_wallet.balance + plan.monthly_credits),
                    )
                    .await?;
                }

                // commit
                TransactionQueriesRepository::commit_transaction(trx).await?;

                tracing::info!("Paid payment successfully processed");
            } // END invoice PAID
        } else {
            println!("Non subscription");
        }

        Ok(())
    }

    #[tracing::instrument(skip(self, intent))]
    pub async fn handle_stripe_one_time_intent_payment_paid(
        &self,
        intent: PaymentIntent,
    ) -> AppResult<()> {
        let di_container = self.app_state.clone().di.clone();
        let payment_repository = di_container.resolve::<PaymentRepository>().unwrap();
        let subscription_service = di_container.resolve::<SubscriptionService>().unwrap();
        let transaction_queries_repository = di_container
            .resolve::<TransactionQueriesRepository>()
            .unwrap();

        // The payment id that we have created before checking out on stripe
        let payment_id = intent
            .metadata
            .get(METADATA_SUBSCRIPTION_REFERENCE_ID_KEY)
            .ok_or_else(|| {
                AppError::Validation(String::from("Missing clent reference in metadata"))
            })?;

        let payment = payment_repository
            .find_payment_by_id(Uuid::try_parse(payment_id).map_err(|e| {
                tracing::error!("Uuid Parsing on payment Id error {}", e);
                AppError::Validation(String::from("Client reference id mal formatted"))
            })?)
            .await?
            .ok_or_else(|| {
                AppError::Validation(String::from("Payment not recognized by the system"))
            })?;

        // We won't process succeeded payment
        // For unit quantified payment
        // But for recurring payment we will process again and create
        // a new payment

        if payment.status == PaymentStatus::Succeeded {
            tracing::info!("Payment already paid");

            // Return and quit the function
            return Ok(());
        }

        if intent.status == PaymentIntentStatus::Succeeded {
            // Find the account wallet
            let credit_wallet = subscription_service
                .init_account_wallet(&payment.account_id)
                .await?;

            // Create the wallet account for the user if not already exist
            // todo: use subscription_service init wallet here

            // TODO: After make the difference between reccuring payment and
            // one time credit payment
            // [START] Begin Transaction
            let mut trx = transaction_queries_repository.start_transaction().await?;

            let intent_id = intent.id.to_string();

            // update payment
            TransactionQueriesRepository::update_payment(
                &mut trx,
                &payment_id.parse::<Uuid>().map_err(|e| {
                    tracing::error!("{}", e);

                    AppError::Internal(anyhow::anyhow!("Bad payment id"))
                })?,
                None,
                None,
                None,
                None,
                Some(intent_id.clone()),
                Some(PaymentStatus::Succeeded),
            )
            .await?;

            // create wallet transaction
            TransactionQueriesRepository::create_wallet_transaction(
                &mut trx,
                &credit_wallet.id,
                payment.credits_granted,
                CreditTransactionType::Purchase,
                Some(payment.id),
                String::from("Payment from stripe, One Time purchase"),
            )
            .await?;

            // Update the walet balace balance
            TransactionQueriesRepository::update_credit_wallet(
                &mut trx,
                &credit_wallet.id,
                Some(credit_wallet.balance + payment.credits_granted),
            )
            .await?;

            // commit
            TransactionQueriesRepository::commit_transaction(trx).await?;

            tracing::info!("Paid payment successfully processed");
        } // END payment intent PAID

        Ok(())
    }
}
