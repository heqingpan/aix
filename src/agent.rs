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

    pub fn build_command_prefix(&self, model: Option<&str>) -> String {
        match self {
            AgentType::OpenCode => {
                if let Some(model) = model {
                    format!("opencode run --model {}", model)
                } else {
                    "opencode run".to_string()
                }
            }
            AgentType::Cursor => {
                if let Some(model) = model {
                    format!("cursor-agent --model {} -f -p", model)
                } else {
                    "cursor-agent -f -p".to_string()
                }
            }
            AgentType::Claude => {
                if let Some(model) = model {
                    format!("claude --model {} --dangerously-skip-permissions -p", model)
                } else {
                    "claude --dangerously-skip-permissions -p".to_string()
                }
            }
            AgentType::Kiro => {
                if let Some(model) = model {
                    format!("kiro-cli chat -a --no-interactive --model {}", model)
                } else {
                    "kiro-cli chat -a --no-interactive".to_string()
                }
            }
            AgentType::Iflow => {
                if let Some(model) = model {
                    format!("iflow -y -p --model {}", model)
                } else {
                    "iflow -y -p".to_string()
                }
            }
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
                    format!(
                        "claude --model {} --dangerously-skip-permissions -p \"{}\"",
                        model, args
                    )
                } else {
                    format!("claude --dangerously-skip-permissions -p \"{}\"", args)
                }
            }
            AgentType::Kiro => {
                if let Some(model) = model {
                    format!(
                        "kiro-cli chat -a --no-interactive --model {} \"{}\"",
                        model, args
                    )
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_command_dir_opencode() {
        assert_eq!(AgentType::OpenCode.command_dir(), "command");
    }

    #[test]
    fn test_command_dir_cursor() {
        assert_eq!(AgentType::Cursor.command_dir(), "commands");
    }

    #[test]
    fn test_command_dir_claude() {
        assert_eq!(AgentType::Claude.command_dir(), "commands");
    }

    #[test]
    fn test_command_dir_kiro() {
        assert_eq!(AgentType::Kiro.command_dir(), "commands");
    }

    #[test]
    fn test_command_dir_iflow() {
        assert_eq!(AgentType::Iflow.command_dir(), "commands");
    }

    #[test]
    fn test_local_config_dir() {
        assert_eq!(AgentType::OpenCode.local_config_dir(), ".opencode");
        assert_eq!(AgentType::Cursor.local_config_dir(), ".cursor");
        assert_eq!(AgentType::Claude.local_config_dir(), ".claude");
        assert_eq!(AgentType::Kiro.local_config_dir(), ".kiro");
        assert_eq!(AgentType::Iflow.local_config_dir(), ".iflow");
    }

    #[test]
    fn test_home_config_dir() {
        assert_eq!(AgentType::OpenCode.home_config_dir(), "~/.config/opencode");
        assert_eq!(AgentType::Cursor.home_config_dir(), "~/.cursor");
        assert_eq!(AgentType::Claude.home_config_dir(), "~/.claude");
        assert_eq!(AgentType::Kiro.home_config_dir(), "~/.kiro");
        assert_eq!(AgentType::Iflow.home_config_dir(), "~/.iflow");
    }

    #[test]
    fn test_display_opencode() {
        assert_eq!(AgentType::OpenCode.to_string(), "opencode");
    }

    #[test]
    fn test_display_cursor() {
        assert_eq!(AgentType::Cursor.to_string(), "cursor");
    }

    #[test]
    fn test_display_claude() {
        assert_eq!(AgentType::Claude.to_string(), "claude");
    }

    #[test]
    fn test_display_kiro() {
        assert_eq!(AgentType::Kiro.to_string(), "kiro");
    }

    #[test]
    fn test_display_iflow() {
        assert_eq!(AgentType::Iflow.to_string(), "iflow");
    }
}
