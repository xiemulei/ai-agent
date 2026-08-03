use crate::agent::ExecutionContext;
use crate::tools::tool::Tool;
use crate::tools::web_search::execute::{WebSearchArgs, web_search};
use schemars::schema_for;
use serde_json::Value;

pub struct WebSearchTool;

#[async_trait::async_trait]
impl Tool for WebSearchTool {
    fn name(&self) -> &str {
        "web_search"
    }

    fn description(&self) -> &str {
        "Search the web for current information on a given query"
    }

    fn parameters(&self) -> Value {
        serde_json::to_value(schema_for!(WebSearchArgs))
            .expect("Failed to serialize WebSearchArgs schema")
    }

    async fn execute(
        &self,
        args_json: &str,
        _context: &ExecutionContext,
    ) -> anyhow::Result<String> {
        let args = serde_json::from_str::<WebSearchArgs>(args_json)?;
        match web_search(args).await {
            Ok(output) => Ok(serde_json::to_string(&output)?),
            Err(err) => Ok(format!("Error: {}", err)),
        }
    }
}
