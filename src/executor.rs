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
