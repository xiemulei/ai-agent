use crate::tools::calculator::r#impl::CalculatorTool;
use crate::tools::mcp::client::McpClient;
use crate::tools::mcp::tool::McpTool;
use crate::tools::tool::Tool;
use crate::tools::web_search::r#impl::WebSearchTool;
use std::collections::HashMap;
use std::sync::Arc;

pub mod calculator;
pub mod mcp;
pub mod tool;
pub mod web_search;

pub type ToolBox = HashMap<String, Box<dyn Tool>>;

pub async fn build_toolbox() -> anyhow::Result<ToolBox> {
    let mut tools: Vec<Box<dyn Tool>> = vec![Box::new(CalculatorTool), Box::new(WebSearchTool)];

    let mcp_client = Arc::new(McpClient::connect().await?);
    for tool in mcp_client.list_tools().await? {
        tools.push(Box::new(McpTool::new(mcp_client.clone(), tool)));
    }
    Ok(tools
        .into_iter()
        .map(|t| (t.name().to_string(), t))
        .collect())
}
