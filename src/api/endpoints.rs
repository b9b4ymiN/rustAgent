use crate::config::AppConfig;
use crate::core::ChatBot;
use crate::models::*;
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
};
use chrono::Utc;
use std::collections::HashMap;
use std::sync::Arc;
use utoipa;

pub struct AppState {
    pub config: Arc<AppConfig>,
    pub chatbot: ChatBot,
}

#[utoipa::path(
    get,
    path = "/health",
    tag = "system",
    responses(
        (status = 200, description = "Health check response", body = HealthResponse)
    )
)]
pub async fn health(State(_state): State<Arc<AppState>>) -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "healthy".to_string(),
        timestamp: Utc::now().to_rfc3339(),
        service: "AI Agent Workflow API".to_string(),
    })
}

#[utoipa::path(
    get,
    path = "/system",
    tag = "system",
    responses(
        (status = 200, description = "System information", body = SystemInfo)
    )
)]
pub async fn system_info(State(state): State<Arc<AppState>>) -> Json<SystemInfo> {
    let mut available_providers = Vec::new();

    for (provider_name, provider_config) in &state.config.providers {
        let provider_info = ProviderInfo {
            name: provider_config.name.clone(),
            available: state.config.is_provider_available(provider_name),
            supported_models: provider_config.supported_models.clone(),
            default_model: provider_config.default_model.clone(),
            configuration: None,
        };
        available_providers.push(provider_info);
    }

    // TODO: Get available tools from tool manager
    let available_tools = vec![
        "get_time".to_string(),
        "calculate".to_string(),
        "http_get".to_string(),
        "search_text".to_string(),
        "get_weather".to_string(),
    ];

    Json(SystemInfo {
        version: state.config.api.version.clone(),
        available_providers,
        available_tools,
        default_provider: state.config.default_provider.clone(),
    })
}

#[utoipa::path(
    get,
    path = "/providers",
    tag = "providers",
    responses(
        (status = 200, description = "List of providers", body = ProvidersResponse)
    )
)]
pub async fn get_providers(State(state): State<Arc<AppState>>) -> Json<ProvidersResponse> {
    let mut providers = HashMap::new();

    for (provider_name, provider_config) in &state.config.providers {
        let provider_info = ProviderInfo {
            name: provider_config.name.clone(),
            available: state.config.is_provider_available(provider_name),
            supported_models: provider_config.supported_models.clone(),
            default_model: provider_config.default_model.clone(),
            configuration: None,
        };
        providers.insert(provider_name.clone(), provider_info);
    }

    let available_count = providers
        .values()
        .filter(|p| p.available)
        .count();

    Json(ProvidersResponse {
        providers,
        default_provider: state.config.default_provider.clone(),
        available_count,
    })
}

#[utoipa::path(
    get,
    path = "/providers/{provider}",
    tag = "providers",
    params(
        ("provider" = String, Path, description = "Provider name")
    ),
    responses(
        (status = 200, description = "Provider information", body = ProviderInfo),
        (status = 404, description = "Provider not found", body = ErrorResponse)
    )
)]
pub async fn get_provider(
    Path(provider_name): Path<String>,
    State(state): State<Arc<AppState>>,
) -> Result<Json<ProviderInfo>, (StatusCode, Json<ErrorResponse>)> {
    if let Some(provider_config) = state.config.providers.get(&provider_name) {
        let mut configuration = serde_json::Map::new();
        configuration.insert("base_url".to_string(), serde_json::Value::String(provider_config.base_url.clone()));
        configuration.insert("timeout".to_string(), serde_json::Value::Number(serde_json::Number::from_f64(provider_config.timeout).unwrap()));

        let provider_info = ProviderInfo {
            name: provider_config.name.clone(),
            available: state.config.is_provider_available(&provider_name),
            supported_models: provider_config.supported_models.clone(),
            default_model: provider_config.default_model.clone(),
            configuration: Some(serde_json::Value::Object(configuration)),
        };

        Ok(Json(provider_info))
    } else {
        Err((
            StatusCode::NOT_FOUND,
            Json(ErrorResponse {
                error: format!("Provider '{}' not found", provider_name),
                details: None,
                timestamp: Utc::now().to_rfc3339(),
            }),
        ))
    }
}

#[utoipa::path(
    get,
    path = "/tools",
    tag = "tools",
    responses(
        (status = 200, description = "List of tools", body = ToolsResponse)
    )
)]
pub async fn get_tools(State(_state): State<Arc<AppState>>) -> Json<ToolsResponse> {
    // TODO: Get tools from tool manager
    let tools = vec![
        ToolInfo {
            name: "get_time".to_string(),
            description: "Get current date and time information".to_string(),
        },
        ToolInfo {
            name: "calculate".to_string(),
            description: "Perform mathematical calculations".to_string(),
        },
        ToolInfo {
            name: "http_get".to_string(),
            description: "Make HTTP GET requests to external APIs".to_string(),
        },
        ToolInfo {
            name: "search_text".to_string(),
            description: "Search for text within content".to_string(),
        },
        ToolInfo {
            name: "get_weather".to_string(),
            description: "Get weather information for cities".to_string(),
        },
    ];

    let system_template = r#"You are an AI assistant with access to various tools. You can help with:
- Getting current time and date
- Performing mathematical calculations
- Making HTTP requests
- Searching text
- Getting weather information
** (professional in thai and english language. Can answer in Thai and English language)**
When you need to use a tool, format your response as: TOOL_USE: tool_name(parameters)"#;

    Json(ToolsResponse {
        tool_count: tools.len(),
        tools,
        system_template: system_template.to_string(),
    })
}

#[utoipa::path(
    post,
    path = "/chat",
    tag = "chat",
    request_body = ChatRequest,
    responses(
        (status = 200, description = "Chat response", body = ChatResponse),
        (status = 400, description = "Bad request", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse)
    )
)]
pub async fn chat(
    State(state): State<Arc<AppState>>,
    Json(request): Json<ChatRequest>,
) -> Result<Json<ChatResponse>, (StatusCode, Json<ErrorResponse>)> {
    // Validate request
    if let Err(validation_error) = request.validate() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse {
                error: "Validation failed".to_string(),
                details: Some(validation_error),
                timestamp: Utc::now().to_rfc3339(),
            }),
        ));
    }

    // Check if provider is available
    if !state.config.is_provider_available(&request.provider) {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse {
                error: format!("Provider '{}' is not available", request.provider),
                details: None,
                timestamp: Utc::now().to_rfc3339(),
            }),
        ));
    }

    // Use actual ChatBot implementation
    match state.chatbot.chat(&request).await {
        Ok(response) => Ok(Json(response)),
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                error: "Chat processing failed".to_string(),
                details: Some(e.to_string()),
                timestamp: Utc::now().to_rfc3339(),
            }),
        ))
    }
}
