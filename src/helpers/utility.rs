#![allow(unused)]
use reqwest::{
    Client,
    header::{HeaderMap as ReqwestHeaderMap, HeaderName, HeaderValue},
};
use serde_json::Value;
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
) -> Result<Value, Box<dyn Error>> {
    let client = Client::new();
    let mut request_builder = match method.to_uppercase().as_str() {
        "GET" => client.get(url),
        "POST" => client.post(url),
        "PUT" => client.put(url),
        "DELETE" => client.delete(url),
        "PATCH" => client.patch(url),
        _ => return Err("Unsupported HTTP method".into()),
    };

    // Add custom headers if provided
    if let Some(header_map) = headers {
        let mut reqwest_headers = ReqwestHeaderMap::new();
        for (key, value) in header_map {
            if let (Ok(header_name), Ok(header_value)) = (
                HeaderName::from_bytes(key.as_bytes()),
                HeaderValue::from_str(&value),
            ) {
                reqwest_headers.insert(header_name, header_value);
            }
        }
        request_builder = request_builder.headers(reqwest_headers);
    }

    // Add query parameters if provided
    if let Some(query_value) = query {
        if !query_value.is_null() {
            if let Some(query_obj) = query_value.as_object() {
                if !query_obj.is_empty() {
                    let query_params: HashMap<String, String> = query_obj
                        .iter()
                        .map(|(k, v)| (k.clone(), v.to_string().trim_matches('"').to_string()))
                        .collect();
                    request_builder = request_builder.query(&query_params);
                }
            }
        }
    }

    let request = if let Some(body) = body {
        request_builder.json(&body)
    } else {
        request_builder
    };

    let response = request.send().await?;
    let json: Value = response.json().await?;
    Ok(json)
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

    pub async fn send(self) -> Result<Value, Box<dyn Error>> {
        api_request(&self.method, &self.url, self.headers, self.body, self.query).await
    }
}

// Helper function to create API requests with builder pattern
pub fn request(method: &str, url: &str) -> ApiRequestBuilder {
    ApiRequestBuilder::new(method, url)
}
