use crate::config::Config;
use sqlx::{Pool, Postgres, migrate::Migrator, postgres::PgPoolOptions};
use std::path::PathBuf;

#[derive(Clone, Debug)]
pub struct ProgresqlDb {
    pub pool: Pool<Postgres>,
}

impl ProgresqlDb {
    pub async fn new(config: &Config) -> Self {
        let pool = PgPoolOptions::new()
            .connect(&config.database_url)
            .await
            .expect("Failed to connect to DB");

        Migrator::new(PathBuf::from(&config.database_migrations_folder_path))
            .await
            .expect("Failed to load migrations")
            .run(&pool)
            .await
            .expect("Please check your migrations, sql files and/or paths");

        tracing::info!("Database initialized");
        println!("Postgres initilized");

        Self { pool }
    }
}
