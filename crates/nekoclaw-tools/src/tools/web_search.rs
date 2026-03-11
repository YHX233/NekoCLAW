use async_trait::async_trait;
use serde_json::json;

use crate::tools::{Tool, ToolDefinition, ToolResult};
use crate::ToolError;

pub struct WebSearchTool {
    api_key: Option<String>,
    search_engine_id: Option<String>,
}

impl Default for WebSearchTool {
    fn default() -> Self {
        Self {
            api_key: std::env::var("GOOGLE_API_KEY").ok(),
            search_engine_id: std::env::var("GOOGLE_SEARCH_ENGINE_ID").ok(),
        }
    }
}

impl WebSearchTool {
    pub fn new(api_key: Option<String>, search_engine_id: Option<String>) -> Self {
        Self {
            api_key,
            search_engine_id,
        }
    }
}

#[async_trait]
impl Tool for WebSearchTool {
    fn definition(&self) -> ToolDefinition {
        ToolDefinition {
            name: "web_search".to_string(),
            description: "Search the web for information.".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "query": {
                        "type": "string",
                        "description": "The search query"
                    },
                    "num_results": {
                        "type": "integer",
                        "description": "Number of results to return (default: 5)"
                    }
                },
                "required": ["query"]
            }),
            required: vec!["query".to_string()],
        }
    }
    
    async fn execute(&self, args: serde_json::Value) -> Result<ToolResult, ToolError> {
        let query = args["query"]
            .as_str()
            .ok_or_else(|| ToolError::InvalidArguments("query is required".to_string()))?;
        
        let num_results = args["num_results"].as_u64().unwrap_or(5) as usize;
        
        let api_key = match &self.api_key {
            Some(k) => k,
            None => return Ok(ToolResult::error("GOOGLE_API_KEY not configured")),
        };
        
        let search_engine_id = match &self.search_engine_id {
            Some(id) => id,
            None => return Ok(ToolResult::error("GOOGLE_SEARCH_ENGINE_ID not configured")),
        };
        
        let client = reqwest::Client::new();
        let url = format!(
            "https://www.googleapis.com/customsearch/v1?key={}&cx={}&q={}",
            api_key,
            search_engine_id,
            urlencoding::encode(query)
        );
        
        let response = client
            .get(&url)
            .send()
            .await
            .map_err(|e| ToolError::ExecutionError(e.to_string()))?;
        
        if !response.status().is_success() {
            return Ok(ToolResult::error(format!(
                "Search API error: {}",
                response.status()
            )));
        }
        
        let body: serde_json::Value = response
            .json()
            .await
            .map_err(|e| ToolError::ExecutionError(e.to_string()))?;
        
        let results: Vec<serde_json::Value> = body["items"]
            .as_array()
            .map(|items| {
                items
                    .iter()
                    .take(num_results)
                    .map(|item| {
                        json!({
                            "title": item["title"].as_str().unwrap_or(""),
                            "link": item["link"].as_str().unwrap_or(""),
                            "snippet": item["snippet"].as_str().unwrap_or("")
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        
        Ok(ToolResult::success(json!({
            "query": query,
            "results": results,
            "count": results.len()
        })))
    }
}

mod urlencoding {
    pub fn encode(s: &str) -> String {
        url::form_urlencoded::byte_serialize(s.as_bytes()).collect()
    }
}
