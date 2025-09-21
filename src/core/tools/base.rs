use anyhow::Result;
use async_trait::async_trait;
use serde_json::Value;

#[async_trait]
pub trait Tool: Send + Sync {
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn parameters(&self) -> Value;
    async fn execute(&self, args: Value) -> Result<String>;
}

pub fn extract_tool_calls(text: &str) -> Vec<(String, Value)> {
    let mut tool_calls = Vec::new();

    // Try to parse the entire response as JSON first
    if let Ok(json_value) = serde_json::from_str::<Value>(text.trim()) {
        // Check for direct tool format: { "tool": "name", "args": {...} }
        if let (Some(tool_name), Some(args)) = (
            json_value.get("tool").and_then(|v| v.as_str()),
            json_value.get("args")
        ) {
            tool_calls.push((tool_name.to_string(), args.clone()));
            return tool_calls;
        }

        // Check for tool_calls array format
        if let Some(tools) = json_value.get("tool_calls").and_then(|v| v.as_array()) {
            for tool in tools {
                if let (Some(name), Some(args)) = (
                    tool.get("name").and_then(|v| v.as_str()),
                    tool.get("arguments")
                ) {
                    tool_calls.push((name.to_string(), args.clone()));
                }
            }
        }
    }

    // Look for JSON blocks in markdown format
    if text.contains("```json") && text.contains("\"tool\"") {
        let mut start_pos = 0;
        while let Some(start) = text[start_pos..].find("```json") {
            let absolute_start = start_pos + start;
            if let Some(end) = text[absolute_start + 7..].find("```") {
                let json_content = &text[absolute_start + 7..absolute_start + 7 + end];
                if let Ok(json_value) = serde_json::from_str::<Value>(json_content.trim()) {
                    if let (Some(tool_name), Some(args)) = (
                        json_value.get("tool").and_then(|v| v.as_str()),
                        json_value.get("args")
                    ) {
                        tool_calls.push((tool_name.to_string(), args.clone()));
                    }
                }
                start_pos = absolute_start + 7 + end + 3;
            } else {
                break;
            }
        }
    }

    // Look for JSON objects anywhere in the text that have "tool" and "args" fields
    let lines: Vec<&str> = text.lines().collect();
    for line in lines {
        let trimmed = line.trim();
        if trimmed.starts_with('{') && trimmed.contains("\"tool\"") && trimmed.contains("\"args\"") {
            if let Ok(json_value) = serde_json::from_str::<Value>(trimmed) {
                if let (Some(tool_name), Some(args)) = (
                    json_value.get("tool").and_then(|v| v.as_str()),
                    json_value.get("args")
                ) {
                    tool_calls.push((tool_name.to_string(), args.clone()));
                }
            }
        }
    }

    tool_calls
}