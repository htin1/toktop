use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct AnthropicApiKeyResponse {
    #[serde(skip)]
    #[expect(unused)]
    pub id: String,
    pub name: String,
    #[serde(default)]
    #[expect(unused)]
    pub status: Option<String>,
    #[serde(default)]
    #[expect(unused)]
    pub created_at: Option<String>,
}

#[derive(Clone)]
pub struct DailyData {
    pub date: DateTime<Utc>,
    pub cost: f64,
    pub line_item: Option<String>,
}

#[derive(Clone)]
pub struct DailyUsageData {
    pub date: DateTime<Utc>,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub api_key_id: Option<String>,
    pub model: Option<String>,
    // Cache metrics (Anthropic only)
    pub cache_read_input_tokens: Option<u64>,
    pub uncached_input_tokens: Option<u64>,
    // Request count (OpenAI only)
    pub num_requests: Option<u64>,
}

#[derive(Deserialize)]
pub struct OpenAICostResponse {
    #[serde(default)]
    #[expect(unused)]
    pub object: Option<String>,
    pub data: Vec<OpenAIBucket<OpenAICostResult>>,
    #[serde(default)]
    pub has_more: bool,
    #[serde(default)]
    pub next_page: Option<String>,
}

#[derive(Deserialize)]
pub struct OpenAIBucket<T> {
    #[serde(default)]
    #[expect(unused)]
    pub object: Option<String>,
    pub start_time: i64,
    #[expect(unused)]
    pub end_time: i64,
    pub results: Vec<T>,
}

#[derive(Deserialize)]
pub struct OpenAICostResult {
    #[serde(default)]
    #[expect(unused)]
    pub object: Option<String>,
    pub amount: OpenAICostAmount,
    #[serde(default)]
    pub line_item: Option<String>,
    #[serde(default)]
    #[expect(unused)]
    pub project_id: Option<String>,
    #[serde(default)]
    #[expect(unused)]
    pub organization_id: Option<String>,
    #[serde(default)]
    #[expect(unused)]
    pub project_name: Option<String>,
    #[serde(default)]
    #[expect(unused)]
    pub organization_name: Option<String>,
}

#[derive(Deserialize)]
pub struct OpenAICostAmount {
    value: serde_json::Value,
    #[serde(default)]
    #[expect(unused)]
    pub currency: Option<String>,
}

impl OpenAICostAmount {
    pub fn value(&self) -> f64 {
        match &self.value {
            serde_json::Value::Number(n) => n.as_f64().unwrap_or(0.0),
            serde_json::Value::String(s) => s.parse().unwrap_or(0.0),
            _ => 0.0,
        }
    }
}

#[derive(Deserialize)]
pub struct AnthropicCostResponse {
    pub data: Vec<AnthropicCostBucket>,
    #[serde(default)]
    pub has_more: bool,
    #[serde(default)]
    pub next_page: Option<String>,
}

#[derive(Deserialize)]
pub struct AnthropicCostBucket {
    pub starting_at: String,
    pub results: Vec<AnthropicCostResult>,
}

#[derive(Deserialize)]
pub struct AnthropicCostResult {
    #[serde(skip)]
    #[expect(unused)]
    pub currency: String,
    pub amount: String,
    #[serde(default)]
    #[expect(unused)]
    pub workspace_id: Option<String>,
    #[serde(default)]
    #[expect(unused)]
    pub description: Option<String>,
    #[serde(default)]
    #[expect(unused)]
    pub cost_type: Option<String>,
    #[serde(default)]
    #[expect(unused)]
    pub context_window: Option<String>,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    #[expect(unused)]
    pub service_tier: Option<String>,
    #[serde(default)]
    #[expect(unused)]
    pub token_type: Option<String>,
}

#[derive(Deserialize)]
pub struct AnthropicUsageResponse {
    pub data: Vec<AnthropicUsageTimeBucket>,
    #[serde(default)]
    pub has_more: bool,
    #[serde(default)]
    pub next_page: Option<String>,
}

