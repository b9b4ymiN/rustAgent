use anyhow::Result;
use std::collections::HashMap;
use serde_json::Value;
use super::base::Tool;
use super::{time::TimeTool, calculator::CalculatorTool, http::HttpTool, search::SearchTool, weather::WeatherTool};

pub struct ToolManager {
    tools: HashMap<String, Box<dyn Tool>>,
}

impl std::fmt::Debug for ToolManager {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ToolManager")
            .field("tools", &self.tools.keys().collect::<Vec<_>>())
            .finish()
    }
}

impl ToolManager {
    pub fn new() -> Self {
        let mut tools: HashMap<String, Box<dyn Tool>> = HashMap::new();

        let time_tool = TimeTool::new();
        tools.insert(time_tool.name().to_string(), Box::new(time_tool));

        let calc_tool = CalculatorTool::new();
        tools.insert(calc_tool.name().to_string(), Box::new(calc_tool));

        let http_tool = HttpTool::new();
        tools.insert(http_tool.name().to_string(), Box::new(http_tool));

        let search_tool = SearchTool::new();
        tools.insert(search_tool.name().to_string(), Box::new(search_tool));

        let weather_tool = WeatherTool::new();
        tools.insert(weather_tool.name().to_string(), Box::new(weather_tool));

        Self { tools }
    }

    pub fn get_tool(&self, name: &str) -> Option<&Box<dyn Tool>> {
        self.tools.get(name)
    }

    pub fn list_tools(&self) -> Vec<(&str, &str)> {
        self.tools.iter()
            .map(|(name, tool)| (name.as_str(), tool.description()))
            .collect()
    }

    pub async fn execute_tool(&self, name: &str, args: Value) -> Result<String> {
        match self.tools.get(name) {
            Some(tool) => tool.execute(args).await,
            None => Err(anyhow::anyhow!("Tool '{}' not found", name)),
        }
    }

    pub fn get_system_prompt(&self) -> String {
        let mut prompt = String::from("You are an AI assistant (professional in thai and english language. Can answer in Thai and English language) with access to the following tools:\n\n");

        for (name, tool) in &self.tools {
            prompt.push_str(&format!("**{}**: {}\n", name, tool.description()));
            prompt.push_str(&format!("Parameters: {}\n\n", tool.parameters()));
        }

        prompt.push_str("\nTo use a tool, include a JSON object in your response with the following format:\n");
        prompt.push_str("```json\n{\n  \"tool\": \"tool_name\",\n  \"args\": { \"param1\": \"value1\", \"param2\": \"value2\" }\n}\n```\n\n");
        prompt.push_str("The tool will be executed and the result will be provided to you.");

        prompt
    }
}