use std::collections::BTreeMap;

use futures::future::join_all;
use reqwest::Method;
use serde_json::Value;

use super::client::{ApiError, ApiResponse, BiliClient, RequestBody, RequestSpec};
use super::sign::enc_wbi;
use super::types::{
    ContributionRankDto, KeywordListDto, RoomAdminsResponse, RoomSilentDto, SearchUserResponse,
    SilentUserPage,
};
use super::{Credentials, LIVE_BASE, LIVE_ORIGIN};

const MAX_ADMIN_PAGES: i64 = 20;

fn form(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect()
}

fn room_id(credentials: &Credentials) -> String {
    credentials.room_id.to_string()
}

pub async fn admins_page(
    client: &BiliClient,
    credentials: &Credentials,
    page: i64,
) -> Result<ApiResponse<RoomAdminsResponse>, ApiError> {
    client
        .send(RequestSpec {
            method: Method::GET,
            url: format!("{LIVE_BASE}/xlive/app-ucenter/v1/roomAdmin/get_by_anchor?page={page}"),
            cookie: &credentials.cookie,
            origin: LIVE_BASE,
            referer: None,
            body: RequestBody::Empty,
        })
        .await
}

pub struct AdminList {
    pub items: Vec<super::types::AdminDto>,
    pub max_room_anchors_number: u64,
    pub session_cookies: Vec<crate::models::CookiePair>,
}

pub struct SilentUserList {
    pub items: Vec<super::types::SilentUserDto>,
    pub total: u64,
    pub session_cookies: Vec<crate::models::CookiePair>,
}

pub async fn admins_all(
    client: &BiliClient,
    credentials: &Credentials,
) -> Result<AdminList, ApiError> {
    let first = admins_page(client, credentials, 1).await?;
    let total_pages = first.data.page.total_page.clamp(1, MAX_ADMIN_PAGES);
    let mut items = first.data.data.unwrap_or_default();
    let max_room_anchors_number = first.data.max_room_anchors_number.max(0) as u64;

    if total_pages > 1 {
        let requests = (2..=total_pages)
            .map(|page| admins_page(client, credentials, page))
            .collect::<Vec<_>>();
        for response in join_all(requests).await {
            items.extend(response?.data.data.unwrap_or_default());
        }
    }

    Ok(AdminList {
        items,
        max_room_anchors_number,
        session_cookies: first.session_cookies,
    })
}

pub async fn silent_users_all(
    client: &BiliClient,
    credentials: &Credentials,
) -> Result<SilentUserList, ApiError> {
    let first = silent_users(client, credentials, 1).await?;
    let total_pages = first.data.total_page.clamp(1, MAX_ADMIN_PAGES);
    let mut items = first.data.data.unwrap_or_default();

    if total_pages > 1 {
        let requests = (2..=total_pages)
            .map(|page| silent_users(client, credentials, page))
            .collect::<Vec<_>>();
        for response in join_all(requests).await {
            items.extend(response?.data.data.unwrap_or_default());
        }
    }

    Ok(SilentUserList {
        items,
        total: first.data.total.max(0) as u64,
        session_cookies: first.session_cookies,
    })
}

pub async fn add_admin(
    client: &BiliClient,
    credentials: &Credentials,
    uid: &str,
) -> Result<ApiResponse<Value>, ApiError> {
    let body = form(&[
        ("admin", uid),
        ("admin_level", "1"),
        ("csrf_token", &credentials.csrf),
        ("csrf", &credentials.csrf),
        ("visit_id", ""),
    ]);

    client
        .send(RequestSpec {
            method: Method::POST,
            url: format!("{LIVE_BASE}/xlive/web-ucenter/v1/roomAdmin/appoint"),
            cookie: &credentials.cookie,
            origin: LIVE_ORIGIN,
            referer: None,
            body: RequestBody::Form(&body),
        })
        .await
}

