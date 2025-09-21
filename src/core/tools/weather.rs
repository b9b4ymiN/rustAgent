use anyhow::Result;
use async_trait::async_trait;
use serde_json::{json, Value};
use super::base::Tool;

pub struct WeatherTool;

impl WeatherTool {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Tool for WeatherTool {
    fn name(&self) -> &str {
        "weather"
    }

    fn description(&self) -> &str {
        "Get weather information"
    }

    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "location": {
                    "type": "string",
                    "description": "City or location name"
                }
            },
            "required": ["location"]
        })
    }

    async fn execute(&self, args: Value) -> Result<String> {
        let location = args.get("location").and_then(|v| v.as_str()).unwrap_or("");
        Ok(format!("Weather for '{}': [Implementation needed]", location))
    }
}