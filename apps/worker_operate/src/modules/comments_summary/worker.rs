use std::sync::Arc;

use appbrowser::BrowserCluster;
use appcore::{common::AppResult, state::AppState};
use tokio::sync::{mpsc, watch};

use crate::modules::comments_summary::{
    config::Config, tunnel_ai::TunnelAi, tunnel_browser::TunnelBrowser,
};

pub struct CommentSummaryWorker {
    app_state: Arc<AppState>,
    config: Arc<Config>,
    shutdown_rx: watch::Receiver<bool>,
}

impl CommentSummaryWorker {
    pub fn new(
        app_state: Arc<AppState>,
        config: Arc<Config>,
        shutdown_rx: watch::Receiver<bool>,
    ) -> Self {
        Self {
            // TODO: use arc + clone to increase only the counter ref
            app_state,
            config,
            shutdown_rx,
        }
    }
}

impl CommentSummaryWorker {
    pub async fn run(&self) -> AppResult<()> {
        let (browser_callback_tx, browser_callback_rx) = mpsc::channel(100);
        let browser_cluster_config = Arc::new(appbrowser::config::Config::from_env());

        let browser_cluster = BrowserCluster::new(
            self.config.browsers.clone(),
            browser_cluster_config,
            browser_callback_tx,
        );

        let browser_app_state = self.app_state.clone();
        let ai_app_state = self.app_state.clone();
        let browser_config = self.config.clone();
        let ai_config = self.config.clone();
        let shutdown_rx_browser = self.shutdown_rx.clone();
        let shutdown_rx_ai = self.shutdown_rx.clone();

        let mut handlers = Vec::<tokio::task::JoinHandle<()>>::with_capacity(2);

        // Span the tunel browser
        handlers.push(tokio::spawn(async move {
            if let Err(e) = TunnelBrowser::new(
                browser_app_state,
                browser_config,
                browser_cluster,
                shutdown_rx_browser,
            )
            .run()
            .await
            {
                eprintln!("Error Browser Tunnel {} |", e);
            }
        }));

        // Span the ai tunnel
        handlers.push(tokio::spawn(async move {
            if let Err(e) =
                TunnelAi::new(ai_app_state, ai_config, browser_callback_rx, shutdown_rx_ai)
                    .run()
                    .await
            {
                eprintln!("Error AI Tunnel {} |", e);
            }
        }));

        let results = futures::future::join_all(handlers).await;

        for result in results {
            if let Err(e) = result {
                tracing::error!("Worker panicked: {:?}", e);
            }
        }

        println!("[CommentSummaryWorker] Waiting finished");

        Ok(())
    }
}
