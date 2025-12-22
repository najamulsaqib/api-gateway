#![allow(unused)]
use crate::errors::AppError;
use bytes::Bytes;
use reqwest::{
    Client, Method, StatusCode,
    header::{HeaderMap as ReqwestHeaderMap, HeaderName, HeaderValue},
};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::error::Error;

// Helper function to parse headers from HeaderMap using string keys
pub fn parse_headers(headers: &axum::http::HeaderMap, keys: &[&str]) -> HashMap<String, String> {
    let mut custom_headers = HashMap::new();

    for &key in keys {
        if let Some(header_value) = headers.get(key) {
            if let Ok(header_str) = header_value.to_str() {
                // Convert header key to proper HTTP header format (e.g., "x-tenant-id" -> "X-Tenant-Id")
                let formatted_key = format_header_key(key);
                custom_headers.insert(formatted_key, header_str.to_string());
            }
        }
        // Ignore keys that are not found - as requested
    }

    custom_headers
}

// Helper function to format header keys to proper HTTP header format
fn format_header_key(key: &str) -> String {
    key.split('-')
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                None => String::new(),
                Some(first) => {
                    first.to_uppercase().collect::<String>()
                        + chars.as_str().to_lowercase().as_str()
                }
            }
        })
        .collect::<Vec<String>>()
        .join("-")
}

// Generic API request function
pub async fn api_request(
    method: &str,
    url: &str,
    headers: Option<HashMap<String, String>>,
    body: Option<Value>,
    query: Option<Value>,
) -> Result<(StatusCode, Value), AppError> {
    let client = Client::new();

    let mut request_builder = match method.to_uppercase().as_str() {
        "GET" => client.get(url),
        "POST" => client.post(url),
        "PUT" => client.put(url),
        "DELETE" => client.delete(url),
        "PATCH" => client.patch(url),
        _ => {
            return Err(AppError::Internal(anyhow::anyhow!(
                "Unsupported HTTP method"
            )));
        }
    };

    // Headers
    if let Some(header_map) = headers {
        let mut reqwest_headers = reqwest::header::HeaderMap::new();
        for (key, value) in header_map {
            if let (Ok(name), Ok(val)) = (
                reqwest::header::HeaderName::from_bytes(key.as_bytes()),
                reqwest::header::HeaderValue::from_str(&value),
            ) {
                reqwest_headers.insert(name, val);
            }
        }
        request_builder = request_builder.headers(reqwest_headers);
    }

    // Query params
    if let Some(query_value) = query.and_then(|q| q.as_object().cloned()) {
        let query_params: HashMap<String, String> = query_value
            .into_iter()
            .map(|(k, v)| (k, v.as_str().unwrap_or(&v.to_string()).to_string()))
            .collect();
        request_builder = request_builder.query(&query_params);
    }

    // Body
    if let Some(body) = body {
        request_builder = request_builder.json(&body);
    }

    let response = request_builder.send().await?;
    let status = response.status();
    let body_bytes = response.bytes().await?;
    let body_json: Value = if body_bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&body_bytes)
            .unwrap_or_else(|_| json!({ "message": String::from_utf8_lossy(&body_bytes).to_string(), "success": false }))
    };

    Ok((status, body_json))
}

// Builder pattern for API requests
pub struct ApiRequestBuilder {
    method: String,
    url: String,
    body: Option<Value>,
    query: Option<Value>,
    headers: Option<HashMap<String, String>>,
}

impl ApiRequestBuilder {
    pub fn new(method: &str, url: &str) -> Self {
        Self {
            method: method.to_string(),
            url: url.to_string(),
            body: None,
            query: None,
            headers: None,
        }
    }

    pub fn body(mut self, body: Value) -> Self {
        self.body = Some(body);
        self
    }

    pub fn query(mut self, query: Value) -> Self {
        self.query = Some(query);
        self
    }

    pub fn headers(mut self, headers: HashMap<String, String>) -> Self {
        self.headers = Some(headers);
        self
    }

    pub fn header(mut self, key: &str, value: &str) -> Self {
        self.headers
            .get_or_insert_with(HashMap::new)
            .insert(key.to_string(), value.to_string());
        self
    }

    pub async fn send(self) -> Result<(StatusCode, Value), AppError> {
        api_request(&self.method, &self.url, self.headers, self.body, self.query).await
    }
}

// Helper function to create API requests with builder pattern
pub fn request(method: &str, url: &str) -> ApiRequestBuilder {
    ApiRequestBuilder::new(method, url)
}
