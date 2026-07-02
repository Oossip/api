use anyhow::anyhow;
use appcore::{
    common::{AppResult, error::app::AppError},
    state::AppState,
};
use axum::{
    async_trait,
    body::Body,
    extract::{FromRequest, FromRequestParts, State},
    http::Request,
};
use chrono::Utc;

pub struct StripeEvent {
    pub event: stripe_webhook::Event,
}

#[async_trait]
impl<S> FromRequest<S> for StripeEvent
where
    String: FromRequest<S>,
    S: Send + Sync,
    AppState: axum::extract::FromRef<S>,
{
    type Rejection = AppError;

    #[tracing::instrument(skip(state, req))]
    async fn from_request(req: Request<Body>, state: &S) -> AppResult<Self> {
        let (mut parts, body) = req.into_parts();

        let signature = parts
            .headers
            .get("stripe-signature")
            .ok_or_else(|| {
                tracing::error!("Missing signature in headers [STRIPE]");
                AppError::Validation("Missing signature in header".into())
            })?
            .to_str()
            .map_err(|e| {
                tracing::error!("{}", e);
                AppError::Validation("Invalid signature header".into())
            })?
            .to_owned();

        let State(app_state) = State::<AppState>::from_request_parts(&mut parts, state)
            .await
            .map_err(|_| AppError::Internal(anyhow!("Can't retrieve the AppState from Request")))?;

        let req = Request::from_parts(parts, body);

        let payload = String::from_request(req, state).await.map_err(|_e| {
            tracing::error!("Can't extract the payload from request body");
            AppError::Validation("Can't process the payload [STRIPE]".into())
        })?;

        match &app_state.config.payment_stripe_webhook_enable_secret {
            true => Ok(Self {
                event: stripe_webhook::Webhook::construct_event(
                    &payload,
                    &signature,
                    &app_state.config.payment_stripe_webhook_secret,
                )
                .map_err(|e| {
                    tracing::error!("Bad Signature can't be verified [STRIPE WEBHOOK]: {}", e);
                    AppError::Validation(String::from("Bad signature"))
                })?,
            }),
            false => Ok(Self {
                event: stripe_webhook::Webhook::insecure(&payload).map_err(|e| {
                    tracing::error!(
                        "Could not parse the payload [INSECURE] [STRIPE WEBHOOK]: {}",
                        e
                    );
                    AppError::Validation(String::from("Bad signature"))
                })?,
            }),
        }
    }
}
