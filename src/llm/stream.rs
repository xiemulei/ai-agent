use async_openai::types::chat::{
    ChatCompletionRequestSystemMessageArgs, ChatCompletionRequestUserMessageArgs,
    CreateChatCompletionRequestArgs,
};
use async_stream::stream;
use backon::{ExponentialBuilder, Retryable};
use futures::{Stream, StreamExt};

fn chat_stream(
    model: &str,
    system: Option<&str>,
    prompt: &str,
) -> impl Stream<Item = anyhow::Result<String>> {
    stream! {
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

        let request = CreateChatCompletionRequestArgs::default()
            .model(model)
            .messages(messages)
            .max_tokens(crate::constant::MAX_TOKENS)
            .build()?;
        let mut stream = client.chat().create_stream(request).await?;

        while let Some(response_result) = stream.next().await {
            match response_result {
                Ok(chunk) => {
                    if let Some(choice) = chunk.choices.first()
                        && let Some(next_text) = &choice.delta.content
                    {
                        yield Ok(next_text.clone());
                    }
                }
                Err(err) => yield Err(err.into()),
            }
        }
    }
}

pub async fn chat_stream_with_retry(
    model: &str,
    system: Option<&str>,
    prompt: &str,
) -> anyhow::Result<String> {
    let op = || async {
        let s = chat_stream(model, system, prompt);

        futures::pin_mut!(s);
        let mut output = String::new();
        while let Some(msg) = s.next().await {
            match msg {
                Ok(text) => {
                    output.push_str(&text);
                    tracing::info!("{}", &text);
                }
                Err(err) => {
                    tracing::error!("Error while streaming: {}", err);
                    return Err(err);
                }
            }
        }

        Ok(output)
    };

    op.retry(ExponentialBuilder::default().with_max_times(3))
        .await
}
