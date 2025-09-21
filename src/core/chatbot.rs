use anyhow::Result;
use std::time::Instant;
use crate::config::AppConfig;
use crate::models::{ChatRequest, ChatResponse};
use super::tools::{ToolManager, base::extract_tool_calls};

#[derive(Debug)]
pub struct ChatBot {
    config: AppConfig,
    tool_manager: ToolManager,
}

impl ChatBot {
    pub fn new(config: AppConfig) -> Self {
        Self {
            config,
            tool_manager: ToolManager::new(),
        }
    }

    pub async fn chat(&self, request: &ChatRequest) -> Result<ChatResponse> {
        let start_time = Instant::now();

        request.validate().map_err(|e| anyhow::anyhow!(e))?;

        let provider = if self.config.is_provider_available(&request.provider) {
            &request.provider
        } else {
            &self.config.default_provider
        };

        let system_prompt = self.tool_manager.get_system_prompt();
        let enhanced_message = format!("{}\n\nUser: {}", system_prompt, request.message);

        let mut enhanced_request = request.clone();
        enhanced_request.message = enhanced_message;

        let response_text = match provider.as_str() {
            "ollama" => self.chat_with_ollama(&enhanced_request).await?,
            "gemini" => self.chat_with_gemini(&enhanced_request).await?,
            _ => return Err(anyhow::anyhow!("Unsupported provider: {}", provider)),
        };

        let mut tools_used = Vec::new();
        let tool_calls = extract_tool_calls(&response_text);

        let final_response = if tool_calls.is_empty() {
            // No tools called, return AI response as-is
            response_text
        } else {
            // Tools were called, replace the technical response with natural language
            let mut tool_results = Vec::new();

            for (tool_name, args) in tool_calls {
                match self.tool_manager.execute_tool(&tool_name, args).await {
                    Ok(result) => {
                        tools_used.push(tool_name.clone());
                        tool_results.push(result);
                    }
                    Err(e) => {
                        tool_results.push(format!("Error using {}: {}", tool_name, e));
                    }
                }
            }

            // Create a natural response based on the tool results
            if tool_results.len() == 1 {
                tool_results[0].clone()
            } else {
                tool_results.join("\n\n")
            }
        };

        let execution_time = start_time.elapsed().as_secs_f64();

        Ok(ChatResponse {
            response: final_response,
            tools_used,
            execution_time,
            provider: provider.clone(),
            model: request.model.clone(),
        })
    }

    async fn chat_with_ollama(&self, request: &ChatRequest) -> Result<String> {
        let ollama_config = self.config.get_provider_config("ollama")
            .ok_or_else(|| anyhow::anyhow!("Ollama provider not configured"))?;

        let client = reqwest::Client::new();
        let url = format!("{}/api/generate", ollama_config.base_url);

        let payload = serde_json::json!({
            "model": request.model,
            "prompt": request.message,
            "stream": false,
            "options": {
                "temperature": request.temperature,
                "num_predict": request.max_tokens
            }
        });

        let response = client
            .post(&url)
            .header("Content-Type", "application/json; charset=utf-8")
            .json(&payload)
            .timeout(std::time::Duration::from_secs(ollama_config.timeout as u64))
            .send()
            .await?;

        if !response.status().is_success() {
            return Err(anyhow::anyhow!("Ollama API error: {}", response.status()));
        }

        let json: serde_json::Value = response.json().await?;
        let response_text = json["response"]
            .as_str()
            .unwrap_or("No response from Ollama")
            .to_string();

        Ok(response_text)
    }

    async fn chat_with_gemini(&self, request: &ChatRequest) -> Result<String> {
        let gemini_config = self.config.get_provider_config("gemini")
            .ok_or_else(|| anyhow::anyhow!("Gemini provider not configured"))?;

        let api_key = gemini_config.api_key.as_ref()
            .ok_or_else(|| anyhow::anyhow!("Gemini API key not provided"))?;

        let client = reqwest::Client::new();
        let url = format!("{}/models/{}:generateContent?key={}",
            gemini_config.base_url, request.model, api_key);

        let payload = serde_json::json!({
            "contents": [{
                "parts": [{
                    "text": request.message
                }]
            }],
            "generationConfig": {
                "temperature": request.temperature,
                "maxOutputTokens": request.max_tokens
            }
        });

        eprintln!("DEBUG Gemini request message: '{}'", request.message);
        eprintln!("DEBUG Gemini payload: {}", serde_json::to_string_pretty(&payload).unwrap_or_default());

        let response = client
            .post(&url)
            .header("Content-Type", "application/json; charset=utf-8")
            .json(&payload)
            .timeout(std::time::Duration::from_secs(gemini_config.timeout as u64))
            .send()
            .await?;

        if !response.status().is_success() {
            return Err(anyhow::anyhow!("Gemini API error: {}", response.status()));
        }

        let json: serde_json::Value = response.json().await?;
        let response_text = json["candidates"][0]["content"]["parts"][0]["text"]
            .as_str()
            .unwrap_or("No response from Gemini")
            .to_string();

        Ok(response_text)
    }
}