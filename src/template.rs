use std::path::PathBuf;
use crate::agent::AgentType;

#[derive(Debug, Clone)]
pub struct TemplateLoadResult {
    pub content: String,
    pub path: String,
}

#[derive(Debug, Clone)]
pub struct ParsedTemplate {
    pub metadata: Option<serde_yaml::Value>,
    pub content: String,
}

pub fn load_template(
    agent_type: AgentType,
    command_name: &str,
    cmd_source: Option<AgentType>,
) -> Option<TemplateLoadResult> {
    let source_type = cmd_source.unwrap_or(agent_type);
    
    let local_path = build_local_path(&source_type, command_name);
    if let Some((content, path)) = try_load_file(&local_path) {
        return Some(TemplateLoadResult {
            content,
            path,
        });
    }
    
    let home_path = build_home_path(&source_type, command_name);
    if let Some((content, path)) = try_load_file(&home_path) {
        return Some(TemplateLoadResult {
            content,
            path,
        });
    }
    
    None
}

fn build_local_path(agent_type: &AgentType, command_name: &str) -> PathBuf {
    let command_path = command_name.replace('/', "/");
    let filename = format!("{}.md", command_path);
    
    PathBuf::from(agent_type.local_config_dir())
        .join(agent_type.command_dir())
        .join(filename)
}

fn build_home_path(agent_type: &AgentType, command_name: &str) -> PathBuf {
    let command_path = command_name.replace('/', "/");
    let filename = format!("{}.md", command_path);
    
    let base = if agent_type == &AgentType::OpenCode {
        "~/.config/opencode"
    } else {
        agent_type.home_config_dir()
    };
    
    PathBuf::from(base)
        .join(agent_type.command_dir())
        .join(filename)
}

fn try_load_file(path: &PathBuf) -> Option<(String, String)> {
    let path_str = path.to_str()?;
    let expanded_path = if path_str.starts_with("~/") {
        if let Some(home) = dirs::home_dir() {
            path_str.replacen("~", &home.to_string_lossy(), 1)
        } else {
            return None;
        }
    } else {
        path_str.to_string()
    };
    
    let content = std::fs::read_to_string(&expanded_path).ok()?;
    Some((content, path_str.to_string()))
}
