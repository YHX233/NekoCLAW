use std::path::Path;
use walkdir::WalkDir;

use crate::error::SkillResult;
use crate::skill::Skill;

pub struct SkillLoader;

impl SkillLoader {
    pub fn load_from_directory(dir: &Path) -> SkillResult<Vec<Skill>> {
        let mut skills = Vec::new();
        
        for entry in WalkDir::new(dir)
            .min_depth(1)
            .max_depth(2)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            if entry.file_name() == "SKILL.md" || entry.file_name() == "skill.yaml" {
                if let Ok(skill) = Self::load_skill(entry.path()) {
                    skills.push(skill);
                }
            }
        }
        
        Ok(skills)
    }
    
    fn load_skill(path: &Path) -> SkillResult<Skill> {
        let content = std::fs::read_to_string(path)?;
        
        if path.extension().map(|e| e == "yaml").unwrap_or(false) {
            Self::parse_yaml(&content)
        } else {
            Self::parse_markdown(&content)
        }
    }
    
    fn parse_yaml(content: &str) -> SkillResult<Skill> {
        let skill: Skill = serde_yaml::from_str(content)?;
        Ok(skill)
    }
    
    fn parse_markdown(content: &str) -> SkillResult<Skill> {
        let mut name = String::new();
        let mut version = "1.0.0".to_string();
        let mut description = String::new();
        let mut tools = Vec::new();
        let mut prompt = String::new();
        let mut parameters = Vec::new();
        let mut examples = Vec::new();
        
        let mut current_section = String::new();
        let mut in_frontmatter = false;
        let mut frontmatter = String::new();
        
        for line in content.lines() {
            if line.trim() == "---" {
                in_frontmatter = !in_frontmatter;
                continue;
            }
            
            if in_frontmatter {
                frontmatter.push_str(line);
                frontmatter.push('\n');
                continue;
            }
            
            if let Some(stripped) = line.strip_prefix("# ") {
                name = stripped.to_string();
            } else if let Some(stripped) = line.strip_prefix("## ") {
                current_section = stripped.to_lowercase();
            } else if line.starts_with("**Description:**") || line.starts_with("**Description:**") {
                description = line.split(':').nth(1).unwrap_or("").trim().to_string();
            } else {
                match current_section.as_str() {
                    "tools" | "required tools" => {
                        if let Some(stripped) = line.strip_prefix("- ") {
                            tools.push(stripped.trim().to_string());
                        }
                    }
                    "prompt" | "instructions" => {
                        if !line.is_empty() {
                            prompt.push_str(line);
                            prompt.push('\n');
                        }
                    }
                    "parameters" => {
                        if let Some(stripped) = line.strip_prefix("- ") {
                            let parts: Vec<&str> = stripped.split(':').collect();
                            if parts.len() >= 2 {
                                parameters.push(crate::skill::SkillParameter {
                                    name: parts[0].trim().to_string(),
                                    description: parts[1].trim().to_string(),
                                    param_type: "string".to_string(),
                                    required: true,
                                    default: None,
                                });
                            }
                        }
                    }
                    "examples" => {
                        if line.starts_with("Input:") || line.starts_with("**Input:**") {
                            let input = line.split(':').nth(1).unwrap_or("").trim().to_string();
                            examples.push(crate::skill::SkillExample {
                                input,
                                output: String::new(),
                            });
                        } else if line.starts_with("Output:") || line.starts_with("**Output:**") {
                            if let Some(example) = examples.last_mut() {
                                example.output = line.split(':').nth(1).unwrap_or("").trim().to_string();
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        
        if !frontmatter.is_empty() {
            if let Ok(fm) = serde_yaml::from_str::<serde_yaml::Value>(&frontmatter) {
                if let Some(n) = fm.get("name").and_then(|v| v.as_str()) {
                    name = n.to_string();
                }
                if let Some(v) = fm.get("version").and_then(|v| v.as_str()) {
                    version = v.to_string();
                }
                if let Some(d) = fm.get("description").and_then(|v| v.as_str()) {
                    description = d.to_string();
                }
            }
        }
        
        Ok(Skill {
            name,
            version,
            description,
            author: None,
            tags: vec![],
            definition: crate::skill::SkillDefinition {
                tools,
                prompt,
                parameters,
                examples,
            },
            enabled: true,
        })
    }
}
