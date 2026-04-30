use std::env;

#[derive(Debug, Clone)]
pub struct Config {
    pub port: u16,
    pub database_url: String,
    pub environment: String,
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            port: env::var("PORT")
                .unwrap_or_else(|_| "8085".to_string())
                .parse()
                .expect("PORT must be a valid number"),
            database_url: env::var("DATABASE_URL")
                .unwrap_or_else(|_| "postgres://bellwether:bellwether123@localhost:5432/inventory_db".to_string()),
            environment: env::var("RUST_ENV").unwrap_or_else(|_| "development".to_string()),
        }
    }
}