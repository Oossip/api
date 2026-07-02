use std::{future::Future, pin::Pin};

use thirtyfour::WebDriver;

pub mod functions;

#[derive(Debug)]
pub struct JobBrowserCtx {
    pub id: usize,
    // Browser instance here
    pub web_driver: WebDriver
}

pub trait BrowserJob<P>: Send + 'static {
    fn run(
        self: Box<Self>,
        payload: P,
        ctx: &mut JobBrowserCtx,
    ) -> Pin<Box<dyn Future<Output = ()> + Send>>;
}

/// Helper to create job for the browser
pub fn make_browser_job<P, F, Fut>(f: F) -> Box<dyn BrowserJob<P>>
where
    P: Send + 'static,
    F: FnOnce(P, &mut JobBrowserCtx) -> Fut + Send + 'static,
    Fut: Future<Output = ()> + Send + 'static,
{
    struct Job<P, F>(Option<F>, std::marker::PhantomData<P>);

    impl<P, F, Fut> BrowserJob<P> for Job<P, F>
    where
        P: Send + 'static,
        F: FnOnce(P, &mut JobBrowserCtx) -> Fut + Send + 'static,
        Fut: Future<Output = ()> + Send + 'static,
    {
        fn run(
            mut self: Box<Self>,
            payload: P,
            ctx: &mut JobBrowserCtx,
        ) -> Pin<Box<dyn Future<Output = ()> + Send>> {
            Box::pin((self.0.take().unwrap())(payload, ctx))
        }
    }

    Box::new(Job(Some(f), std::marker::PhantomData))
}