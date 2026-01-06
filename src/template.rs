use std::path::{Path, PathBuf};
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
    let filename = format!("{}.md", command_name);
    
    PathBuf::from(agent_type.local_config_dir())
        .join(agent_type.command_dir())
        .join(filename)
}

fn build_home_path(agent_type: &AgentType, command_name: &str) -> PathBuf {
    let filename = format!("{}.md", command_name);
    
    let base = if agent_type == &AgentType::OpenCode {
        "~/.config/opencode"
    } else {
        agent_type.home_config_dir()
    };
    
    PathBuf::from(base)
        .join(agent_type.command_dir())
        .join(filename)
}

pub fn parse_template(template_content: &str) -> anyhow::Result<ParsedTemplate> {
    if !template_content.starts_with("---") {
        return Ok(ParsedTemplate {
            metadata: None,
            content: template_content.trim().to_string(),
        });
    }
    
    let after_first_delimiter = &template_content[3..];
    
    match after_first_delimiter.find("---") {
        Some(end_index) => {
            let metadata_str = &after_first_delimiter[..end_index];
            let content_str = &after_first_delimiter[end_index + 3..];
            
            let metadata = serde_yaml::from_str(metadata_str).ok();
            
            Ok(ParsedTemplate {
                metadata,
                content: content_str.trim().to_string(),
            })
        }
        None => Ok(ParsedTemplate {
            metadata: None,
            content: template_content.trim().to_string(),
        }),
    }
}

pub fn build_final_args(template_content: &str, args: &str) -> String {
    template_content.replace("$ARGUMENTS", args)
}

pub fn print_template_info(command_name: &str, template_path: &str) {
    println!("使用命令: /{}", command_name);
    println!("命令模板路径: {}", template_path);
}

fn try_load_file(path: &Path) -> Option<(String, String)> {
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
