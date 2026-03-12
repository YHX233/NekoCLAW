use futures::StreamExt;
use std::time::Duration;

use crate::error::{LlmError, LlmResult};
use crate::message::Message;
use crate::provider::ProviderConfig;
use crate::stream::StreamResponse;
use crate::types::{ChatCompletionRequest, ChatCompletionResponse, StreamChunk, ToolDefinition};

pub struct LlmClient {
    config: ProviderConfig,
    http: reqwest::Client,
}

impl LlmClient {
    pub fn new(config: ProviderConfig) -> LlmResult<Self> {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(300))
            .build()
            .map_err(|e| LlmError::ConfigError(e.to_string()))?;
        
        Ok(Self { config, http })
    }
    
    pub fn openai() -> LlmResult<Self> {
        Self::new(ProviderConfig::openai())
    }
    
    pub fn with_api_key(mut self, key: impl Into<String>) -> Self {
        self.config.api_key = Some(key.into());
        self
    }
    
    pub fn with_base_url(mut self, url: impl Into<String>) -> Self {
        self.config.base_url = Some(url.into());
        self
    }
    
    pub fn with_model(mut self, model: impl Into<String>) -> Self {
        self.config.default_model = Some(model.into());
        self
    }
    
    pub async fn chat(
        &self,
        messages: Vec<Message>,
        model: Option<&str>,
    ) -> LlmResult<ChatCompletionResponse> {
        let default_model = self.config.get_default_model();
        let model = model.unwrap_or(&default_model);
        
        let request = ChatCompletionRequest {
            model: model.to_string(),
            messages,
            temperature: None,
            top_p: None,
            max_tokens: None,
            stream: Some(false),
            tools: None,
            tool_choice: None,
        };
        
        let response = self
            .http
            .post(format!("{}/chat/completions", self.config.get_base_url()))
            .header("Content-Type", "application/json")
            .bearer_auth(self.config.get_api_key().unwrap_or_default())
            .json(&request)
            .send()
            .await?;
        
        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_default();
            return Err(LlmError::ApiError(error_text));
        }
        
        let completion: ChatCompletionResponse = response.json().await?;
        Ok(completion)
    }
    
    pub async fn chat_stream(
        &self,
        messages: Vec<Message>,
        model: Option<&str>,
    ) -> LlmResult<StreamResponse> {
        let default_model = self.config.get_default_model();
        let model = model.unwrap_or(&default_model);
        
        let request = ChatCompletionRequest {
            model: model.to_string(),
            messages,
            temperature: None,
            top_p: None,
            max_tokens: None,
            stream: Some(true),
            tools: None,
            tool_choice: None,
        };
        
        let response = self
            .http
            .post(format!("{}/chat/completions", self.config.get_base_url()))
            .header("Content-Type", "application/json")
            .bearer_auth(self.config.get_api_key().unwrap_or_default())
            .json(&request)
            .send()
            .await?;
        
        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_default();
            return Err(LlmError::ApiError(error_text));
        }
        
        let stream = response.bytes_stream().map(|result| {
            match result {
                Ok(bytes) => {
                    let text = String::from_utf8_lossy(&bytes);
                    for line in text.lines() {
                        if let Some(data) = line.strip_prefix("data: ") {
                            if data == "[DONE]" {
                                return None;
                            }
                            if let Ok(chunk) = serde_json::from_str::<StreamChunk>(data) {
                                return Some(Ok(chunk));
                            }
                        }
                    }
                    None
                }
                Err(e) => Some(Err(LlmError::HttpError(e))),
            }
        })
        .filter_map(|x| async move { x });
        
        Ok(StreamResponse::new(stream))
    }
    
    pub async fn chat_with_tools(
        &self,
        messages: Vec<Message>,
        tools: Vec<ToolDefinition>,
        model: Option<&str>,
    ) -> LlmResult<ChatCompletionResponse> {
        let default_model = self.config.get_default_model();
        let model = model.unwrap_or(&default_model);
        
        let request = ChatCompletionRequest {
            model: model.to_string(),
            messages,
            temperature: None,
            top_p: None,
            max_tokens: None,
            stream: Some(false),
            tools: Some(tools),
            tool_choice: None,
        };
        
        let response = self
            .http
            .post(format!("{}/chat/completions", self.config.get_base_url()))
            .header("Content-Type", "application/json")
            .bearer_auth(self.config.get_api_key().unwrap_or_default())
            .json(&request)
            .send()
            .await?;
        
        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_default();
            return Err(LlmError::ApiError(error_text));
        }
        
        let completion: ChatCompletionResponse = response.json().await?;
        Ok(completion)
    }
    
    pub async fn list_models(&self) -> LlmResult<Vec<String>> {
        // 检查是否是 iFlow 或类似的中转服务
        let base_url = self.config.get_base_url();
        let is_iflow = base_url.contains("iflow");
        
        // iFlow 和其他一些中转服务可能不支持 /models 端点
        // 对于这些服务，返回预定义的模型列表
        if is_iflow {
            return Ok(vec![
                "gpt-4o".to_string(),
                "gpt-4o-mini".to_string(),
                "gpt-4-turbo".to_string(),
                "gpt-4".to_string(),
                "gpt-3.5-turbo".to_string(),
                "claude-3-5-sonnet-20241022".to_string(),
                "claude-3-5-sonnet".to_string(),
                "claude-3-opus".to_string(),
                "claude-3-haiku".to_string(),
            ]);
        }
        
        let response = self
            .http
            .get(format!("{}/models", base_url))
            .bearer_auth(self.config.get_api_key().unwrap_or_default())
            .send()
            .await?;
        
        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_default();
            return Err(LlmError::ApiError(error_text));
        }
        
        #[derive(serde::Deserialize)]
        struct ModelsResponse {
            data: Vec<ModelInfo>,
        }
        
        #[derive(serde::Deserialize)]
        struct ModelInfo {
            id: String,
        }
        
        let models: ModelsResponse = response.json().await?;
        Ok(models.data.into_iter().map(|m| m.id).collect())
    }
}
