use async_trait::async_trait;
use serde_json::json;

use crate::tools::{Tool, ToolDefinition, ToolResult};
use crate::ToolError;

pub struct WebFetchTool {
    client: reqwest::Client,
}

impl Default for WebFetchTool {
    fn default() -> Self {
        Self {
            client: reqwest::Client::new(),
        }
    }
}

#[async_trait]
impl Tool for WebFetchTool {
    fn definition(&self) -> ToolDefinition {
        ToolDefinition {
            name: "web_fetch".to_string(),
            description: "Fetch content from a URL and convert HTML to markdown.".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "url": {
                        "type": "string",
                        "description": "The URL to fetch"
                    },
                    "timeout": {
                        "type": "integer",
                        "description": "Timeout in seconds"
                    }
                },
                "required": ["url"]
            }),
            required: vec!["url".to_string()],
        }
    }
    
    async fn execute(&self, args: serde_json::Value) -> Result<ToolResult, ToolError> {
        let url = args["url"]
            .as_str()
            .ok_or_else(|| ToolError::InvalidArguments("url is required".to_string()))?;
        
        let response = self
            .client
            .get(url)
            .send()
            .await
            .map_err(|e| ToolError::ExecutionError(e.to_string()))?;
        
        if !response.status().is_success() {
            return Ok(ToolResult::error(format!(
                "HTTP error: {}",
                response.status()
            )));
        }
        
        let content = response
            .text()
            .await
            .map_err(|e| ToolError::ExecutionError(e.to_string()))?;
        
        let markdown = html_to_markdown(&content);
        
        Ok(ToolResult::success(json!({
            "url": url,
            "content": markdown,
            "content_length": markdown.len()
        })))
    }
}

fn html_to_markdown(html: &str) -> String {
    let mut result = String::new();
    let mut in_script = false;
    let mut in_style = false;
    
    for line in html.lines() {
        let trimmed = line.trim();
        
        if trimmed.contains("<script") {
            in_script = true;
        }
        if trimmed.contains("</script>") {
            in_script = false;
            continue;
        }
        if trimmed.contains("<style") {
            in_style = true;
        }
        if trimmed.contains("</style>") {
            in_style = false;
            continue;
        }
        
        if in_script || in_style {
            continue;
        }
        
        if trimmed.starts_with('<') && !trimmed.starts_with("</") {
            if trimmed.starts_with("<h1") || trimmed.starts_with("<h2") || trimmed.starts_with("<h3") {
                let level = if trimmed.starts_with("<h1") { 1 } else if trimmed.starts_with("<h2") { 2 } else { 3 };
                let text = extract_text(trimmed);
                result.push_str(&format!("{} {}\n\n", "#".repeat(level), text));
            } else if trimmed.starts_with("<p") || trimmed.starts_with("<div") {
                let text = extract_text(trimmed);
                if !text.is_empty() {
                    result.push_str(&format!("{}\n\n", text));
                }
            } else if trimmed.starts_with("<li") {
                let text = extract_text(trimmed);
                result.push_str(&format!("- {}\n", text));
            } else if trimmed.starts_with("<a ") {
                let (text, href) = extract_link(trimmed);
                if let Some(h) = href {
                    result.push_str(&format!("[{}]({}) ", text, h));
                } else {
                    result.push_str(&text);
                }
            } else if trimmed.starts_with("<code") {
                let text = extract_text(trimmed);
                result.push_str(&format!("`{}`", text));
            } else if trimmed.starts_with("<pre") {
                result.push_str("```\n");
            } else if trimmed.starts_with("</pre>") {
                result.push_str("\n```\n");
            }
        } else if !trimmed.starts_with('<') && !trimmed.is_empty() {
            result.push_str(trimmed);
            result.push('\n');
        }
    }
    
    result.trim().to_string()
}

fn extract_text(html: &str) -> String {
    let re = regex::Regex::new(r">([^<]+)<").unwrap();
    re.captures_iter(html)
        .filter_map(|cap| cap.get(1))
        .map(|m| m.as_str().trim())
        .collect::<Vec<_>>()
        .join(" ")
        .trim()
        .to_string()
}

fn extract_link(html: &str) -> (String, Option<String>) {
    let href_re = regex::Regex::new(r#"href="([^"]+)""#).unwrap();
    let href = href_re
        .captures(html)
        .and_then(|cap| cap.get(1))
        .map(|m| m.as_str().to_string());
    
    (extract_text(html), href)
}
