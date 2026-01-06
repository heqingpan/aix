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
}