#[derive(Deserialize)]
pub struct AnthropicUsageTimeBucket {
    pub starting_at: String,
    #[serde(skip)]
    #[expect(unused)]
    pub ending_at: String,
    pub results: Vec<AnthropicUsageItem>,
}

#[derive(Deserialize)]
pub struct AnthropicUsageItem {
    pub uncached_input_tokens: u64,
    pub cache_creation: CacheCreation,
    pub cache_read_input_tokens: u64,
    pub output_tokens: u64,
    #[serde(default)]
    #[expect(unused)]
    pub server_tool_use: ServerToolUse,
    #[serde(default)]
    pub api_key_id: Option<String>,
    #[serde(default)]
    #[expect(unused)]
    pub workspace_id: Option<String>,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    #[expect(unused)]
    pub service_tier: Option<String>,
    #[serde(default)]
    #[expect(unused)]
    pub context_window: Option<String>,
}

#[derive(Deserialize)]
pub struct CacheCreation {
    pub ephemeral_1h_input_tokens: u64,
    pub ephemeral_5m_input_tokens: u64,
}

#[derive(Deserialize, Default)]
pub struct ServerToolUse {
    #[serde(default)]
    #[expect(unused)]
    pub web_search_requests: u64,
}

#[derive(Deserialize)]
pub struct OpenAIUsageResponse {
    #[serde(default)]
    #[expect(unused)]
    pub object: Option<String>,
    pub data: Vec<OpenAIUsageBucket>,
    #[serde(default)]
    pub has_more: bool,
    #[serde(default)]
    pub next_page: Option<String>,
}

#[derive(Deserialize)]
pub struct OpenAIUsageBucket {
    #[serde(default)]
    #[expect(unused)]
    pub object: Option<String>,
    pub start_time: i64,
    #[serde(skip)]
    #[expect(unused)]
    pub end_time: i64,
    pub results: Vec<OpenAIUsageResult>,
}

#[derive(Deserialize)]
pub struct OpenAIUsageResult {
    #[serde(default)]
    #[expect(unused)]
    pub object: Option<String>,
    #[serde(default)]
    pub model: Option<String>,
    // For completions
    #[serde(default)]
    pub input_tokens: u64,
    #[serde(default)]
    pub output_tokens: u64,
    #[serde(default)]
    #[expect(unused)]
    pub input_cached_tokens: u64,
    #[serde(default)]
    #[expect(unused)]
    pub input_audio_tokens: u64,
    #[serde(default)]
    #[expect(unused)]
    pub output_audio_tokens: u64,
    #[serde(default)]
    pub num_model_requests: u64,
    // For embeddings (uses input_tokens above)
    // For images
    #[serde(default)]
    #[expect(unused)]
    pub images: u64,
    #[serde(default)]
    #[expect(unused)]
    pub project_id: Option<String>,
    #[serde(default)]
    #[expect(unused)]
    pub user_id: Option<String>,
    #[serde(default)]
    pub api_key_id: Option<String>,
}

#[derive(Deserialize)]
pub struct OpenAIProjectsResponse {
    #[serde(default)]
    #[expect(unused)]
    pub object: Option<String>,
    pub data: Vec<OpenAIProject>,
    #[serde(default)]
    #[expect(unused)]
    pub first_id: Option<String>,
    #[serde(default)]
    pub last_id: Option<String>,
    #[serde(default)]
    pub has_more: bool,
}

#[derive(Deserialize)]
pub struct OpenAIProject {
    pub id: String,
    #[serde(default)]
    #[expect(unused)]
    pub object: Option<String>,
    #[serde(skip)]
    #[expect(unused)]
    pub name: String,
    #[serde(default)]
    #[expect(unused)]
    pub created_at: Option<i64>,
    #[serde(default)]
    #[expect(unused)]
    pub archived_at: Option<i64>,
    #[serde(default)]
    #[expect(unused)]
    pub status: Option<String>,
}

