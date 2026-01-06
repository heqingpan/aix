use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AgentType {
    OpenCode,
    Cursor,
    Claude,
    Kiro,
    Iflow,
}

impl fmt::Display for AgentType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AgentType::OpenCode => write!(f, "opencode"),
            AgentType::Cursor => write!(f, "cursor"),
            AgentType::Claude => write!(f, "claude"),
            AgentType::Kiro => write!(f, "kiro"),
            AgentType::Iflow => write!(f, "iflow"),
        }
    }
}

impl AgentType {
    pub fn command_dir(&self) -> &str {
        match self {
            AgentType::OpenCode => "command",
            AgentType::Cursor => "commands",
            AgentType::Claude => "commands",
            AgentType::Kiro => "commands",
            AgentType::Iflow => "commands",
        }
    }

    pub fn local_config_dir(&self) -> &'static str {
        match self {
            AgentType::OpenCode => ".opencode",
            AgentType::Cursor => ".cursor",
            AgentType::Claude => ".claude",
            AgentType::Kiro => ".kiro",
            AgentType::Iflow => ".iflow",
        }
    }

    pub fn home_config_dir(&self) -> &'static str {
        match self {
            AgentType::OpenCode => "~/.config/opencode",
            AgentType::Cursor => "~/.cursor",
            AgentType::Claude => "~/.claude",
            AgentType::Kiro => "~/.kiro",
            AgentType::Iflow => "~/.iflow",
        }
    }

    pub fn build_command(&self, model: Option<&str>, args: &str) -> String {
        match self {
            AgentType::OpenCode => {
                if let Some(model) = model {
                    format!("opencode run --model {} \"{}\"", model, args)
                } else {
                    format!("opencode run \"{}\"", args)
                }
            }
            AgentType::Cursor => {
                if let Some(model) = model {
                    format!("cursor-agent --model {} -f -p \"{}\"", model, args)
                } else {
                    format!("cursor-agent -f -p \"{}\"", args)
                }
            }
            AgentType::Claude => {
                if let Some(model) = model {
                    format!("claude --model {} --dangerously-skip-permissions -p \"{}\"", model, args)
                } else {
                    format!("claude --dangerously-skip-permissions -p \"{}\"", args)
                }
            }
            AgentType::Kiro => {
                if let Some(model) = model {
                    format!("kiro-cli chat -a --no-interactive --model {} \"{}\"", model, args)
                } else {
                    format!("kiro-cli chat -a --no-interactive \"{}\"", args)
                }
            }
            AgentType::Iflow => {
                if let Some(model) = model {
                    format!("iflow -y -p --model {} \"{}\"", model, args)
                } else {
                    format!("iflow -y -p \"{}\"", args)
                }
            }
        }
    }
}
