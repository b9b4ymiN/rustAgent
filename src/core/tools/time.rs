use anyhow::Result;
use async_trait::async_trait;
use chrono::{Local, Utc};
use serde_json::{json, Value};
use super::base::Tool;

pub struct TimeTool;

impl TimeTool {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Tool for TimeTool {
    fn name(&self) -> &str {
        "time"
    }

    fn description(&self) -> &str {
        "Get current time and date information"
    }

    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "timezone": {
                    "type": "string",
                    "description": "Timezone (local, utc, or specific timezone)",
                    "default": "local"
                },
                "format": {
                    "type": "string",
                    "description": "Output format (iso, timestamp, readable)",
                    "default": "readable"
                }
            }
        })
    }

    async fn execute(&self, args: Value) -> Result<String> {
        let timezone = args.get("timezone")
            .and_then(|v| v.as_str())
            .unwrap_or("local");

        let format = args.get("format")
            .and_then(|v| v.as_str())
            .unwrap_or("readable");

        let result = match timezone {
            "utc" => {
                let now = Utc::now();
                match format {
                    "iso" => format!("The current time in UTC is: {}", now.to_rfc3339()),
                    "timestamp" => format!("The current timestamp is: {}", now.timestamp()),
                    _ => format!("The current time is: {}", now.format("%Y-%m-%d %H:%M:%S UTC")),
                }
            }
            _ => {
                let now = Local::now();
                match format {
                    "iso" => format!("The current time is: {}", now.to_rfc3339()),
                    "timestamp" => format!("The current timestamp is: {}", now.timestamp()),
                    _ => format!("The current time is: {}", now.format("%Y-%m-%d %H:%M:%S %Z")),
                }
            }
        };

        Ok(result)
    }
}