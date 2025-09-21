mod api;
mod config;
mod core;
mod models;
mod services;

use anyhow::Result;
use axum::{
    routing::{get, post},
    Router,
};
use config::AppConfig;
use crate::core::ChatBot;
use api::endpoints::AppState;
use std::sync::Arc;
use tower::ServiceBuilder;
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "chaibot=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Load configuration
    let config = AppConfig::load()?;
    let addr = format!("{}:{}", config.api.host, config.api.port);

    tracing::info!("Starting ChaiBot API v{}", config.api.version);
    tracing::info!("Server will run on: {}", addr);

    // Create chatbot with config
    let chatbot = ChatBot::new(config.clone());

    // Create shared app state
    let app_state = Arc::new(AppState {
        config: Arc::new(config),
        chatbot,
    });

    // Prepare OpenAPI documentation handlers
    let (openapi_spec, swagger_html) = openapi_assets();

    let openapi_route = {
        let openapi_spec = openapi_spec.clone();
        get(move || {
            let openapi_spec = openapi_spec.clone();
            async move { axum::Json(openapi_spec.as_ref().clone()) }
        })
    };

    let docs_route = {
        let swagger_html = swagger_html.clone();
        get(move || {
            let swagger_html = swagger_html.clone();
            async move { axum::response::Html(swagger_html.as_ref().clone()) }
        })
    };

    // Build our application with routes
    let app = Router::new()
        .route("/health", get(api::endpoints::health))
        .route("/system", get(api::endpoints::system_info))
        .route("/providers", get(api::endpoints::get_providers))
        .route("/providers/:provider", get(api::endpoints::get_provider))
        .route("/tools", get(api::endpoints::get_tools))
        .route("/api-docs/openapi.json", openapi_route)
        .route("/docs", docs_route)
        .route("/chat", post(api::endpoints::chat))
        .layer(
            ServiceBuilder::new()
                .layer(TraceLayer::new_for_http())
                .layer(CorsLayer::permissive()),
        )
        .with_state(app_state);

    // Run the server
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!("API server listening on {}", addr);
    tracing::info!("API documentation available at: http://{}/docs", addr);

    axum::serve(listener, app).await?;

    Ok(())
}

fn openapi_assets() -> (Arc<serde_json::Value>, Arc<String>) {
    use utoipa::OpenApi;

    #[derive(OpenApi)]
    #[openapi(
        paths(
            api::endpoints::health,
            api::endpoints::system_info,
            api::endpoints::get_providers,
            api::endpoints::get_provider,
            api::endpoints::get_tools,
            api::endpoints::chat,
        ),
        components(
            schemas(
                models::ChatRequest,
                models::ChatResponse,
                models::ProviderInfo,
                models::SystemInfo,
                models::HealthResponse,
                models::ProvidersResponse,
                models::ToolInfo,
                models::ToolsResponse,
                models::ErrorResponse,
            )
        ),
        tags(
            (name = "chat", description = "Chat endpoints"),
            (name = "system", description = "System information endpoints"),
            (name = "providers", description = "AI provider endpoints"),
            (name = "tools", description = "Tool management endpoints"),
        ),
        info(
            title = "AI Agent Workflow API",
            description = "AI chatbot with tools powered by Ollama and Gemini",
            version = "2.0.0",
        )
    )]
    struct ApiDoc;

    let openapi = ApiDoc::openapi();
    let openapi_value = Arc::new(serde_json::to_value(&openapi).expect("failed to serialize OpenAPI document"));
    let docs_html = Arc::new(swagger_ui_html());

    (openapi_value, docs_html)
}

fn swagger_ui_html() -> String {
    r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1" />
    <title>AI Agent Workflow API Docs</title>
    <link rel="stylesheet" href="https://cdn.jsdelivr.net/npm/swagger-ui-dist@5/swagger-ui.css" />
</head>
<body>
    <div id="swagger-ui"></div>
    <script src="https://cdn.jsdelivr.net/npm/swagger-ui-dist@5/swagger-ui-bundle.js"></script>
    <script>
        window.onload = () => {
            window.ui = SwaggerUIBundle({
                url: '/api-docs/openapi.json',
                dom_id: '#swagger-ui',
                presets: [SwaggerUIBundle.presets.apis],
                layout: 'BaseLayout'
            });
        };
    </script>
</body>
</html>"#
        .to_string()
}
