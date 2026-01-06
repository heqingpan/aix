use crate::agent::AgentType;
use anyhow::Result;
use std::process::Command;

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
    let command_prefix = request.agent_type.build_command_prefix(model_ref);
    let target_command = request
        .agent_type
        .build_command(model_ref, &request.final_args);

    if request.dry_run {
        print_command_info(&request.final_args, &target_command);
        return Ok(());
    }

    let mut args = parse_command_prefix_args(&command_prefix)?;
    args.push(request.final_args.clone());

    let program = &args[0];
    let command_args = &args[1..];

    Command::new(program)
        .args(command_args)
        .spawn()?
        .wait_with_output()?;

    Ok(())
}

fn parse_command_prefix_args(command: &str) -> Result<Vec<String>> {
    let mut args = Vec::new();
    let mut current = String::new();
    let chars = command.chars();

    for c in chars {
        if c == ' ' {
            if !current.is_empty() {
                args.push(current.clone());
                current.clear();
            }
        } else {
            current.push(c);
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
    fn test_parse_command_prefix_args_simple() {
        let result = parse_command_prefix_args("opencode run").unwrap();
        assert_eq!(result, vec!["opencode", "run"]);
    }

    #[test]
    fn test_parse_command_prefix_args_with_model() {
        let result = parse_command_prefix_args("opencode run --model gpt-4").unwrap();
        assert_eq!(result, vec!["opencode", "run", "--model", "gpt-4"]);
    }

    #[test]
    fn test_build_command_prefix_opencode_no_model() {
        let cmd = AgentType::OpenCode.build_command_prefix(None);
        assert_eq!(cmd, "opencode run");
    }

    #[test]
    fn test_build_command_prefix_opencode_with_model() {
        let cmd = AgentType::OpenCode.build_command_prefix(Some("gpt-4"));
        assert_eq!(cmd, "opencode run --model gpt-4");
    }

    #[test]
    fn test_build_command_prefix_cursor_no_model() {
        let cmd = AgentType::Cursor.build_command_prefix(None);
        assert_eq!(cmd, "cursor-agent -f -p");
    }

    #[test]
    fn test_build_command_prefix_cursor_with_model() {
        let cmd = AgentType::Cursor.build_command_prefix(Some("gpt-4"));
        assert_eq!(cmd, "cursor-agent --model gpt-4 -f -p");
    }

    #[test]
    fn test_build_command_prefix_claude_no_model() {
        let cmd = AgentType::Claude.build_command_prefix(None);
        assert_eq!(cmd, "claude --dangerously-skip-permissions -p");
    }

    #[test]
    fn test_build_command_prefix_claude_with_model() {
        let cmd = AgentType::Claude.build_command_prefix(Some("claude-3.5"));
        assert_eq!(
            cmd,
            "claude --model claude-3.5 --dangerously-skip-permissions -p"
        );
    }

    #[test]
    fn test_build_command_prefix_kiro_no_model() {
        let cmd = AgentType::Kiro.build_command_prefix(None);
        assert_eq!(cmd, "kiro-cli chat -a --no-interactive");
    }

    #[test]
    fn test_build_command_prefix_kiro_with_model() {
        let cmd = AgentType::Kiro.build_command_prefix(Some("gpt-4"));
        assert_eq!(cmd, "kiro-cli chat -a --no-interactive --model gpt-4");
    }

    #[test]
    fn test_build_command_prefix_iflow_no_model() {
        let cmd = AgentType::Iflow.build_command_prefix(None);
        assert_eq!(cmd, "iflow -y -p");
    }

    #[test]
    fn test_build_command_prefix_iflow_with_model() {
        let cmd = AgentType::Iflow.build_command_prefix(Some("gpt-4"));
        assert_eq!(cmd, "iflow -y -p --model gpt-4");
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
    fn test_parse_command_prefix_args_empty() {
        let result = parse_command_prefix_args("").unwrap();
        assert_eq!(result, Vec::<String>::new());
    }

    #[test]
    fn test_parse_command_prefix_args_multiple_words() {
        let result = parse_command_prefix_args("opencode run --model gpt-4").unwrap();
        assert!(result.contains(&"opencode".to_string()));
        assert!(result.contains(&"run".to_string()));
        assert!(result.contains(&"--model".to_string()));
        assert!(result.contains(&"gpt-4".to_string()));
    }
}
