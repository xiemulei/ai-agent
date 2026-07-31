use crate::tools::calculator::r#impl::CalculatorTool;
use crate::tools::tool::Tool;
use crate::tools::web_search::r#impl::WebSearchTool;
use std::collections::HashMap;

pub mod calculator;
pub mod tool;
pub mod web_search;

pub type ToolBox = HashMap<String, Box<dyn Tool>>;

pub fn build_toolbox() -> ToolBox {
    let tools: Vec<Box<dyn Tool>> = vec![Box::new(CalculatorTool), Box::new(WebSearchTool)];
    tools
        .into_iter()
        .map(|t| (t.name().to_string(), t))
        .collect()
}