#[derive(Deserialize)]
pub struct OpenAIProjectApiKey {
    pub id: String,
    #[serde(default)]
    #[expect(unused)]
    pub object: Option<String>,
    #[serde(default)]
    #[expect(unused)]
    pub redacted_value: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    #[expect(unused)]
    pub created_at: Option<i64>,
    #[serde(default)]
    #[expect(unused)]
    pub last_used_at: Option<i64>,
    #[serde(default)]
    #[expect(unused)]
    pub owner: Option<OpenAIProjectApiKeyOwner>,
}

#[derive(Deserialize)]
pub struct OpenAIProjectApiKeyOwner {
    #[serde(default)]
    #[expect(unused)]
    pub r#type: Option<String>,
    #[serde(default)]
    #[expect(unused)]
    pub user: Option<OpenAIProjectApiKeyOwnerUser>,
}

#[derive(Deserialize)]
pub struct OpenAIProjectApiKeyOwnerUser {
    #[serde(default)]
    #[expect(unused)]
    pub object: Option<String>,
    #[serde(default)]
    #[expect(unused)]
    pub id: Option<String>,
    #[serde(default)]
    #[expect(unused)]
    pub name: Option<String>,
    #[serde(default)]
    #[expect(unused)]
    pub email: Option<String>,
    #[serde(default)]
    #[expect(unused)]
    pub role: Option<String>,
    #[serde(default)]
    #[expect(unused)]
    pub added_at: Option<i64>,
}

#[derive(Deserialize)]
pub struct OpenAIProjectApiKeysResponse {
    #[serde(default)]
    #[expect(unused)]
    pub object: Option<String>,
    pub data: Vec<OpenAIProjectApiKey>,
    #[serde(default)]
    #[expect(unused)]
    pub first_id: Option<String>,
    #[serde(default)]
    pub last_id: Option<String>,
    #[serde(default)]
    pub has_more: bool,
}

#[derive(Serialize)]
pub struct OpenRouterAnalyticsRequest {
    pub dimensions: Vec<String>,
    pub granularity: String,
    pub limit: u64,
    pub metrics: Vec<String>,
    #[serde(rename = "time_range")]
    pub time_range: OpenRouterTimeRange,
}

#[derive(Serialize)]
pub struct OpenRouterTimeRange {
    pub start: String,
    pub end: String,
}

#[derive(Deserialize)]
pub struct OpenRouterAnalyticsResponse {
    pub data: OpenRouterAnalyticsData,
}

#[derive(Deserialize)]
pub struct OpenRouterAnalyticsData {
    #[serde(rename = "data")]
    pub rows: Vec<OpenRouterAnalyticsRow>,
}

#[derive(Deserialize)]
pub struct OpenRouterAnalyticsRow {
    #[serde(rename = "date__day")]
    pub date: String,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub api_key_id: Option<String>,
    #[serde(default)]
    pub total_usage: f64,
    #[serde(default, deserialize_with = "de_u64_flexible")]
    pub tokens_prompt: u64,
    #[serde(default, deserialize_with = "de_u64_flexible")]
    pub tokens_completion: u64,
    #[serde(default, deserialize_with = "de_u64_flexible")]
    pub reasoning_tokens: u64,
    #[serde(default, deserialize_with = "de_u64_flexible")]
    pub request_count: u64,
}

fn de_u64_flexible<'de, D>(deserializer: D) -> Result<u64, D::Error>
where
    D: serde::Deserializer<'de>,
{
    struct U64Visitor;
    impl<'de> serde::de::Visitor<'de> for U64Visitor {
        type Value = u64;
        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            f.write_str("a u64 as JSON number or string")
        }
        fn visit_u64<E: serde::de::Error>(self, v: u64) -> Result<u64, E> {
            Ok(v)
        }
        fn visit_i64<E: serde::de::Error>(self, v: i64) -> Result<u64, E> {
            Ok(v.max(0) as u64)
        }
        fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<u64, E> {
            v.parse::<u64>().map_err(serde::de::Error::custom)
        }
    }
    deserializer.deserialize_any(U64Visitor)
}
