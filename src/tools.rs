use crate::tools::calculator::definition::calculator_tool_definition;
use crate::tools::web_search::definition::web_search_tool_definition;
use async_openai::types::chat::ChatCompletionTools;

pub mod calculator;
pub mod web_search;

pub fn tools() -> Vec<ChatCompletionTools> {
    vec![calculator_tool_definition(), web_search_tool_definition()]
}
