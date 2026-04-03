#[derive(Clone, Copy, Debug)]
pub struct ToolMeta {
    pub id: &'static str,
    pub timeout_ms: u64,
    pub max_in_bytes: usize,
    pub max_out_bytes: usize,
    pub requires_approval: bool,
    pub idempotent: bool,
}

pub struct ToolCall {
    pub call_id: u64,
    pub tool_id: &'static str,
    pub input: Vec<u8>,
    pub idempotency_key: Option<u64>,
}

pub struct ToolResult {
    pub output: Result<Vec<u8>, String>,
    pub artifacts: Vec<String>,
    pub wall_ms: u64,
}

#[derive(Clone, Copy, Debug)]
pub struct AgentTool {
    pub meta_data: ToolMeta,
}

pub trait Tool: Send {
    fn metadata(&self) -> &ToolMeta;
    fn call(&mut self, input: &[u8]) -> Result<Vec<u8>, ToolError>;
}

pub enum ToolError {}

impl Tool for AgentTool {
    fn metadata(&self) -> &ToolMeta {
        &self.meta_data
    }

    fn call(&mut self, input: &[u8]) -> Result<Vec<u8>, ToolError> {
        todo!()
    }
}
