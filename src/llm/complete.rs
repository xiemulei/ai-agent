use crate::tools::calculator::execute::{CalculatorArgs, calculator};
use crate::tools::web_search::execute::{WebSearchArgs, web_search};
use async_openai::types::chat::{
    ChatCompletionMessageToolCalls, ChatCompletionRequestAssistantMessageArgs,
    ChatCompletionRequestSystemMessageArgs, ChatCompletionRequestToolMessageArgs,
    ChatCompletionRequestUserMessageArgs, ChatCompletionTools, CreateChatCompletionRequestArgs,
};

pub async fn chat_complete(
    model: &str,
    system: Option<&str>,
    prompt: &str,
    tools: Vec<ChatCompletionTools>,
) -> anyhow::Result<String> {
    let client = async_openai::Client::new();
    let mut messages = vec![];

    if let Some(system) = system {
        messages.push(
            ChatCompletionRequestSystemMessageArgs::default()
                .content(system)
                .build()?
                .into(),
        );
    }

    messages.push(
        ChatCompletionRequestUserMessageArgs::default()
            .content(prompt)
            .build()?
            .into(),
    );

    // 构建包含工具定义的对话请求
    let request = CreateChatCompletionRequestArgs::default()
        .model(model)
        .messages(messages.clone())
        .tools(tools.clone())
        .max_tokens(crate::constant::MAX_TOKENS)
        .build()?;
    let response = client.chat().create(request).await?;

    tracing::info!("Response: {:#?}", response);

    let message = response
        .choices
        .into_iter()
        .next()
        .ok_or_else(|| anyhow::anyhow!("No content in response"))?
        .message;

    // 判断LLM返回的消息中是否包含工具调用请求，如果包含，处理工具调用
    if let Some(tool_calls) = message.tool_calls {
        messages.push(
            ChatCompletionRequestAssistantMessageArgs::default()
                .tool_calls(tool_calls.clone())
                .build()?
                .into(),
        );

        for tool_call in tool_calls {
            match tool_call {
                ChatCompletionMessageToolCalls::Function(function_call) => {
                    let function_name = function_call.function.name;
                    let arguments = function_call.function.arguments;

                    tracing::info!("Function: {function_name}");
                    tracing::info!("Arguments: {arguments}");

                    if function_name == "calculator" {
                        let args: CalculatorArgs = serde_json::from_str(&arguments)?;
                        let result =
                            calculator(&args.operator, args.first_number, args.second_number);
                        let tool_result = match result {
                            Ok(cal_result) => cal_result.to_string(),
                            Err(error) => error,
                        };
                        tracing::info!("Calculator result: {tool_result}");
                        messages.push(
                            ChatCompletionRequestToolMessageArgs::default()
                                .tool_call_id(function_call.id.clone())
                                .content(tool_result)
                                .build()?
                                .into(),
                        )
                    } else if function_name == "web_search" {
                        let args: WebSearchArgs = serde_json::from_str(&arguments)?;
                        let result = web_search(args).await;
                        let tool_result = match result {
                            Ok(search_result) => serde_json::to_string(&search_result)?,
                            Err(error) => error.to_string(),
                        };
                        tracing::info!("WebSearch result: {tool_result}");
                        messages.push(
                            ChatCompletionRequestToolMessageArgs::default()
                                .tool_call_id(function_call.id.clone())
                                .content(tool_result)
                                .build()?
                                .into(),
                        )
                    } else {
                        let tool_result = format!("Unknown tool: {function_name}");
                        tracing::warn!("{tool_result}");
                        messages.push(
                            ChatCompletionRequestToolMessageArgs::default()
                                .tool_call_id(function_call.id.clone())
                                .content(tool_result)
                                .build()?
                                .into(),
                        )
                    }
                }
                _ => {
                    tracing::warn!("Unsupported tool call type");
                }
            }
        }

        let request = CreateChatCompletionRequestArgs::default()
            .model(model)
            .messages(messages.clone())
            .tools(tools.clone())
            .max_tokens(crate::constant::MAX_TOKENS)
            .build()?;

        let response = client.chat().create(request).await?;
        tracing::info!("Response: {:#?}", response);
        let content = response
            .choices
            .into_iter()
            .next()
            .and_then(|c| c.message.content)
            .ok_or_else(|| anyhow::anyhow!("No content in response"))?;

        return Ok(content);
    }

    // 不需要调用工具，直接返回
    let content = message
        .content
        .ok_or_else(|| anyhow::anyhow!("No content in response"))?;

    Ok(content)
}
