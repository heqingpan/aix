use crate::agent::AgentType;
use std::process::Command;
use anyhow::Result;

pub struct ExecuteRequest {
    pub agent_type: AgentType,
    pub model: Option<String>,
    pub final_args: String,
    pub dry_run: bool,
}

pub fn print_command_info(final_args: &str, target_command: &str) {
    println!("最终参数: {}", final_args);
    println!("最终命令: {}", target_command);
}

pub fn execute_command(request: &ExecuteRequest) -> Result<()> {
    let model_ref = request.model.as_deref();
    let target_command = request.agent_type.build_command(model_ref, &request.final_args);

    if request.dry_run {
        print_command_info(&request.final_args, &target_command);
        return Ok(());
    }

    let args = parse_command_args(&target_command)?;
    let program = &args[0];
    let command_args = &args[1..];

    Command::new(program)
        .args(command_args)
        .spawn()?
        .wait_with_output()?;

    Ok(())
}

fn parse_command_args(command: &str) -> Result<Vec<String>> {
    let mut args = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    let mut chars = command.chars().peekable();

    while let Some(c) = chars.next() {
        match c {
            '"' if !in_quotes => {
                in_quotes = true;
            }
            '"' if in_quotes => {
                in_quotes = false;
                args.push(current.clone());
                current.clear();
            }
            ' ' if !in_quotes => {
                if !current.is_empty() {
                    args.push(current.clone());
                    current.clear();
                }
            }
            _ => {
                current.push(c);
            }
        }
    }

    if !current.is_empty() {
        args.push(current);
    }

    Ok(args)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_command_args_simple() {
        let result = parse_command_args("opencode run test").unwrap();
        assert_eq!(result, vec!["opencode", "run", "test"]);
    }

    #[test]
    fn test_parse_command_args_with_quotes() {
        let result = parse_command_args("opencode run \"test content\"").unwrap();
        assert_eq!(result, vec!["opencode", "run", "test content"]);
    }

    #[test]
    fn test_execute_request_dry_run() {
        let request = ExecuteRequest {
            agent_type: AgentType::OpenCode,
            model: None,
            final_args: "test args".to_string(),
            dry_run: true,
        };
        let result = execute_command(&request);
        assert!(result.is_ok());
    }

    #[test]
    fn test_build_command_opencode_no_model() {
        let cmd = AgentType::OpenCode.build_command(None, "test args");
        assert!(cmd.contains("opencode run"));
        assert!(cmd.contains("test args"));
        assert!(!cmd.contains("--model"));
    }

    #[test]
    fn test_build_command_opencode_with_model() {
        let cmd = AgentType::OpenCode.build_command(Some("gpt-4"), "test args");
        assert!(cmd.contains("opencode run"));
        assert!(cmd.contains("--model gpt-4"));
        assert!(cmd.contains("test args"));
    }

    #[test]
    fn test_build_command_cursor_no_model() {
        let cmd = AgentType::Cursor.build_command(None, "test args");
        assert!(cmd.contains("cursor-agent -f -p"));
        assert!(cmd.contains("test args"));
        assert!(!cmd.contains("--model"));
    }

    #[test]
    fn test_build_command_cursor_with_model() {
        let cmd = AgentType::Cursor.build_command(Some("gpt-4"), "test args");
        assert!(cmd.contains("cursor-agent"));
        assert!(cmd.contains("--model gpt-4"));
        assert!(cmd.contains("-f -p"));
        assert!(cmd.contains("test args"));
    }

    #[test]
    fn test_build_command_claude_no_model() {
        let cmd = AgentType::Claude.build_command(None, "test args");
        assert!(cmd.contains("claude --dangerously-skip-permissions -p"));
        assert!(cmd.contains("test args"));
        assert!(!cmd.contains("--model"));
    }

    #[test]
    fn test_build_command_claude_with_model() {
        let cmd = AgentType::Claude.build_command(Some("claude-3.5"), "test args");
        assert!(cmd.contains("claude"));
        assert!(cmd.contains("--model claude-3.5"));
        assert!(cmd.contains("--dangerously-skip-permissions -p"));
        assert!(cmd.contains("test args"));
    }

    #[test]
    fn test_build_command_kiro_no_model() {
        let cmd = AgentType::Kiro.build_command(None, "test args");
        assert!(cmd.contains("kiro-cli chat -a --no-interactive"));
        assert!(cmd.contains("test args"));
        assert!(!cmd.contains("--model"));
    }

    #[test]
    fn test_build_command_kiro_with_model() {
        let cmd = AgentType::Kiro.build_command(Some("gpt-4"), "test args");
        assert!(cmd.contains("kiro-cli chat -a --no-interactive"));
        assert!(cmd.contains("--model gpt-4"));
        assert!(cmd.contains("test args"));
    }

    #[test]
    fn test_build_command_iflow_no_model() {
        let cmd = AgentType::Iflow.build_command(None, "test args");
        assert!(cmd.contains("iflow -y -p"));
        assert!(cmd.contains("test args"));
        assert!(!cmd.contains("--model"));
    }

    #[test]
    fn test_build_command_iflow_with_model() {
        let cmd = AgentType::Iflow.build_command(Some("gpt-4"), "test args");
        assert!(cmd.contains("iflow -y -p"));
        assert!(cmd.contains("--model gpt-4"));
        assert!(cmd.contains("test args"));
    }

    #[test]
    fn test_execute_request_dry_run_opencode() {
        let request = ExecuteRequest {
            agent_type: AgentType::OpenCode,
            model: Some("gpt-4".to_string()),
            final_args: "test content".to_string(),
            dry_run: true,
        };
        let result = execute_command(&request);
        assert!(result.is_ok());
    }

    #[test]
    fn test_execute_request_dry_run_cursor() {
        let request = ExecuteRequest {
            agent_type: AgentType::Cursor,
            model: None,
            final_args: "cursor args".to_string(),
            dry_run: true,
        };
        let result = execute_command(&request);
        assert!(result.is_ok());
    }

    #[test]
    fn test_execute_request_dry_run_claude() {
        let request = ExecuteRequest {
            agent_type: AgentType::Claude,
            model: Some("claude-3.5".to_string()),
            final_args: "claude content".to_string(),
            dry_run: true,
        };
        let result = execute_command(&request);
        assert!(result.is_ok());
    }

    #[test]
    fn test_execute_request_dry_run_kiro() {
        let request = ExecuteRequest {
            agent_type: AgentType::Kiro,
            model: None,
            final_args: "kiro args".to_string(),
            dry_run: true,
        };
        let result = execute_command(&request);
        assert!(result.is_ok());
    }

    #[test]
    fn test_execute_request_dry_run_iflow() {
        let request = ExecuteRequest {
            agent_type: AgentType::Iflow,
            model: Some("gpt-4".to_string()),
            final_args: "iflow content".to_string(),
            dry_run: true,
        };
        let result = execute_command(&request);
        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_command_args_empty() {
        let result = parse_command_args("").unwrap();
        assert_eq!(result, Vec::<String>::new());
    }

    #[test]
    fn test_parse_command_args_multiple_words() {
        let result = parse_command_args("opencode run --model gpt-4 \"test content\"").unwrap();
        assert!(result.contains(&"opencode".to_string()));
        assert!(result.contains(&"run".to_string()));
        assert!(result.contains(&"--model".to_string()));
        assert!(result.contains(&"gpt-4".to_string()));
        assert!(result.contains(&"test content".to_string()));
    }
}
