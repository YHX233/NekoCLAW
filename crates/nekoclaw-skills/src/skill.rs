use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Skill {
    pub name: String,
    pub version: String,
    pub description: String,
    pub author: Option<String>,
    pub tags: Vec<String>,
    pub definition: SkillDefinition,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillDefinition {
    pub tools: Vec<String>,
    pub prompt: String,
    pub parameters: Vec<SkillParameter>,
    pub examples: Vec<SkillExample>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillParameter {
    pub name: String,
    pub description: String,
    #[serde(rename = "type")]
    pub param_type: String,
    pub required: bool,
    pub default: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillExample {
    pub input: String,
    pub output: String,
}

impl Skill {
    pub fn to_system_prompt(&self) -> String {
        let mut prompt = format!(
            "# Skill: {}\n\n{}\n\n",
            self.name, self.description
        );
        
        if !self.definition.tools.is_empty() {
            prompt.push_str("## Required Tools\n");
            for tool in &self.definition.tools {
                prompt.push_str(&format!("- {}\n", tool));
            }
            prompt.push('\n');
        }
        
        prompt.push_str("## Instructions\n");
        prompt.push_str(&self.definition.prompt);
        prompt.push_str("\n\n");
        
        if !self.definition.parameters.is_empty() {
            prompt.push_str("## Parameters\n");
            for param in &self.definition.parameters {
                prompt.push_str(&format!(
                    "- {} ({}): {}{}\n",
                    param.name,
                    param.param_type,
                    param.description,
                    if param.required { " [Required]" } else { "" }
                ));
            }
            prompt.push('\n');
        }
        
        if !self.definition.examples.is_empty() {
            prompt.push_str("## Examples\n");
            for example in &self.definition.examples {
                prompt.push_str(&format!("Input: {}\nOutput: {}\n\n", example.input, example.output));
            }
        }
        
        prompt
    }
}
