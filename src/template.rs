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

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_load_template_from_local_dir() {
        let _temp_dir = TempDir::new().unwrap();
        let temp_dir = _temp_dir.path();
        let config_dir = temp_dir.join(".opencode").join("command");
        fs::create_dir_all(&config_dir).unwrap();
        
        let template_path = config_dir.join("test-command.md");
        fs::write(&template_path, "template content").unwrap();
        
        let original_dir = std::env::current_dir().unwrap();
        std::env::set_current_dir(temp_dir).unwrap();
        
        let result = load_template(AgentType::OpenCode, "test-command", None);
        
        std::env::set_current_dir(original_dir).unwrap();
        
        assert!(result.is_some());
        
        let loaded = result.unwrap();
        assert_eq!(loaded.content, "template content");
    }

    #[test]
    fn test_load_template_not_found() {
        let _temp_dir = TempDir::new().unwrap();
        let temp_dir = _temp_dir.path();
        let original_dir = std::env::current_dir().unwrap();
        std::env::set_current_dir(temp_dir).unwrap();
        
        let result = load_template(AgentType::OpenCode, "nonexistent", None);
        
        std::env::set_current_dir(original_dir).unwrap();
        
        assert!(result.is_none());
    }

    #[test]
    fn test_load_template_with_path() {
        let _temp_dir = TempDir::new().unwrap();
        let temp_dir = _temp_dir.path();
        let config_dir = temp_dir.join(".cursor").join("commands").join("common");
        fs::create_dir_all(&config_dir).unwrap();
        
        let template_path = config_dir.join("check.md");
        fs::write(&template_path, "check template").unwrap();
        
        let original_dir = std::env::current_dir().unwrap();
        std::env::set_current_dir(temp_dir).unwrap();
        
        let result = load_template(AgentType::Cursor, "common/check", None);
        
        std::env::set_current_dir(original_dir).unwrap();
        
        assert!(result.is_some());
        
        let loaded = result.unwrap();
        assert_eq!(loaded.content, "check template");
        assert!(loaded.path.contains("common/check.md"));
    }

    #[test]
    fn test_load_template_opencode_uses_command_dir() {
        let _temp_dir = TempDir::new().unwrap();
        let temp_dir = _temp_dir.path();
        let config_dir = temp_dir.join(".opencode").join("command");
        fs::create_dir_all(&config_dir).unwrap();
        
        let template_path = config_dir.join("test.md");
        fs::write(&template_path, "opencode template").unwrap();
        
        let original_dir = std::env::current_dir().unwrap();
        std::env::set_current_dir(temp_dir).unwrap();
        
        let result = load_template(AgentType::OpenCode, "test", None);
        
        std::env::set_current_dir(original_dir).unwrap();
        
        assert!(result.is_some());
        
        let loaded = result.unwrap();
        assert_eq!(loaded.content, "opencode template");
        assert!(loaded.path.contains("command"));
    }

    #[test]
    fn test_load_template_cursor_uses_commands_dir() {
        let _temp_dir = TempDir::new().unwrap();
        let temp_dir = _temp_dir.path();
        let config_dir = temp_dir.join(".cursor").join("commands");
        fs::create_dir_all(&config_dir).unwrap();
        
        let template_path = config_dir.join("test.md");
        fs::write(&template_path, "cursor template").unwrap();
        
        let original_dir = std::env::current_dir().unwrap();
        std::env::set_current_dir(temp_dir).unwrap();
        
        let result = load_template(AgentType::Cursor, "test", None);
        
        std::env::set_current_dir(original_dir).unwrap();
        
        assert!(result.is_some());
        
        let loaded = result.unwrap();
        assert_eq!(loaded.content, "cursor template");
        assert!(loaded.path.contains("commands"));
    }

    #[test]
    fn test_parse_template_with_metadata() {
        let template = r#"---
description: Test template
---
template content"#;
        
        let result = parse_template(template).unwrap();
        assert!(result.metadata.is_some());
        assert_eq!(result.content, "template content");
    }

    #[test]
    fn test_parse_template_without_metadata() {
        let template = "simple template content";
        
        let result = parse_template(template).unwrap();
        assert!(result.metadata.is_none());
        assert_eq!(result.content, "simple template content");
    }

    #[test]
    fn test_parse_template_missing_second_delimiter() {
        let template = "---\ndescription: Test\ntemplate content";
        
        let result = parse_template(template).unwrap();
        assert!(result.metadata.is_none());
    }

    #[test]
    fn test_parse_template_with_complex_metadata() {
        let template = r#"---
name: test
description: A test template
version: 1.0
---
actual template content"#;
        
        let result = parse_template(template).unwrap();
        assert!(result.metadata.is_some());
        assert_eq!(result.content, "actual template content");
    }

    #[test]
    fn test_parse_template_whitespace_handling() {
        let template = r#"---
key: value
---

content with spaces"#;
        
        let result = parse_template(template).unwrap();
        assert_eq!(result.content, "content with spaces");
    }

    #[test]
    fn test_build_final_args_with_placeholder() {
        let template = "Check the code for $ARGUMENTS";
        let args = "bugs and issues";
        let result = build_final_args(template, args);
        assert_eq!(result, "Check the code for bugs and issues");
    }

    #[test]
    fn test_build_final_args_without_placeholder() {
        let template = "Simple template content";
        let args = "test args";
        let result = build_final_args(template, args);
        assert_eq!(result, "Simple template content");
    }

    #[test]
    fn test_build_final_args_empty_args() {
        let template = "Process $ARGUMENTS";
        let args = "";
        let result = build_final_args(template, args);
        assert_eq!(result, "Process ");
    }

    #[test]
    fn test_build_final_args_multiple_placeholders() {
        let template = "First $ARGUMENTS and second $ARGUMENTS";
        let args = "test";
        let result = build_final_args(template, args);
        assert_eq!(result, "First test and second test");
    }

    #[test]
    fn test_build_final_args_complex_template() {
        let template = r#"---
Check the following code for:
- $ARGUMENTS
- Performance issues
- Security vulnerabilities"#;
        let args = "memory leaks";
        let result = build_final_args(template, args);
        assert!(result.contains("memory leaks"));
        assert!(result.contains("- memory leaks"));
    }

    #[test]
    fn test_build_final_args_whitespace_preserved() {
        let template = "  Check  $ARGUMENTS  here  ";
        let args = "test";
        let result = build_final_args(template, args);
        assert_eq!(result, "  Check  test  here  ");
    }

    #[test]
    fn test_load_template_from_cmd_source_opencode_to_kiro() {
        let _temp_dir = TempDir::new().unwrap();
        let temp_dir = _temp_dir.path();
        let config_dir = temp_dir.join(".opencode").join("command");
        fs::create_dir_all(&config_dir).unwrap();
        
        let template_path = config_dir.join("test.md");
        fs::write(&template_path, "opencode template").unwrap();
        
        let original_dir = std::env::current_dir().unwrap();
        std::env::set_current_dir(temp_dir).unwrap();
        
        let result = load_template(AgentType::Kiro, "test", Some(AgentType::OpenCode));
        
        std::env::set_current_dir(original_dir).unwrap();
        
        assert!(result.is_some());
        
        let loaded = result.unwrap();
        assert_eq!(loaded.content, "opencode template");
        assert!(loaded.path.contains(".opencode"));
    }

    #[test]
    fn test_load_template_from_cmd_source_cursor_to_iflow() {
        let _temp_dir = TempDir::new().unwrap();
        let temp_dir = _temp_dir.path();
        let config_dir = temp_dir.join(".cursor").join("commands");
        fs::create_dir_all(&config_dir).unwrap();
        
        let template_path = config_dir.join("test.md");
        fs::write(&template_path, "cursor template").unwrap();
        
        let original_dir = std::env::current_dir().unwrap();
        std::env::set_current_dir(temp_dir).unwrap();
        
        let result = load_template(AgentType::Iflow, "test", Some(AgentType::Cursor));
        
        std::env::set_current_dir(original_dir).unwrap();
        
        assert!(result.is_some());
        
        let loaded = result.unwrap();
        assert_eq!(loaded.content, "cursor template");
        assert!(loaded.path.contains(".cursor"));
    }

    #[test]
    fn test_load_template_cmd_source_opencode_uses_command_dir() {
        let _temp_dir = TempDir::new().unwrap();
        let temp_dir = _temp_dir.path();
        let config_dir = temp_dir.join(".opencode").join("command");
        fs::create_dir_all(&config_dir).unwrap();
        
        let template_path = config_dir.join("test.md");
        fs::write(&template_path, "opencode template").unwrap();
        
        let original_dir = std::env::current_dir().unwrap();
        std::env::set_current_dir(temp_dir).unwrap();
        
        let result = load_template(AgentType::Claude, "test", Some(AgentType::OpenCode));
        
        std::env::set_current_dir(original_dir).unwrap();
        
        assert!(result.is_some());
        
        let loaded = result.unwrap();
        assert_eq!(loaded.content, "opencode template");
        assert!(loaded.path.contains("command"));
    }

    #[test]
    fn test_load_template_cmd_source_non_opencode_uses_commands_dir() {
        let _temp_dir = TempDir::new().unwrap();
        let temp_dir = _temp_dir.path();
        let config_dir = temp_dir.join(".kiro").join("commands");
        fs::create_dir_all(&config_dir).unwrap();
        
        let template_path = config_dir.join("test.md");
        fs::write(&template_path, "kiro template").unwrap();
        
        let original_dir = std::env::current_dir().unwrap();
        std::env::set_current_dir(temp_dir).unwrap();
        
        let result = load_template(AgentType::Claude, "test", Some(AgentType::Kiro));
        
        std::env::set_current_dir(original_dir).unwrap();
        
        assert!(result.is_some());
        
        let loaded = result.unwrap();
        assert_eq!(loaded.content, "kiro template");
        assert!(loaded.path.contains("commands"));
    }

    #[test]
    fn test_load_template_cmd_source_with_path() {
        let _temp_dir = TempDir::new().unwrap();
        let temp_dir = _temp_dir.path();
        let config_dir = temp_dir.join(".cursor").join("commands").join("common");
        fs::create_dir_all(&config_dir).unwrap();
        
        let template_path = config_dir.join("check.md");
        fs::write(&template_path, "cursor template").unwrap();
        
        let original_dir = std::env::current_dir().unwrap();
        std::env::set_current_dir(temp_dir).unwrap();
        
        let result = load_template(AgentType::Claude, "common/check", Some(AgentType::Cursor));
        
        std::env::set_current_dir(original_dir).unwrap();
        
        assert!(result.is_some());
        
        let loaded = result.unwrap();
        assert_eq!(loaded.content, "cursor template");
        assert!(loaded.path.contains("common/check.md"));
    }
}
