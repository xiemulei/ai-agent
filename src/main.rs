use anyhow::Ok;
use tracing::Level;
use tracing_subscriber::FmtSubscriber;

use crate::llm::chat_complete;

mod llm;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv()?;

    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::INFO)
        .finish();
    tracing::subscriber::set_global_default(subscriber)?;

    let content = chat_complete(
        "glm-5.2",
        Some("你是一个全能助手"),
        "1988年中国国内足球冠军是谁？",
    )
    .await?;
    println!("Response: {content}");

    Ok(())
}
