#[derive(Debug, Clone)]
pub struct TemplateLoadResult {
    pub content: String,
    pub path: String,
}

#[derive(Debug, Clone)]
pub struct ParsedTemplate {
    pub metadata: Option<serde_yaml::Value>,
    pub content: String,
}
