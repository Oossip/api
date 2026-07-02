use appcore::{common::AppResult, state::AppState};
use appsubs::{domain::payment::PaymentService, infrastructure::http::stripe::StripeEvent};
use axum::{Json, extract::State, http::StatusCode};

#[tracing::instrument(skip(state))]
pub async fn handler_payment_webhook(
    State(state): State<AppState>,
    StripeEvent { event }: StripeEvent,
) -> AppResult<(StatusCode, Json<()>)> {
    let di_container = state.di.clone();
    let payment_service = di_container.resolve::<PaymentService>().unwrap();

    payment_service.handle_stripe_webhook(event).await?;

    Ok((StatusCode::OK, Json({})))
}
