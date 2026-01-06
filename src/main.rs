use anyhow::Result;
use clap::Parser;

mod agent;
mod cli;
mod executor;
mod template;

fn main() -> Result<()> {
    let cli = cli::Cli::parse();
    let agent_command = &cli.agent;
    let agent_type = agent_command.agent_type();
    let model = agent_command.model().cloned();
    let cmd_source_str = agent_command.cmd_source();
    let source_args = agent_command.source_args();
    let dry_run = agent_command.dry_run();

    let parsed_command = cli::parse_command(source_args);

    let final_args = match parsed_command {
        cli::ParsedCommand::Template { command_name, args } => {
            let cmd_source = if let Some(source) = cmd_source_str {
                match source.as_str() {
                    "opencode" => Some(agent::AgentType::OpenCode),
                    "cursor" => Some(agent::AgentType::Cursor),
                    "claude" => Some(agent::AgentType::Claude),
                    "kiro" => Some(agent::AgentType::Kiro),
                    "iflow" => Some(agent::AgentType::Iflow),
                    _ => {
                        eprintln!("未知的 cmd_source: {}", source);
                        return Ok(());
                    }
                }
            } else {
                None
            };

            if let Some(template_result) = template::load_template(agent_type, &command_name, cmd_source) {
                template::print_template_info(&command_name, &template_result.path);

                let parsed_template = template::parse_template(&template_result.content)?;
                template::build_final_args(&parsed_template.content, &args)
            } else {
                args.clone()
            }
        }
        cli::ParsedCommand::Direct(args) => args.clone(),
    };

    let execute_request = executor::ExecuteRequest {
        agent_type,
        model,
        final_args,
        dry_run,
    };

    executor::execute_command(&execute_request)?;

    Ok(())
}

#[cfg(test)]
mod integration_tests {
    use super::*;
    use crate::cli::Cli;
    use crate::agent::AgentType;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_full_flow_direct_args_opencode() {
        let original_dir = std::env::current_dir().unwrap();
        let cli = Cli::try_parse_from(["aix", "opencode", "直接参数内容"]).unwrap();
        
        let agent_command = &cli.agent;
        assert_eq!(agent_command.dry_run(), false);
        let agent_type = agent_command.agent_type();
        assert_eq!(agent_type, AgentType::OpenCode);
        
        let parsed_command = cli::parse_command(agent_command.source_args());
        assert!(matches!(parsed_command, cli::ParsedCommand::Direct(_)));
        
        if let cli::ParsedCommand::Direct(args) = parsed_command {
            assert_eq!(args, "直接参数内容");
        }
        
        std::env::set_current_dir(original_dir).unwrap();
    }

    #[test]
    fn test_full_flow_direct_args_with_model() {
        let cli = Cli::try_parse_from(["aix", "cursor", "--model", "gpt-4", "测试内容"]).unwrap();
        
        let agent_command = &cli.agent;
        let agent_type = agent_command.agent_type();
        let model = agent_command.model();
        
        assert_eq!(agent_type, AgentType::Cursor);
        assert_eq!(model, Some(&"gpt-4".to_string()));
    }

    #[test]
    fn test_full_flow_template_mode() {
        let temp_dir = TempDir::new().unwrap();
        let config_dir = temp_dir.path().join(".opencode").join("command");
        fs::create_dir_all(&config_dir).unwrap();
        
        let template_path = config_dir.join("test.md");
        fs::write(&template_path, "Check $ARGUMENTS").unwrap();
        
        let original_dir = std::env::current_dir().unwrap();
        std::env::set_current_dir(temp_dir.path()).unwrap();
        
        let parsed_command = cli::parse_command("/test files");
        
        std::env::set_current_dir(original_dir).unwrap();
        
        assert!(matches!(parsed_command, cli::ParsedCommand::Template { .. }));
    }

    #[test]
    fn test_full_flow_dry_run() {
        let cli = Cli::try_parse_from(["aix", "claude", "--dry-run", "测试内容"]).unwrap();
        
        let agent_command = &cli.agent;
        assert_eq!(agent_command.dry_run(), true);
        let agent_type = agent_command.agent_type();
        
        assert_eq!(agent_type, AgentType::Claude);
    }

