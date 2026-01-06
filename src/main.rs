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
    let dry_run = cli.dry_run;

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
