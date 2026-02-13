//! Web search tool implementation

use super::tool::*;
use async_trait::async_trait;
use serde_json::{json, Value};
use anyhow::{Result, Context};
use reqwest::Client;

/// Web search tool using Brave Search API
pub struct WebSearchTool {
    api_key: String,
    client: Client,
}

impl WebSearchTool {
    pub fn new(api_key: String) -> Self {
        Self {
            api_key,
            client: Client::new(),
        }
    }
}

#[async_trait]
impl Tool for WebSearchTool {
    fn name(&self) -> &str {
        "web_search"
    }
    
    fn description(&self) -> &str {
        "Search the web for information. Returns relevant search results with titles, URLs, and snippets."
    }
    
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "query": {
                    "type": "string",
                    "description": "The search query"
                },
                "count": {
                    "type": "integer",
                    "description": "Number of results to return (default: 5)",
                    "default": 5
                }
            },
            "required": ["query"]
        })
    }
    
    async fn execute(&self, args: Value, _ctx: &ToolContext) -> Result<String> {
        let query = args.get("query")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing 'query' parameter"))?;
        
        let count = args.get("count")
            .and_then(|v| v.as_u64())
            .unwrap_or(5) as usize;
        
        if self.api_key.is_empty() {
            return Ok(format!(
                "Web search not configured. Please set up Brave Search API key.\n\
                You can manually search at: https://search.brave.com/search?q={}",
                urlencoding::encode(query)
            ));
        }
        
        let url = format!(
            "https://api.search.brave.com/res/v1/web/search?q={}&count={}",
            urlencoding::encode(query),
            count
        );
        
        let response = self.client
            .get(&url)
            .header("Accept", "application/json")
            .header("X-Subscription-Token", &self.api_key)
            .send()
            .await
            .context("Failed to send search request")?;
        
        if !response.status().is_success() {
            let status = response.status();
            return Ok(format!("Search API error: {}", status));
        }
        
        let body: Value = response.json().await
            .context("Failed to parse search response")?;
        
        // Parse results
        let results = body.get("web")
            .and_then(|w| w.get("results"))
            .and_then(|r| r.as_array())
            .map(|arr| arr.as_slice())
            .unwrap_or(&[]);
        
        if results.is_empty() {
            return Ok(format!("No results found for: {}", query));
        }
        
        let mut output = format!("Search results for '{}':\n\n", query);
        
        for (i, result) in results.iter().take(count).enumerate() {
            let title = result.get("title")
                .and_then(|t| t.as_str())
                .unwrap_or("No title");
            let url = result.get("url")
                .and_then(|u| u.as_str())
                .unwrap_or("");
            let description = result.get("description")
                .and_then(|d| d.as_str())
                .unwrap_or("");
            
            output.push_str(&format!("{}. {}\n", i + 1, title));
            output.push_str(&format!("   URL: {}\n", url));
            output.push_str(&format!("   {}\n\n", description));
        }
        
        Ok(output)
    }
}
