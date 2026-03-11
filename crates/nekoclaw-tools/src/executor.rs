use std::sync::Arc;

use crate::registry::ToolRegistry;
use crate::tools::ToolResult;
use crate::ToolError;

pub struct ToolExecutor {
    registry: Arc<ToolRegistry>,
}

impl Default for ToolExecutor {
    fn default() -> Self {
        Self::new(Arc::new(ToolRegistry::new()))
    }
}

impl ToolExecutor {
    pub fn new(registry: Arc<ToolRegistry>) -> Self {
        Self { registry }
    }
    
    pub fn registry(&self) -> &Arc<ToolRegistry> {
        &self.registry
    }
    
    pub async fn execute(
        &self,
        tool_name: &str,
        args: serde_json::Value,
    ) -> Result<ToolResult, ToolError> {
        let tool = self
            .registry
            .get(tool_name)
            .ok_or_else(|| ToolError::NotFound(tool_name.to_string()))?;
        
        tool.execute(args).await
    }
    
    pub fn list_tools(&self) -> Vec<crate::tools::ToolDefinition> {
        self.registry.list()
    }
    
    pub fn get_openai_tools(&self) -> Vec<serde_json::Value> {
        self.registry.get_openai_tools()
    }
}
