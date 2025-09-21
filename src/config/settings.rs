use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::env;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiConfig {
    pub title: String,
    pub description: String,
    pub version: String,
    pub host: String,
    pub port: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderConfig {
    pub name: String,
    pub base_url: String,
    pub api_key: Option<String>,
    pub timeout: f64,
    pub default_model: String,
    pub supported_models: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolConfig {
    pub max_execution_time: f64,
    pub max_search_results: usize,
    pub http_timeout: f64,
    pub weather_cache_ttl: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RateLimit {
    pub requests_per_minute: u32,
    pub burst_size: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityConfig {
    pub allowed_domains: Vec<String>,
    pub blocked_domains: Vec<String>,
    pub max_request_size: usize,
    pub rate_limit: RateLimit,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {
    pub level: String,
    pub format: String,
}

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub api: ApiConfig,
    pub providers: HashMap<String, ProviderConfig>,
    pub default_provider: String,
    pub tools: ToolConfig,
    pub security: SecurityConfig,
    pub logging: LoggingConfig,
    pub external_api_keys: HashMap<String, Option<String>>,
}

impl Default for AppConfig {
    fn default() -> Self {
        let mut providers = HashMap::new();

        // Ollama provider
        providers.insert(
            "ollama".to_string(),
            ProviderConfig {
                name: "Ollama".to_string(),
                base_url: env::var("OLLAMA_URL").unwrap_or_else(|_| "http://localhost:11434".to_string()),
                api_key: None,
                timeout: 120.0,
                default_model: "llama3.2".to_string(),
                supported_models: vec![
                    "llama3.2".to_string(),
                    "llama2".to_string(),
                    "codellama".to_string(),
                    "mistral".to_string(),
                    "phi".to_string(),
                ],
            },
        );

        // Gemini provider
        providers.insert(
            "gemini".to_string(),
            ProviderConfig {
                name: "Google Gemini".to_string(),
                base_url: "https://generativelanguage.googleapis.com/v1beta".to_string(),
                api_key: env::var("GEMINI_API_KEY").ok(),
                timeout: 120.0,
                default_model: "gemini-2.0-flash".to_string(),
                supported_models: vec![
                    "gemini-2.0-flash".to_string(),
                    "gemini-1.5-flash".to_string(),
                    "gemini-1.5-pro".to_string(),
                    "gemini-pro".to_string(),
                    "gemini-pro-vision".to_string(),
                ],
            },
        );

        let mut external_api_keys = HashMap::new();
        external_api_keys.insert("openweather".to_string(), env::var("OPENWEATHER_API_KEY").ok());
        external_api_keys.insert("gemini".to_string(), env::var("GEMINI_API_KEY").ok());

        Self {
            api: ApiConfig {
                title: "AI Agent Workflow API".to_string(),
                description: "AI chatbot with tools powered by Ollama and Gemini".to_string(),
                version: "2.0.0".to_string(),
                host: env::var("API_HOST").unwrap_or_else(|_| "0.0.0.0".to_string()),
                port: env::var("API_PORT")
                    .unwrap_or_else(|_| "8000".to_string())
                    .parse()
                    .unwrap_or(8000),
            },
            providers,
            default_provider: env::var("DEFAULT_AI_PROVIDER").unwrap_or_else(|_| "ollama".to_string()),
            tools: ToolConfig {
                max_execution_time: 30.0,
                max_search_results: 20,
                http_timeout: 30.0,
                weather_cache_ttl: 300, // 5 minutes
            },
            security: SecurityConfig {
                allowed_domains: vec![],
                blocked_domains: vec!["localhost".to_string(), "127.0.0.1".to_string()],
                max_request_size: 1024 * 1024, // 1MB
                rate_limit: RateLimit {
                    requests_per_minute: 60,
                    burst_size: 10,
                },
            },
            logging: LoggingConfig {
                level: env::var("LOG_LEVEL").unwrap_or_else(|_| "INFO".to_string()),
                format: "%(asctime)s - %(name)s - %(levelname)s - %(message)s".to_string(),
            },
            external_api_keys,
        }
    }
}

impl AppConfig {
    pub fn load() -> anyhow::Result<Self> {
        // Load .env file if it exists
        let _ = dotenvy::dotenv();

        Ok(Self::default())
    }

    pub fn get_provider_config(&self, provider: &str) -> Option<&ProviderConfig> {
        self.providers.get(provider)
    }

    pub fn is_provider_available(&self, provider: &str) -> bool {
        if let Some(config) = self.providers.get(provider) {
            match provider {
                "gemini" => config.api_key.is_some(),
                _ => true,
            }
        } else {
            false
        }
    }

    pub fn get_available_providers(&self) -> Vec<String> {
        self.providers
            .keys()
            .filter(|&name| self.is_provider_available(name))
            .cloned()
            .collect()
    }
}
