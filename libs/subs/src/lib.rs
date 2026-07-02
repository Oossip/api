use appcore::state::AppState;

use crate::{
    domain::{
        operation::OperationService, payment::PaymentService, subscription::SubscriptionService,
    },
    infrastructure::{
        repositories::{
            credit_wallet_repository::CreditWalletRepostory,
            operation_repository::OperationRepository, payment_repository::PaymentRepository,
            subscription_repository::SubscriptionRepository,
            transactional_queries_repository::TransactionQueriesRepository,
        },
        services::cached_repository::SubsCachedRepositoryService,
    },
};

pub mod domain;
pub mod helpers;
pub mod infrastructure;

pub async fn init(app_state: &AppState) {
    app_state
        .di
        .register::<SubscriptionRepository>(SubscriptionRepository::new(&app_state.db.pool));
    app_state
        .di
        .register::<CreditWalletRepostory>(CreditWalletRepostory::new(&app_state.db.pool));
    app_state
        .di
        .register::<PaymentRepository>(PaymentRepository::new(&app_state.db.pool));

    app_state
        .di
        .register::<TransactionQueriesRepository>(TransactionQueriesRepository::new(
            &app_state.db.pool,
        ));

    app_state
        .di
        .register::<OperationRepository>(OperationRepository::new(&app_state.db.pool));

    app_state
        .di
        .register::<SubsCachedRepositoryService>(SubsCachedRepositoryService::new(&app_state).await);

    app_state
        .di
        .register::<SubscriptionService>(SubscriptionService::new(app_state));

    app_state
        .di
        .register::<PaymentService>(PaymentService::new(app_state));
    app_state
        .di
        .register::<OperationService>(OperationService::new(app_state));
}
