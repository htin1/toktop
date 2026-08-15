use crate::models::{
    OpenRouterAnalyticsRequest, OpenRouterAnalyticsResponse, OpenRouterAnalyticsRow,
    OpenRouterTimeRange,
};
use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use reqwest::Client;

#[derive(Clone)]
pub struct OpenRouterClient {
    client: Client,
    api_key: String,
    base_url: String,
}

impl OpenRouterClient {
    pub fn new(api_key: String) -> Self {
        Self {
            client: Client::new(),
            api_key,
            base_url: "https://openrouter.ai/api/v1".to_string(),
        }
    }

    /// Fetch per-day analytics from the realtime analytics backend behind the
    /// OpenRouter UI. Grouped by model and API key; includes today's partial
    /// day. Each row carries USD cost, token counts, and request count.
    pub async fn fetch_analytics(
        &self,
        start_time: DateTime<Utc>,
    ) -> Result<Vec<OpenRouterAnalyticsRow>> {
        let request = OpenRouterAnalyticsRequest {
            dimensions: vec!["model".to_string(), "api_key_id".to_string()],
            granularity: "day".to_string(),
            limit: 10000,
            metrics: vec![
                "total_usage".to_string(),
                "tokens_prompt".to_string(),
                "tokens_completion".to_string(),
                "reasoning_tokens".to_string(),
                "request_count".to_string(),
            ],
            time_range: OpenRouterTimeRange {
                start: start_time.format("%Y-%m-%dT00:00:00Z").to_string(),
                end: Utc::now().format("%Y-%m-%dT23:59:59Z").to_string(),
            },
        };

        let response = self
            .client
            .post(format!("{}/analytics/query", self.base_url))
            .header("Authorization", format!("Bearer {}", self.api_key))
            .json(&request)
            .send()
            .await
            .context("Failed to fetch OpenRouter analytics")?;

        let status = response.status();
        let text = response.text().await.context("Failed to read response")?;

        if !status.is_success() {
            return Err(anyhow::anyhow!("API error: {} - {}", status, text));
        }

        let resp: OpenRouterAnalyticsResponse = serde_json::from_str(&text).context(format!(
            "Failed to parse analytics response: {}",
            text.chars().take(200).collect::<String>()
        ))?;

        Ok(resp.data.rows)
    }
}
