use std::collections::HashMap;
use std::sync::Arc;

use parking_lot::RwLock;
use serde_json::json;

use crate::tools::{Tool, ToolDefinition};

pub struct ToolRegistry {
    tools: Arc<RwLock<HashMap<String, Arc<dyn Tool>>>>,
}

impl Default for ToolRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl ToolRegistry {
    pub fn new() -> Self {
        let registry = Self {
            tools: Arc::new(RwLock::new(HashMap::new())),
        };
        
        registry.register_default_tools();
        registry
    }
    
    fn register_default_tools(&self) {
        self.register("read", crate::tools::ReadTool);
        self.register("write", crate::tools::WriteTool);
        self.register("edit", crate::tools::EditTool);
        self.register("exec", crate::tools::ExecTool::default());
        self.register("glob", crate::tools::GlobTool);
        self.register("grep", crate::tools::GrepTool);
        self.register("ls", crate::tools::LsTool);
        self.register("web_fetch", crate::tools::WebFetchTool::default());
        self.register("web_search", crate::tools::WebSearchTool::default());
    }
    
    pub fn register<T: Tool + 'static>(&self, name: &str, tool: T) {
        self.tools.write().insert(name.to_string(), Arc::new(tool));
    }
    
    pub fn get(&self, name: &str) -> Option<Arc<dyn Tool>> {
        self.tools.read().get(name).cloned()
    }
    
    pub fn list(&self) -> Vec<ToolDefinition> {
        self.tools
            .read()
            .values()
            .map(|t| t.definition())
            .collect()
    }
    
    pub fn list_names(&self) -> Vec<String> {
        self.tools.read().keys().cloned().collect()
    }
    
    pub fn get_openai_tools(&self) -> Vec<serde_json::Value> {
        self.tools
            .read()
            .values()
            .map(|t| {
                let def = t.definition();
                json!({
                    "type": "function",
                    "function": {
                        "name": def.name,
                        "description": def.description,
                        "parameters": def.parameters
                    }
                })
            })
            .collect()
    }
}
