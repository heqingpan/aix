use crate::agent::AgentType;

pub struct ExecuteRequest {
    pub agent_type: AgentType,
    pub model: Option<String>,
    pub final_args: String,
    pub dry_run: bool,
}
