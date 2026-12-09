use reqwest::Method;

use super::client::{ApiError, ApiResponse, BiliClient, RequestBody, RequestSpec};
use super::types::{QrGenerateDto, QrStatusDto, UserInfoDto};
use super::{Credentials, API_BASE, PASSPORT_BASE};

fn qr_poll_query(key: &str) -> String {
    url::form_urlencoded::Serializer::new(String::new())
        .append_pair("qrcode_key", key)
        .finish()
}

pub async fn generate_qr(
    client: &BiliClient,
    credentials: &Credentials,
) -> Result<ApiResponse<QrGenerateDto>, ApiError> {
    client
        .send(RequestSpec {
            method: Method::GET,
            url: format!("{PASSPORT_BASE}/x/passport-login/web/qrcode/generate"),
            cookie: &credentials.cookie,
            origin: PASSPORT_BASE,
            referer: None,
            body: RequestBody::Empty,
        })
        .await
}

pub async fn poll_qr(
    client: &BiliClient,
    credentials: &Credentials,
    qrcode_key: &str,
) -> Result<ApiResponse<QrStatusDto>, ApiError> {
    client
        .send(RequestSpec {
            method: Method::GET,
            url: format!(
                "{PASSPORT_BASE}/x/passport-login/web/qrcode/poll?{}",
                qr_poll_query(qrcode_key)
            ),
            cookie: &credentials.cookie,
            origin: PASSPORT_BASE,
            referer: None,
            body: RequestBody::Empty,
        })
        .await
}

pub async fn user_info(
    client: &BiliClient,
    credentials: &Credentials,
) -> Result<ApiResponse<UserInfoDto>, ApiError> {
    client
        .send(RequestSpec {
            method: Method::GET,
            url: format!("{API_BASE}/x/web-interface/nav"),
            cookie: &credentials.cookie,
            origin: API_BASE,
            referer: None,
            body: RequestBody::Empty,
        })
        .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_qr_poll_query() {
        assert_eq!(qr_poll_query("a b+c"), "qrcode_key=a+b%2Bc");
    }
}
