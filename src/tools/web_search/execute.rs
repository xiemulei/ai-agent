use anyhow::Context;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, JsonSchema)]
pub struct WebSearchArgs {
    pub query: String,

    #[schemars(range(min = 0, max = 20))]
    #[serde(default = "default_max_results")]
    pub max_results: usize,

    #[serde(default = "default_topic")]
    pub topic: String,

    #[serde(default)]
    pub time_range: Option<String>,
}

fn default_max_results() -> usize {
    2
}

fn default_topic() -> String {
    "general".to_string()
}

#[derive(Serialize, Debug)]
struct TavilyRequest<'a> {
    api_key: &'a str,
    query: &'a str,
    max_results: usize,
    topic: &'a str,

    #[serde(skip_serializing_if = "Option::is_none")]
    time_range: Option<&'a str>,

    search_depth: &'a str,
    include_answers: bool,
}

#[derive(Deserialize, Debug, Clone, Serialize)]
pub struct SearchResult {
    pub title: String,
    pub url: String,
    pub content: String,
    // pub score: Option<f64>,
}

#[derive(Deserialize, Debug)]
struct TavilyResponse {
    results: Vec<SearchResult>,
    answer: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct WebSearchOutput {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub answer: Option<String>,

    pub results: Vec<SearchResult>,
}

pub async fn web_search(args: WebSearchArgs) -> anyhow::Result<WebSearchOutput> {
    let api_key = std::env::var("TAVILY_API_KEY").context("Missing TAVILY_API_KEY env variable")?;

    let body = TavilyRequest {
        api_key: &api_key,
        query: &args.query,
        max_results: args.max_results,
        topic: &args.topic,
        time_range: args.time_range.as_deref(),
        search_depth: "advanced",
        include_answers: true,
    };

    let resp = reqwest::Client::new()
        .post("https://api.tavily.com/search")
        .json(&body)
        .send()
        .await
        .context("Failed to send Tavily request")?;

    if !resp.status().is_success() {
        anyhow::bail!("Tavily returned an error: {}", resp.status())
    }

    let response: TavilyResponse = resp
        .json()
        .await
        .context("Failed to parse Tavily response")?;
    Ok(WebSearchOutput {
        answer: response.answer,
        results: response.results,
    })
}
