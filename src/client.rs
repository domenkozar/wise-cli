use anyhow::{Context, Result};
use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION};
use serde::de::DeserializeOwned;

pub struct WiseClient {
    http: reqwest::Client,
    base_url: String,
}

impl WiseClient {
    pub fn new(token: &str, sandbox: bool) -> Result<Self> {
        let mut headers = HeaderMap::new();
        headers.insert(
            AUTHORIZATION,
            HeaderValue::from_str(&format!("Bearer {token}"))
                .context("Invalid API token (contains non-ASCII characters?)")?,
        );

        let http = reqwest::Client::builder()
            .default_headers(headers)
            .build()
            .context("Failed to build HTTP client")?;

        let base_url = if sandbox {
            "https://api.sandbox.transferwise.tech".to_string()
        } else {
            "https://api.wise.com".to_string()
        };

        Ok(Self { http, base_url })
    }

    async fn send_request(&self, request: reqwest::RequestBuilder) -> Result<reqwest::Response> {
        let resp = request.send().await.context("HTTP request failed")?;
        let status = resp.status();
        if !status.is_success() {
            let ott = resp
                .headers()
                .get("x-2fa-approval")
                .and_then(|v| v.to_str().ok())
                .map(|s| s.to_string());
            let body = resp.text().await.unwrap_or_default();
            if let Some(token) = ott {
                anyhow::bail!("SCA required (x-2fa-approval: {token}). {status}: {body}");
            }
            anyhow::bail!("{status}: {body}");
        }
        Ok(resp)
    }

    pub async fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        let url = format!("{}{}", self.base_url, path);
        let resp = self.send_request(self.http.get(&url)).await?;
        resp.json().await.context("Failed to parse response")
    }

    pub async fn get_text(&self, path: &str) -> Result<String> {
        let url = format!("{}{}", self.base_url, path);
        let resp = self.send_request(self.http.get(&url)).await?;
        resp.text().await.context("Failed to read response body")
    }

    pub async fn get_bytes(&self, path: &str) -> Result<Vec<u8>> {
        let url = format!("{}{}", self.base_url, path);
        let resp = self.send_request(self.http.get(&url)).await?;
        Ok(resp.bytes().await.context("Failed to read response")?.to_vec())
    }

    pub async fn post<T: DeserializeOwned>(
        &self,
        path: &str,
        body: &impl serde::Serialize,
    ) -> Result<T> {
        let url = format!("{}{}", self.base_url, path);
        let resp = self.send_request(self.http.post(&url).json(body)).await?;
        resp.json().await.context("Failed to parse response")
    }
}
