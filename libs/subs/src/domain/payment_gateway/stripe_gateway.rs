use std::{collections::HashMap, str::FromStr};

use anyhow::Error;
use appcore::{
    common::{AppResult, error::app::AppError},
    config::Config,
};
use stripe_billing::{
    invoice::RetrieveInvoice,
    subscription::{CancelSubscription, CancelSubscriptionCancellationDetails},
};
use stripe_checkout::checkout_session::{
    CreateCheckoutSession, CreateCheckoutSessionLineItems, CreateCheckoutSessionPaymentIntentData,
    CreateCheckoutSessionSubscriptionData, RetrieveCheckoutSession,
};
use stripe_product::price::ListPrice;
use stripe_shared::{
    CheckoutSession, CheckoutSessionBillingAddressCollection, CheckoutSessionId, Invoice,
    InvoiceId, SubscriptionId,
};
use stripe_types::Currency;

/// Stripe apis wrappers
///
/// [todo] Currently the class is duplicated on subscription service and payment
/// find a way to have only on instance
#[derive(Debug)]
pub struct StripeGateway {
    client: stripe::Client,
    success_url: String,
    cancel_url: String,
}

impl StripeGateway {
    pub fn new(config: &Config) -> Self {
        Self {
            client: stripe::Client::new(config.payment_stripe_key.clone()),
            success_url: config.payment_stripe_success_url.clone(),
            cancel_url: config.payment_stripe_cancel_url.clone(),
        }
    }
}

impl StripeGateway {
    /// Create a new user subscription
    /// It creates a new customer if not already exists
    /// And make user to subscribe to a price
    pub async fn create_subscription(
        &self,
        user_email: &str,
        client_reference_id: &str,
        subscription_metadata: HashMap<String, String>,
        lookup_key: &str,
    ) -> AppResult<CheckoutSession> {
        let prices = ListPrice::new()
            .active(true)
            .currency(Currency::USD)
            .expand(vec![String::from("data.product")])
            .limit(1)
            .lookup_keys(vec![lookup_key.to_string()])
            .send(&self.client)
            .await
            .map_err(|e| {
                tracing::error!("Price with lookup key {} has failed With error", lookup_key);
                eprintln!("[STRIPE ERROR]{}", e);

                AppError::Internal(Error::new(e))
            })?;

        if prices.data.len() == 0 {
            tracing::error!("Price with lookup key {} has 0 elements found", lookup_key);
            return Err(AppError::Unknow);
        }

        // The checkout session
        let checkout_session_req = CreateCheckoutSession::new()
            .cancel_url(self.cancel_url.clone())
            .success_url(self.success_url.clone())
            .billing_address_collection(CheckoutSessionBillingAddressCollection::Auto)
            .client_reference_id(client_reference_id)
            .currency(Currency::USD)
            .customer_email(user_email)
            .expand([
                String::from("line_items"),
                String::from("line_items.data.price.product"),
            ])
            .line_items(vec![CreateCheckoutSessionLineItems {
                quantity: Some(1),
                price: Some(prices.data.get(0).unwrap().id.to_string()),
                ..Default::default()
            }])
            .mode(stripe_shared::CheckoutSessionMode::Subscription)
            .subscription_data(CreateCheckoutSessionSubscriptionData {
                metadata: Some(subscription_metadata.clone()),
                ..Default::default()
            })
            .metadata(subscription_metadata);

        println!("Checkout constructed");

        let checkout_session = checkout_session_req.send(&self.client).await.map_err(|e| {
            tracing::error!("Price with lookup key {} has failed", lookup_key);
            eprintln!("[STRIPE ERROR]{}", e);

            AppError::Internal(Error::new(e))
        })?;

        tracing::info!(
            "Stripe session {} has been initialized",
            checkout_session.id
        );

        Ok(checkout_session)
    }

