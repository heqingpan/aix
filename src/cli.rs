use clap::{Parser, Subcommand};
use crate::agent::AgentType;

#[derive(Debug, Clone)]
pub(crate) enum ParsedCommand {
    Template {
        command_name: String,
        args: String,
    },
    Direct(String),
}

#[derive(Debug, Parser)]
pub(crate) struct Cli {
    #[command(subcommand)]
    pub(crate) agent: AgentCommand,
}

#[derive(Debug, Subcommand)]
pub(crate) enum AgentCommand {
    Opencode {
        #[arg(short, long)]
        model: Option<String>,

        #[arg(short, long, value_name = "SOURCE")]
        cmd_source: Option<String>,

        #[arg(short, long)]
        dry_run: bool,

        source_args: String,
    },
    Cursor {
        #[arg(short, long)]
        model: Option<String>,

        #[arg(short, long, value_name = "SOURCE")]
        cmd_source: Option<String>,

        #[arg(short, long)]
        dry_run: bool,

        source_args: String,
    },
    Claude {
        #[arg(short, long)]
        model: Option<String>,

        #[arg(short, long, value_name = "SOURCE")]
        cmd_source: Option<String>,

        #[arg(short, long)]
        dry_run: bool,

        source_args: String,
    },
    Kiro {
        #[arg(short, long)]
        model: Option<String>,

        #[arg(short, long, value_name = "SOURCE")]
        cmd_source: Option<String>,

        #[arg(short, long)]
        dry_run: bool,

        source_args: String,
    },
    Iflow {
        #[arg(short, long)]
        model: Option<String>,

        #[arg(short, long, value_name = "SOURCE")]
        cmd_source: Option<String>,

        #[arg(short, long)]
        dry_run: bool,

        source_args: String,
    },
}

impl AgentCommand {
    pub fn agent_type(&self) -> AgentType {
        match self {
            AgentCommand::Opencode { .. } => AgentType::OpenCode,
            AgentCommand::Cursor { .. } => AgentType::Cursor,
            AgentCommand::Claude { .. } => AgentType::Claude,
            AgentCommand::Kiro { .. } => AgentType::Kiro,
            AgentCommand::Iflow { .. } => AgentType::Iflow,
        }
    }

    pub fn model(&self) -> Option<&String> {
        match self {
            AgentCommand::Opencode { model, .. } => model.as_ref(),
            AgentCommand::Cursor { model, .. } => model.as_ref(),
            AgentCommand::Claude { model, .. } => model.as_ref(),
            AgentCommand::Kiro { model, .. } => model.as_ref(),
            AgentCommand::Iflow { model, .. } => model.as_ref(),
        }
    }

    pub fn cmd_source(&self) -> Option<&String> {
        match self {
            AgentCommand::Opencode { cmd_source, .. } => cmd_source.as_ref(),
            AgentCommand::Cursor { cmd_source, .. } => cmd_source.as_ref(),
            AgentCommand::Claude { cmd_source, .. } => cmd_source.as_ref(),
            AgentCommand::Kiro { cmd_source, .. } => cmd_source.as_ref(),
            AgentCommand::Iflow { cmd_source, .. } => cmd_source.as_ref(),
        }
    }

    pub fn source_args(&self) -> &String {
        match self {
            AgentCommand::Opencode { source_args, .. } => source_args,
            AgentCommand::Cursor { source_args, .. } => source_args,
            AgentCommand::Claude { source_args, .. } => source_args,
            AgentCommand::Kiro { source_args, .. } => source_args,
            AgentCommand::Iflow { source_args, .. } => source_args,
        }
    }

    pub fn dry_run(&self) -> bool {
        match self {
            AgentCommand::Opencode { dry_run, .. } => *dry_run,
            AgentCommand::Cursor { dry_run, .. } => *dry_run,
            AgentCommand::Claude { dry_run, .. } => *dry_run,
            AgentCommand::Kiro { dry_run, .. } => *dry_run,
            AgentCommand::Iflow { dry_run, .. } => *dry_run,
        }
    }
}

pub fn parse_command(source_args: &str) -> ParsedCommand {
    if let Some(args_without_leading_slash) = source_args.strip_prefix('/') {
        if let Some(space_idx) = args_without_leading_slash.find(' ') {
            let command_name = args_without_leading_slash[..space_idx].to_string();
            let args = args_without_leading_slash[space_idx + 1..].trim().to_string();
            ParsedCommand::Template {
                command_name,
                args,
            }
        } else {
            ParsedCommand::Template {
                command_name: args_without_leading_slash.to_string(),
                args: String::new(),
            }
        }
    } else {
        ParsedCommand::Direct(source_args.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_direct_args() {
        let result = parse_command("直接参数内容");
        assert!(matches!(result, ParsedCommand::Direct(_)));
        if let ParsedCommand::Direct(args) = result {
            assert_eq!(args, "直接参数内容");
        }
    }

    #[test]
    fn test_parse_template_with_args() {
        let result = parse_command("/check-code 文件路径");
        assert!(matches!(result, ParsedCommand::Template { .. }));
        if let ParsedCommand::Template { command_name, args } = result {
            assert_eq!(command_name, "check-code");
            assert_eq!(args, "文件路径");
        }
    }

    #[test]
    fn test_parse_template_without_args() {
        let result = parse_command("/check-code");
        assert!(matches!(result, ParsedCommand::Template { .. }));
        if let ParsedCommand::Template { command_name, args } = result {
            assert_eq!(command_name, "check-code");
            assert_eq!(args, "");
        }
    }

    #[test]
    fn test_parse_template_with_path() {
        let result = parse_command("/common/refactor 函数名");
        assert!(matches!(result, ParsedCommand::Template { .. }));
        if let ParsedCommand::Template { command_name, args } = result {
            assert_eq!(command_name, "common/refactor");
            assert_eq!(args, "函数名");
        }
    }
}
