use anyhow::Result;
use async_trait::async_trait;
use serde_json::{json, Value};
use super::base::Tool;

pub struct HttpTool;

impl HttpTool {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Tool for HttpTool {
    fn name(&self) -> &str {
        "http"
    }

    fn description(&self) -> &str {
        "Make HTTP requests"
    }

    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "url": {
                    "type": "string",
                    "description": "URL to request"
                }
            },
            "required": ["url"]
        })
    }

    async fn execute(&self, args: Value) -> Result<String> {
        let url = args.get("url").and_then(|v| v.as_str()).unwrap_or("");
        Ok(format!("HTTP request to '{}': [Implementation needed]", url))
    }
}
