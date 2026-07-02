use std::{sync::Arc, time::Duration};

use appcore::{cache::in_memory::InMemoryCache, state::AppState};

use crate::infrastructure::{
    models::operation::Operation, repositories::operation_repository::OperationRepository,
};

pub struct SubsCachedRepositoryService {
    cache: Arc<InMemoryCache<Arc<Operation>>>,
    app_state: AppState,
}

impl SubsCachedRepositoryService {
    pub async fn new(app_state: &AppState) -> Self {
        let s = Self {
            cache: Arc::new(InMemoryCache::new(Duration::from_hours(1))),
            app_state: app_state.clone(),
        };

        s.load_operations().await;

        s
    }

    pub async fn load_operations(&self) {
        let di_container = self.app_state.di.clone();
        let operation_repository = di_container.resolve::<OperationRepository>().unwrap();

        let op_vec = operation_repository
            .find_all_operation(None)
            .await
            .expect("Cache Repository is enable to load Operations");

        // Insert all operations into cache
        for op in op_vec {
            let op_arc = Arc::new(op); // wrap in Arc once
            self.cache.insert(op_arc.id.to_string(), op_arc);
        }
    }

    pub async fn get_operation(&self, key: &str) -> Option<Arc<Operation>> {
        println!("FGetting Cache Key");
        let r = self.cache.get(key);
        println!("Form cahe read");
        r
    }
}