pub async fn delete_admin(
    client: &BiliClient,
    credentials: &Credentials,
    uid: &str,
) -> Result<ApiResponse<Value>, ApiError> {
    let body = form(&[
        ("uid", uid),
        ("csrf_token", &credentials.csrf),
        ("csrf", &credentials.csrf),
        ("visit_id", ""),
    ]);

    client
        .send(RequestSpec {
            method: Method::POST,
            url: format!("{LIVE_BASE}/xlive/web-ucenter/v1/roomAdmin/dismiss"),
            cookie: &credentials.cookie,
            origin: LIVE_ORIGIN,
            referer: None,
            body: RequestBody::Form(&body),
        })
        .await
}

pub async fn silent_users(
    client: &BiliClient,
    credentials: &Credentials,
    page: i64,
) -> Result<ApiResponse<SilentUserPage>, ApiError> {
    let room_id = room_id(credentials);
    let page = page.to_string();
    let body = form(&[
        ("room_id", &room_id),
        ("ps", &page),
        ("csrf_token", &credentials.csrf),
        ("csrf", &credentials.csrf),
        ("visit_id", ""),
    ]);

    client
        .send(RequestSpec {
            method: Method::POST,
            url: format!("{LIVE_BASE}/xlive/web-ucenter/v1/banned/GetSilentUserList"),
            cookie: &credentials.cookie,
            origin: LIVE_BASE,
            referer: None,
            body: RequestBody::Form(&body),
        })
        .await
}

pub async fn search_users(
    client: &BiliClient,
    credentials: &Credentials,
    keyword: &str,
) -> Result<ApiResponse<SearchUserResponse>, ApiError> {
    let query = url::form_urlencoded::Serializer::new(String::new())
        .append_pair("search", keyword)
        .finish();

    client
        .send(RequestSpec {
            method: Method::GET,
            url: format!("{LIVE_BASE}/banned_service/v2/Silent/search_user?{query}"),
            cookie: &credentials.cookie,
            origin: LIVE_BASE,
            referer: None,
            body: RequestBody::Empty,
        })
        .await
}

pub async fn add_silent_user(
    client: &BiliClient,
    credentials: &Credentials,
    uid: &str,
    hour: &str,
) -> Result<ApiResponse<Value>, ApiError> {
    let room_id = room_id(credentials);
    let body = form(&[
        ("room_id", &room_id),
        ("tuid", uid),
        ("mobile_app", "web"),
        ("hour", hour),
        ("csrf_token", &credentials.csrf),
        ("csrf", &credentials.csrf),
        ("visit_id", ""),
    ]);

    client
        .send(RequestSpec {
            method: Method::POST,
            url: format!("{LIVE_BASE}/xlive/web-ucenter/v1/banned/AddSilentUser"),
            cookie: &credentials.cookie,
            origin: LIVE_BASE,
            referer: None,
            body: RequestBody::Form(&body),
        })
        .await
}

pub async fn delete_silent_user(
    client: &BiliClient,
    credentials: &Credentials,
    uid: &str,
) -> Result<ApiResponse<Value>, ApiError> {
    let room_id = room_id(credentials);
    let body = form(&[
        ("room_id", &room_id),
        ("tuid", uid),
        ("mobi_app", "web"),
        ("csrf_token", &credentials.csrf),
        ("csrf", &credentials.csrf),
        ("visit_id", ""),
    ]);

    client
        .send(RequestSpec {
            method: Method::POST,
            url: format!("{LIVE_BASE}/xlive/web-ucenter/v1/banned/DelSilentUser"),
            cookie: &credentials.cookie,
            origin: LIVE_BASE,
            referer: None,
            body: RequestBody::Form(&body),
        })
        .await
}

pub async fn room_silent(
    client: &BiliClient,
    credentials: &Credentials,
) -> Result<ApiResponse<RoomSilentDto>, ApiError> {
    client
        .send(RequestSpec {
            method: Method::GET,
            url: format!(
                "{LIVE_BASE}/xlive/web-room/v1/banned/GetRoomSilent?room_id={}",
                credentials.room_id
            ),
            cookie: &credentials.cookie,
            origin: LIVE_BASE,
            referer: None,
            body: RequestBody::Empty,
        })
        .await
}