    /// Create a one time checkout session
    pub async fn create_one_time_payment(
        &self,
        user_email: &str,
        client_reference_id: &str,
        payment_metadata: HashMap<String, String>,
        lookup_key: &str,
        quantity: u32,
    ) -> AppResult<CheckoutSession> {
        let prices = ListPrice::new()
            .active(true)
            .currency(Currency::USD)
            .expand(vec![String::from("data.product")])
            .limit(1)
            .lookup_keys(vec![lookup_key.to_string()])
            .send(&self.client)
            .await
            .map_err(|e| {
                tracing::error!("Price with lookup key {} has failed With error", lookup_key);
                eprintln!("[STRIPE ERROR]{}", e);

                AppError::Internal(Error::new(e))
            })?;

        if prices.data.len() == 0 {
            tracing::error!("Price with lookup key {} has 0 elements found", lookup_key);
            return Err(AppError::Unknow);
        }

        // The checkout session
        let checkout_session_req = CreateCheckoutSession::new()
            .cancel_url(self.cancel_url.clone())
            .success_url(self.success_url.clone())
            .billing_address_collection(CheckoutSessionBillingAddressCollection::Auto)
            .client_reference_id(client_reference_id)
            .currency(Currency::USD)
            .customer_email(user_email)
            .expand([
                String::from("line_items"),
                String::from("line_items.data.price.product"),
            ])
            .line_items(vec![CreateCheckoutSessionLineItems {
                quantity: Some(quantity.into()),
                price: Some(prices.data.get(0).unwrap().id.to_string()),
                ..Default::default()
            }])
            .mode(stripe_shared::CheckoutSessionMode::Payment)
            .payment_intent_data(CreateCheckoutSessionPaymentIntentData {
                metadata: Some(payment_metadata.clone()),
                ..Default::default()
            })
            .metadata(payment_metadata);

        println!("Checkout constructed");

        let checkout_session = checkout_session_req.send(&self.client).await.map_err(|e| {
            tracing::error!("Price with lookup key {} has failed", lookup_key);
            eprintln!("[STRIPE ERROR]{}", e);

            AppError::Internal(Error::new(e))
        })?;

        tracing::info!(
            "Stripe session {} has been initialized",
            checkout_session.id
        );

        Ok(checkout_session)
    }

    pub async fn retrieve_checkout_session(&self, id: &str) -> AppResult<CheckoutSession> {
        RetrieveCheckoutSession::new(CheckoutSessionId::from_str(id).unwrap())
            .expand(vec![
                String::from("line_items"),
                String::from("line_items.data.price.product"),
            ])
            .send(&self.client)
            .await
            .map_err(|e| {
                tracing::error!("Retrieve checkout session {} has failed", id);
                eprintln!("[STRIPE ERROR]{}", e);

                AppError::Internal(Error::new(e))
            })
    }

    pub async fn retrieve_invoice(&self, id: &str) -> AppResult<Invoice> {
        RetrieveInvoice::new(InvoiceId::from_str(id).unwrap())
        .expand(vec![String::from("subscription")])
            .send(&self.client)
            .await
            .map_err(|e| {
                tracing::error!("Retrieve invoice {} has failed", id);
                eprintln!("[STRIPE ERROR]{}", e);

                AppError::Internal(Error::new(e))
            })
    }

    /// Cancel a subscription for a user
    pub async fn cancel_subscription(&self, subscription_id: &str) -> AppResult<()> {
        CancelSubscription::new(SubscriptionId::from_str(subscription_id).unwrap())
            .cancellation_details(CancelSubscriptionCancellationDetails {
                comment: Some(String::from("Cancel By System")),
                feedback: None,
            })
            .send(&self.client)
            .await
            .map_err(|e| {
                tracing::error!("Cancelling subscription {} has failed ", subscription_id);
                eprintln!("[STRIPE ERROR]{}", e);
                AppError::Internal(Error::new(e))
            })?;

        Ok(())
    }
}
