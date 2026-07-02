use dashmap::DashMap;
use std::any::{Any, TypeId};
use std::fmt;
use std::sync::Arc;

#[derive(Clone)]
pub struct DiContainer {
    services: Arc<DashMap<TypeId, Arc<dyn Any + Send + Sync>>>,
}

impl fmt::Debug for DiContainer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DiContainer")
            .field("none", &"<redacted>")
            .finish()
    }
}

impl DiContainer {
    pub fn new() -> Self {
        Self {
            services: Arc::new(DashMap::new()),
        }
    }

    // Register a service
    pub fn register<T: 'static + Send + Sync>(&self, service: T) {
        self.services.insert(TypeId::of::<T>(), Arc::new(service));
    }

    // Resolve a service by type
    /// Resolve a service type that was registered before. 
    /// It returns a clone of the service wrapped within an Arc
    pub fn resolve<T: 'static + Send + Sync>(&self) -> Option<Arc<T>> {
        self.services.get(&TypeId::of::<T>()).and_then(|arc_any| {
            // Try to downcast Arc<dyn Any + Send + Sync> -> Arc<T>
            let arc_t: Arc<T> = Arc::clone(&arc_any).downcast::<T>().ok()?;
            Some(arc_t)
        })
    }
}
