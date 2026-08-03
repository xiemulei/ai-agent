use crate::agent::ExecutionContext;
use crate::tools::ToolBox;
use async_openai::types::chat::{
    ChatCompletionMessageToolCalls, ChatCompletionRequestAssistantMessageArgs,
    ChatCompletionRequestSystemMessageArgs, ChatCompletionRequestToolMessageArgs,
    ChatCompletionRequestUserMessageArgs, CreateChatCompletionRequestArgs,
};

pub async fn chat_complete(
    model: &str,
    system: Option<&str>,
    prompt: &str,
    toolbox: &ToolBox,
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

    // 构建工具定义
    let tool_definitions = toolbox
        .values()
        .filter_map(|tool| match tool.definition() {
            Ok(definition) => Some(definition),
            Err(err) => {
                tracing::warn!(
                    "Skip tool {}, failed to get its definition: {err}",
                    tool.name()
                );
                None
            }
        })
        .collect::<Vec<_>>();

    const MAX_TOOL_CALLS: usize = 10;
    for _ in 0..MAX_TOOL_CALLS {
        // 构建包含工具定义的对话请求
        let request = CreateChatCompletionRequestArgs::default()
            .model(model)
            .messages(messages.clone())
            .tools(tool_definitions.clone())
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

        let context = ExecutionContext::new();
        // 判断LLM返回的消息中是否包含工具调用请求，如果包含，处理工具调用
        if let Some(tool_calls) = message.tool_calls {
            messages.push(
                ChatCompletionRequestAssistantMessageArgs::default()
                    .tool_calls(tool_calls.clone())
                    .build()?
                    .into(),
            );

            for tool_call in tool_calls {
                if let ChatCompletionMessageToolCalls::Function(function_call) = tool_call {
                    let function_name = &function_call.function.name;
                    let arguments = &function_call.function.arguments;

                    tracing::info!("Tool call: {function_name}({arguments})");

                    let tool_result = match toolbox.get(function_name) {
                        Some(tool) => match tool.execute(arguments, &context).await {
                            Ok(result) => {
                                tracing::info!("Tool result: {result}");
                                result
                            }
                            Err(err) => {
                                let msg = format!("Tool execution error: {err}");
                                tracing::error!("{msg}");
                                msg
                            }
                        },
                        None => {
                            let msg = format!("Tool execution error: {function_name}");
                            tracing::error!("{msg}");
                            msg
                        }
                    };

                    messages.push(
                        ChatCompletionRequestToolMessageArgs::default()
                            .tool_call_id(function_call.id)
                            .content(tool_result)
                            .build()?
                            .into(),
                    );
                }
            }
        } else {
            // 不需要调用工具，直接返回
            let content = message
                .content
                .ok_or_else(|| anyhow::anyhow!("No content in response"))?;

            return Ok(content);
        }
    }

    anyhow::bail!("Reached max tool-call iterations ({MAX_TOOL_CALLS})");
}
