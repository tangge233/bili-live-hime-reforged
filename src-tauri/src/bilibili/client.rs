use std::collections::BTreeMap;
use std::fmt;
use std::time::Duration;

use reqwest::header::{HeaderMap, ACCEPT, CONTENT_TYPE, COOKIE, ORIGIN, REFERER, SET_COOKIE};
use reqwest::multipart;
use reqwest::{Client, Method};
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::value::RawValue;
use serde_json::Value;

use crate::models::CookiePair;

use super::sign::app_sign;

const USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/143.0.0.0 Safari/537.36 Edg/143.0.0.0";
const SESSION_COOKIE_NAMES: [&str; 2] = ["SESSDATA", "bili_jct"];
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(15);
const MAX_API_RESPONSE_BYTES: usize = 8 * 1024 * 1024;

/// The shared Bilibili envelope. Keeping `data` as a borrowed raw slice avoids
/// building a full JSON tree only to deserialize it again.
#[derive(Deserialize)]
struct RawEnvelope<'a> {
    code: i64,
    #[serde(default)]
    message: Option<Value>,
    #[serde(borrow, default)]
    data: Option<&'a RawValue>,
}

#[derive(Deserialize)]
struct ErrorMessage {
    #[serde(default)]
    code: Option<i64>,
    #[serde(default)]
    message: Option<Value>,
}

#[derive(Debug, Clone)]
pub struct ApiError {
    message: String,
    auth_invalid: bool,
}

fn is_auth_error_code(code: i64) -> bool {
    matches!(code, -101 | -111)
}

impl ApiError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            auth_invalid: false,
        }
    }

    pub fn auth_invalid(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            auth_invalid: true,
        }
    }

    pub fn is_auth_invalid(&self) -> bool {
        self.auth_invalid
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

async fn read_body_limited(mut response: reqwest::Response) -> Result<String, ApiError> {
    let mut bytes = Vec::new();

    while let Some(chunk) = response.chunk().await? {
        if bytes.len().saturating_add(chunk.len()) > MAX_API_RESPONSE_BYTES {
            return Err(ApiError::new(format!(
                "API response body exceeds {MAX_API_RESPONSE_BYTES} bytes"
            )));
        }
        bytes.extend_from_slice(&chunk);
    }

    String::from_utf8(bytes).map_err(|_| ApiError::new("API response body is not valid UTF-8"))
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

    async fn fetch_body(
        &self,
        spec: RequestSpec<'_>,
    ) -> Result<(String, Vec<CookiePair>), ApiError> {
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
        let body = read_body_limited(response).await?;

        if !content_type.contains("json") {
            return Err(ApiError::new(format!(
                "API returned an unexpected response (HTTP {status})"
            )));
        }

        if !status.is_success() {
            let payload = serde_json::from_str::<ErrorMessage>(&body).ok();
            let auth_invalid = status == reqwest::StatusCode::UNAUTHORIZED
                || payload
                    .as_ref()
                    .and_then(|payload| payload.code)
                    .is_some_and(is_auth_error_code);
            let message = payload
                .and_then(|payload| payload.message)
                .and_then(|message| message.as_str().map(str::to_owned))
                .unwrap_or_else(|| {
                    status
                        .canonical_reason()
                        .unwrap_or("Unknown Error")
                        .to_owned()
                });
            let text = format!("HTTP {status}: {message}");
            return Err(if auth_invalid {
                ApiError::auth_invalid(text)
            } else {
                ApiError::new(text)
            });
        }

        Ok((body, session_cookies))
    }

    /// Sends a request that uses the shared code/message/data envelope.
    pub async fn send<T: DeserializeOwned>(
        &self,
        spec: RequestSpec<'_>,
    ) -> Result<ApiResponse<T>, ApiError> {
        let (body, session_cookies) = self.fetch_body(spec).await?;
        let envelope: RawEnvelope = serde_json::from_str(&body)
            .map_err(|_| ApiError::new("API returned an unexpected response body"))?;

        if envelope.code != 0 {
            let message = envelope
                .message
                .as_ref()
                .and_then(Value::as_str)
                .unwrap_or("Unknown Error");
            let text = format!("API Request Error: {message} ({})", envelope.code);
            return Err(if is_auth_error_code(envelope.code) {
                ApiError::auth_invalid(text)
            } else {
                ApiError::new(text)
            });
        }

        let data = envelope
            .data
            .ok_or_else(|| ApiError::new("API returned an unexpected response body"))?;
        let data = serde_json::from_str(data.get())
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
        let (body, session_cookies) = self.fetch_body(spec).await?;
        let data = serde_json::from_str(&body)
            .map_err(|error| ApiError::new(format!("API response decode error: {error}")))?;

        Ok(ApiResponse {
            data,
            session_cookies,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Deserialize)]
    struct Data {
        mid: u64,
    }

    #[test]
    fn parses_success_envelope_with_borrowed_data() {
        let raw = r#"{"code":0,"message":"0","data":{"mid":42}}"#;
        let envelope: RawEnvelope = serde_json::from_str(raw).unwrap();

        assert_eq!(envelope.code, 0);
        let data: Data = serde_json::from_str(envelope.data.unwrap().get()).unwrap();
        assert_eq!(data.mid, 42);
    }

    #[test]
    fn treats_null_data_as_missing() {
        let raw = r#"{"code":0,"message":"0","data":null}"#;
        let envelope: RawEnvelope = serde_json::from_str(raw).unwrap();
        assert!(envelope.data.is_none());
    }

    #[test]
    fn reads_error_message() {
        let raw = r#"{"code":-101,"message":"账号未登录"}"#;
        let envelope: RawEnvelope = serde_json::from_str(raw).unwrap();
        assert_eq!(envelope.code, -101);
        assert_eq!(
            envelope.message.as_ref().and_then(Value::as_str),
            Some("账号未登录")
        );

        let raw = r#"{"message":"服务错误"}"#;
        let error: ErrorMessage = serde_json::from_str(raw).unwrap();
        assert_eq!(
            error.message.as_ref().and_then(Value::as_str),
            Some("服务错误")
        );
    }

    #[test]
    fn classifies_auth_error_codes() {
        assert!(is_auth_error_code(-101));
        assert!(is_auth_error_code(-111));
        assert!(!is_auth_error_code(-400));
        assert!(ApiError::auth_invalid("expired").is_auth_invalid());
        assert!(!ApiError::new("network").is_auth_invalid());
    }
}
