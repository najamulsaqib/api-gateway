#![allow(unused)]
use once_cell::sync::Lazy;
use std::env;

#[derive(Debug, Clone)]
pub struct Config {
    pub host: String,
    pub debug: bool,
    pub public_coffee_api_base_url: String,
    pub public_user_api_base_url: String,
}

impl Config {
    pub fn from_env() -> Self {
        let host = env::var("HOST")
            .unwrap_or_else(|_| "localhost:5011".to_string())
            .trim()
            .to_string();

        let debug = env::var("DEBUG")
            .map(|v| match v.trim().to_lowercase().as_str() {
                "true" | "1" | "t" | "yes" | "y" => true,
                _ => false,
            })
            .unwrap_or(false);

        let public_coffee_api_base_url = env::var("PUBLIC_COFFEE_API_BASE_URL")
            .unwrap_or_else(|_| "".to_string())
            .trim()
            .to_string();

        let public_user_api_base_url = env::var("PUBLIC_USER_API_BASE_URL")
            .unwrap_or_else(|_| "".to_string())
            .trim()
            .to_string();

        Config {
            host,
            debug,
            public_coffee_api_base_url,
            public_user_api_base_url,
        }
    }
}

pub static CONFIG: Lazy<Config> = Lazy::new(|| Config::from_env());

// Usage:
// use crate::config::CONFIG;
// println!("Listening (bound) on {} but use http://{}:{} for client calls", CONFIG.bind_host, CONFIG.host, CONFIG.port);
// If CONFIG.debug is true, you can enable extra debug features or auto-reload logic.
