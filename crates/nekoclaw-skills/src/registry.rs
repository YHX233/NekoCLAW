use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use parking_lot::RwLock;
use tracing::info;

use crate::error::SkillResult;
use crate::loader::SkillLoader;
use crate::skill::Skill;

#[derive(Debug, Clone)]
pub struct SkillRegistry {
    skills: Arc<RwLock<HashMap<String, Skill>>>,
    skills_dir: PathBuf,
}

impl SkillRegistry {
    pub fn new(skills_dir: PathBuf) -> Self {
        Self {
            skills: Arc::new(RwLock::new(HashMap::new())),
            skills_dir,
        }
    }
    
    pub fn load_skills(&self) -> SkillResult<()> {
        if !self.skills_dir.exists() {
            std::fs::create_dir_all(&self.skills_dir)?;
            info!("Created skills directory: {:?}", self.skills_dir);
            return Ok(());
        }
        
        let skills = SkillLoader::load_from_directory(&self.skills_dir)?;
        
        let mut map = self.skills.write();
        for skill in skills {
            info!("Loaded skill: {} v{}", skill.name, skill.version);
            map.insert(skill.name.clone(), skill);
        }
        
        Ok(())
    }
    
    pub fn get(&self, name: &str) -> Option<Skill> {
        self.skills.read().get(name).cloned()
    }
    
    pub fn list(&self) -> Vec<Skill> {
        self.skills.read().values().cloned().collect()
    }
    
    pub fn list_names(&self) -> Vec<String> {
        self.skills.read().keys().cloned().collect()
    }
    
    pub fn register(&self, skill: Skill) {
        info!("Registering skill: {} v{}", skill.name, skill.version);
        self.skills.write().insert(skill.name.clone(), skill);
    }
    
    pub fn unregister(&self, name: &str) {
        info!("Unregistering skill: {}", name);
        self.skills.write().remove(name);
    }
    
    pub fn enable(&self, name: &str) -> bool {
        if let Some(skill) = self.skills.write().get_mut(name) {
            skill.enabled = true;
            true
        } else {
            false
        }
    }
    
    pub fn disable(&self, name: &str) -> bool {
        if let Some(skill) = self.skills.write().get_mut(name) {
            skill.enabled = false;
            true
        } else {
            false
        }
    }
    
    pub fn get_enabled_skills(&self) -> Vec<Skill> {
        self.skills
            .read()
            .values()
            .filter(|s| s.enabled)
            .cloned()
            .collect()
    }
    
    pub fn get_system_prompt(&self) -> String {
        let skills = self.get_enabled_skills();
        
        if skills.is_empty() {
            String::new()
        } else {
            let mut prompt = String::from("# Loaded Skills\n\n");
            for skill in skills {
                prompt.push_str(&skill.to_system_prompt());
                prompt.push_str("\n---\n\n");
            }
            prompt
        }
    }
}
