use crate::tools::calculator::definition::calculator_tool_definition;
use async_openai::types::chat::ChatCompletionTools;

pub mod calculator;

pub fn tools() -> Vec<ChatCompletionTools> {
    vec![calculator_tool_definition()]
}