pub async fn set_room_silent(
    client: &BiliClient,
    credentials: &Credentials,
    kind: &str,
    level: u64,
    minute: u64,
) -> Result<ApiResponse<Value>, ApiError> {
    let room_id = room_id(credentials);
    let level = level.to_string();
    let minute = minute.to_string();
    let body = form(&[
        ("room_id", &room_id),
        ("type", kind),
        ("level", &level),
        ("minute", &minute),
        ("csrf_token", &credentials.csrf),
        ("csrf", &credentials.csrf),
        ("visit_id", ""),
    ]);

    client
        .send(RequestSpec {
            method: Method::POST,
            url: format!("{LIVE_BASE}/xlive/web-room/v1/banned/RoomSilent"),
            cookie: &credentials.cookie,
            origin: LIVE_BASE,
            referer: None,
            body: RequestBody::Form(&body),
        })
        .await
}

pub async fn blocked_words(
    client: &BiliClient,
    credentials: &Credentials,
) -> Result<ApiResponse<KeywordListDto>, ApiError> {
    let room_id = room_id(credentials);
    let body = form(&[
        ("room_id", &room_id),
        ("csrf_token", &credentials.csrf),
        ("csrf", &credentials.csrf),
        ("visit_id", ""),
    ]);

    client
        .send(RequestSpec {
            method: Method::POST,
            url: format!("{LIVE_BASE}/xlive/web-ucenter/v1/banned/GetShieldKeywordList"),
            cookie: &credentials.cookie,
            origin: LIVE_BASE,
            referer: None,
            body: RequestBody::Form(&body),
        })
        .await
}

pub async fn add_blocked_word(
    client: &BiliClient,
    credentials: &Credentials,
    keyword: &str,
) -> Result<ApiResponse<Value>, ApiError> {
    let room_id = room_id(credentials);
    let body = form(&[
        ("room_id", &room_id),
        ("keyword", keyword),
        ("csrf_token", &credentials.csrf),
        ("csrf", &credentials.csrf),
        ("visit_id", ""),
    ]);

    client
        .send(RequestSpec {
            method: Method::POST,
            url: format!("{LIVE_BASE}/xlive/web-ucenter/v1/banned/AddShieldKeyword"),
            cookie: &credentials.cookie,
            origin: LIVE_BASE,
            referer: None,
            body: RequestBody::Form(&body),
        })
        .await
}

pub async fn delete_blocked_word(
    client: &BiliClient,
    credentials: &Credentials,
    keyword: &str,
) -> Result<ApiResponse<Value>, ApiError> {
    let room_id = room_id(credentials);
    let body = form(&[
        ("room_id", &room_id),
        ("keyword", keyword),
        ("csrf_token", &credentials.csrf),
        ("csrf", &credentials.csrf),
        ("visit_id", ""),
    ]);

    client
        .send(RequestSpec {
            method: Method::POST,
            url: format!("{LIVE_BASE}/xlive/web-ucenter/v1/banned/DelShieldKeyword"),
            cookie: &credentials.cookie,
            origin: LIVE_BASE,
            referer: None,
            body: RequestBody::Form(&body),
        })
        .await
}

pub async fn contribution_rank(
    client: &BiliClient,
    credentials: &Credentials,
) -> Result<ApiResponse<ContributionRankDto>, ApiError> {
    let params = form(&[
        ("ruid", &credentials.uid.to_string()),
        ("room_id", &credentials.room_id.to_string()),
        ("page", "1"),
        ("page_size", "100"),
        ("type", "online_rank"),
        ("switch", "contribution_rank"),
        ("platform", "web"),
        ("web_location", "444.8"),
    ]);
    let query = enc_wbi(&params, &credentials.img_key, &credentials.sub_key);

    client
        .send(RequestSpec {
            method: Method::GET,
            url: format!(
                "{LIVE_BASE}/xlive/general-interface/v1/rank/queryContributionRank?{query}"
            ),
            cookie: &credentials.cookie,
            origin: LIVE_ORIGIN,
            referer: Some(LIVE_ORIGIN),
            body: RequestBody::Empty,
        })
        .await
}
