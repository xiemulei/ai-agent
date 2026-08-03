use crate::agent::ExecutionContext;
use crate::tools::mcp::client::McpClient;
use crate::tools::tool::Tool;
use serde_json::Value;
use std::sync::Arc;

/// 把一个 MCP 工具包装成 Agent 认识的 Tool Trait
/// 一个 McpTool 对应 MCP Server 的 list_tools() 里的一条工具信息
/// execute 的时候再转发给 McpClient::call_tool
/// 对 Agent loop 来说，它跟 calculator / web_Search 没有任何区别
pub struct McpTool {
    client: Arc<McpClient>,
    name: String,
    description: String,
    parameters: Value,
}

impl McpTool {
    /// 从 rmcp 的 Tool 转换成我们自己的 McpTool
    /// name / description 转成 owned String，是因为 Tool Trait 要求
    /// name(&str) -> &str 返回的引用要跟 self 的生命周期绑在一起
    /// 不能直接借用 rmcp::model::Tool 里的 'static 的 Cow<str>
    pub fn new(client: Arc<McpClient>, tool: rmcp::model::Tool) -> Self {
        let parameters = Value::Object((*tool.input_schema).clone());

        Self {
            client,
            name: tool.name.to_string(),
            description: tool.description.map(|d| d.to_string()).unwrap_or_default(),
            parameters,
        }
    }
}

#[async_trait::async_trait]
impl Tool for McpTool {
    fn name(&self) -> &str {
        &self.name
    }

    fn description(&self) -> &str {
        &self.description
    }

    fn parameters(&self) -> Value {
        self.parameters.clone()
    }

    async fn execute(
        &self,
        args_json: &str,
        _context: &ExecutionContext,
    ) -> anyhow::Result<String> {
        let args: Value = serde_json::from_str(args_json)?;
        self.client.call_tool(&self.name, args).await
    }
}