    #[test]
    fn test_full_flow_cmd_source() {
        let cli = Cli::try_parse_from([
            "aix", "kiro", "--cmd-source", "opencode", "/test args"
        ]).unwrap();
        
        let agent_command = &cli.agent;
        let cmd_source = agent_command.cmd_source();
        
        assert_eq!(cmd_source, Some(&"opencode".to_string()));
    }

    #[test]
    fn test_full_flow_all_agent_types() {
        let cli_opencode = Cli::try_parse_from(["aix", "opencode", "test"]).unwrap();
        assert_eq!(cli_opencode.agent.agent_type(), AgentType::OpenCode);
        
        let cli_cursor = Cli::try_parse_from(["aix", "cursor", "test"]).unwrap();
        assert_eq!(cli_cursor.agent.agent_type(), AgentType::Cursor);
        
        let cli_claude = Cli::try_parse_from(["aix", "claude", "test"]).unwrap();
        assert_eq!(cli_claude.agent.agent_type(), AgentType::Claude);
        
        let cli_kiro = Cli::try_parse_from(["aix", "kiro", "test"]).unwrap();
        assert_eq!(cli_kiro.agent.agent_type(), AgentType::Kiro);
        
        let cli_iflow = Cli::try_parse_from(["aix", "iflow", "test"]).unwrap();
        assert_eq!(cli_iflow.agent.agent_type(), AgentType::Iflow);
    }

    #[test]
    fn test_full_flow_template_with_args() {
        let temp_dir = TempDir::new().unwrap();
        let config_dir = temp_dir.path().join(".cursor").join("commands").join("common");
        fs::create_dir_all(&config_dir).unwrap();
        
        let template_path = config_dir.join("refactor.md");
        fs::write(&template_path, "Refactor function $ARGUMENTS").unwrap();
        
        let original_dir = std::env::current_dir().unwrap();
        std::env::set_current_dir(temp_dir.path()).unwrap();
        
        let parsed_command = cli::parse_command("/common/refactor myFunction");
        
        std::env::set_current_dir(original_dir).unwrap();
        
        assert!(matches!(parsed_command, cli::ParsedCommand::Template { .. }));
        
        if let cli::ParsedCommand::Template { command_name, args } = parsed_command {
            assert_eq!(command_name, "common/refactor");
            assert_eq!(args, "myFunction");
        }
    }

    #[test]
    fn test_full_flow_template_without_args() {
        let parsed_command = cli::parse_command("/test-command");
        assert!(matches!(parsed_command, cli::ParsedCommand::Template { .. }));
        
        if let cli::ParsedCommand::Template { command_name, args } = parsed_command {
            assert_eq!(command_name, "test-command");
            assert_eq!(args, "");
        }
    }

    #[test]
    fn test_full_flow_build_command_integration() {
        let agent_type = AgentType::OpenCode;
        let model = Some("gpt-4".to_string());
        let final_args = "test content".to_string();
        
        let execute_request = executor::ExecuteRequest {
            agent_type,
            model,
            final_args,
            dry_run: true,
        };
        
        let result = executor::execute_command(&execute_request);
        assert!(result.is_ok());
    }

    #[test]
    fn test_full_flow_multiple_models() {
        let cli = Cli::try_parse_from([
            "aix", "claude", "--model", "claude-3.5", "test content"
        ]).unwrap();
        
        let agent_command = &cli.agent;
        let model = agent_command.model().cloned();
        let agent_type = agent_command.agent_type();
        
        assert_eq!(model, Some("claude-3.5".to_string()));
        assert_eq!(agent_type, AgentType::Claude);
        
        let command = agent_type.build_command(model.as_deref(), "test content");
        assert!(command.contains("--model claude-3.5"));
    }

    #[test]
    fn test_full_flow_template_fallback_to_direct() {
        let parsed_command = cli::parse_command("/nonexistent args");
        assert!(matches!(parsed_command, cli::ParsedCommand::Template { .. }));
        
        if let cli::ParsedCommand::Template { command_name, args } = parsed_command {
            assert_eq!(command_name, "nonexistent");
            assert_eq!(args, "args");
        }
    }
}
