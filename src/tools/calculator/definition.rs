use async_openai::types::chat::{ChatCompletionTool, ChatCompletionTools, FunctionObjectArgs};
use serde_json::json;

pub fn calculator_tool_definition() -> ChatCompletionTools {
    ChatCompletionTools::Function(ChatCompletionTool {
        function: FunctionObjectArgs::default()
            .name("calculator")
            .description("进行基本的数学运算")
            .parameters(json!({
                "type": "object",
                "properties": {
                    "operator": {
                        "type": "string",
                        "description": "Arithmetic operation to perform",
                        "enum": ["add", "sub", "mul", "div"]
                    },
                    "first_number": {
                        "type": "number",
                        "description": "First number for the calculation"
                    },
                    "second_number": {
                        "type": "number",
                        "description": "Second number for the calculation"
                    }
                },
                "required": ["operator", "first_number", "second_number"]
            }))
            .build()
            .expect("Failed to build calculator tool definition"),
    })
}
