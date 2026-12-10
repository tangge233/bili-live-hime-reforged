use std::collections::BTreeMap;
use std::fmt;
use std::time::Duration;

use reqwest::header::{HeaderMap, ACCEPT, CONTENT_TYPE, COOKIE, ORIGIN, REFERER, SET_COOKIE};
use reqwest::multipart;
use reqwest::{Client, Method};
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::models::CookiePair;

use super::sign::app_sign;

const USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/143.0.0.0 Safari/537.36 Edg/143.0.0.0";
const SESSION_COOKIE_NAMES: [&str; 2] = ["SESSDATA", "bili_jct"];
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(15);

#[derive(Debug, Clone)]
pub struct ApiError {
    message: String,
}

impl ApiError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl fmt::Display for ApiError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for ApiError {}

impl From<reqwest::Error> for ApiError {
    fn from(error: reqwest::Error) -> Self {
        Self::new(error.to_string())
    }
}

pub struct ApiResponse<T> {
    pub data: T,
    pub session_cookies: Vec<CookiePair>,
}

pub enum RequestBody<'a> {
    Empty,
    Form(&'a BTreeMap<String, String>),
    SignedForm(&'a BTreeMap<String, String>),
    Multipart(multipart::Form),
}

pub struct RequestSpec<'a> {
    pub method: Method,
    pub url: String,
    pub cookie: &'a str,
    pub origin: &'a str,
    pub referer: Option<&'a str>,
    pub body: RequestBody<'a>,
}

pub struct BiliClient {
    http: Client,
}

fn encode_form(params: &BTreeMap<String, String>) -> String {
    url::form_urlencoded::Serializer::new(String::new())
        .extend_pairs(params.iter())
        .finish()
}

fn collect_session_cookies(headers: &HeaderMap) -> Vec<CookiePair> {
    let mut cookies = Vec::new();

    for header in headers.get_all(SET_COOKIE).iter() {
        let Ok(text) = header.to_str() else {
            continue;
        };
        let Ok(parsed) = cookie::Cookie::parse(text) else {
            continue;
        };

        let name = parsed.name().to_owned();
        let value = parsed.value().to_owned();
        if !name.is_empty() && !value.is_empty() {
            cookies.push(CookiePair { name, value });
        }
    }

    if cookies
        .iter()
        .any(|cookie| SESSION_COOKIE_NAMES.contains(&cookie.name.as_str()))
    {
        cookies
    } else {
        Vec::new()
    }
}

impl BiliClient {
    pub fn new() -> Result<Self, ApiError> {
        let http = Client::builder()
            .user_agent(USER_AGENT)
            // Bilibili serves the API compressed with brotli. Enabling it on
            // the client makes reqwest advertise br and decode responses.
            .brotli(true)
            .timeout(REQUEST_TIMEOUT)
            .connect_timeout(CONNECT_TIMEOUT)
            .build()
            .map_err(ApiError::from)?;

        Ok(Self { http })
    }

    async fn send_value(
        &self,
        spec: RequestSpec<'_>,
    ) -> Result<(Value, Vec<CookiePair>), ApiError> {
        let mut request = self
            .http
            .request(spec.method, &spec.url)
            .header(ACCEPT, "*/*")
            .header(COOKIE, spec.cookie)
            .header(ORIGIN, spec.origin);

        if let Some(referer) = spec.referer {
            request = request.header(REFERER, referer);
        }

        request = match spec.body {
            RequestBody::Empty => request,
            RequestBody::Form(params) => request
                .header(
                    CONTENT_TYPE,
                    "application/x-www-form-urlencoded; charset=UTF-8",
                )
                .body(encode_form(params)),
            RequestBody::SignedForm(params) => request
                .header(
                    CONTENT_TYPE,
                    "application/x-www-form-urlencoded; charset=UTF-8",
                )
                .body(app_sign(params)),
            RequestBody::Multipart(form) => request.multipart(form),
        };

        let response = request.send().await?;
        let status = response.status();
        let content_type = response
            .headers()
            .get(CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .unwrap_or_default()
            .to_ascii_lowercase();
        let session_cookies = collect_session_cookies(response.headers());
        let body = response.text().await?;

        if !content_type.contains("json") {
            return Err(ApiError::new(format!(
                "API returned an unexpected response (HTTP {status})"
            )));
        }

        let value: Value = if body.is_empty() {
            Value::Null
        } else {
            serde_json::from_str(&body).map_err(|_| {
                ApiError::new(format!("API returned malformed JSON (HTTP {status})"))
            })?
        };

        if !status.is_success() {
            let message = value
                .get("message")
                .and_then(Value::as_str)
                .map(str::to_owned)
                .unwrap_or_else(|| {
                    status
                        .canonical_reason()
                        .unwrap_or("Unknown Error")
                        .to_owned()
                });
            return Err(ApiError::new(format!("HTTP {status}: {message}")));
        }

        Ok((value, session_cookies))
    }

    /// Sends a request that uses the shared code/message/data envelope.
    pub async fn send<T: DeserializeOwned>(
        &self,
        spec: RequestSpec<'_>,
    ) -> Result<ApiResponse<T>, ApiError> {
        let (value, session_cookies) = self.send_value(spec).await?;
        let object = value
            .as_object()
            .ok_or_else(|| ApiError::new("API returned an unexpected response body"))?;
        let code = object
            .get("code")
            .and_then(Value::as_i64)
            .ok_or_else(|| ApiError::new("API returned an unexpected response body"))?;

        if code != 0 {
            let message = object
                .get("message")
                .and_then(Value::as_str)
                .unwrap_or("Unknown Error");
            return Err(ApiError::new(format!(
                "API Request Error: {message} ({code})"
            )));
        }

        let data = object
            .get("data")
            .filter(|value| !value.is_null())
            .ok_or_else(|| ApiError::new("API returned an unexpected response body"))?;
        let data = serde_json::from_value(data.clone())
            .map_err(|error| ApiError::new(format!("API response decode error: {error}")))?;

        Ok(ApiResponse {
            data,
            session_cookies,
        })
    }

    /// Sends a request that has no shared envelope and returns the whole body.
    pub async fn send_raw<T: DeserializeOwned>(
        &self,
        spec: RequestSpec<'_>,
    ) -> Result<ApiResponse<T>, ApiError> {
        let (value, session_cookies) = self.send_value(spec).await?;
        let data = serde_json::from_value(value)
            .map_err(|error| ApiError::new(format!("API response decode error: {error}")))?;

        Ok(ApiResponse {
            data,
            session_cookies,
        })
    }
}
