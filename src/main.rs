use ai_agent::llm::structured::chat_complete_structured;
use anyhow::Ok;
use tracing::Level;
use tracing_subscriber::FmtSubscriber;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv()?;

    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::INFO)
        .finish();
    tracing::subscriber::set_global_default(subscriber)?;

    let plan = chat_complete_structured(
        Some("你是一个全能助手"),
        "我要去看美加墨世界杯，如何安排？",
    )
    .await?;
    println!("Response: {plan:#?}");

    Ok(())
}
