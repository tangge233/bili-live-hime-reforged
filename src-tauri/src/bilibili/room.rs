use std::collections::BTreeMap;
use std::time::{SystemTime, UNIX_EPOCH};

use reqwest::multipart;
use reqwest::Method;
use serde_json::Value;

use crate::models::{Area, ParentArea};

use super::client::{ApiError, ApiResponse, BiliClient, RequestBody, RequestSpec};
use super::sign::{app_sign, enc_wbi};
use super::types::{
    LiveVersionDto, MasterInfoDto, ParentAreaDto, PreLiveInfoDto, RoomIdDto, RoomInfoDto,
    RoomTokenDto, StartLiveResponse, UploadImageDto,
};
use super::{Credentials, API_BASE, LIVE_BASE, LIVE_ORIGIN};

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

fn form(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect()
}

fn map_response<T, U>(response: ApiResponse<T>, map: impl FnOnce(T) -> U) -> ApiResponse<U> {
    ApiResponse {
        data: map(response.data),
        session_cookies: response.session_cookies,
    }
}

pub async fn room_id_by_uid(
    client: &BiliClient,
    credentials: &Credentials,
    uid: u64,
) -> Result<ApiResponse<RoomIdDto>, ApiError> {
    client
        .send(RequestSpec {
            method: Method::GET,
            url: format!("{LIVE_BASE}/room/v2/Room/room_id_by_uid?uid={uid}"),
            cookie: &credentials.cookie,
            origin: LIVE_BASE,
            referer: None,
            body: RequestBody::Empty,
        })
        .await
}

pub async fn room_info(
    client: &BiliClient,
    credentials: &Credentials,
    room_id: u64,
) -> Result<ApiResponse<RoomInfoDto>, ApiError> {
    client
        .send(RequestSpec {
            method: Method::GET,
            url: format!("{LIVE_BASE}/room/v1/Room/get_info?room_id={room_id}"),
            cookie: &credentials.cookie,
            origin: LIVE_ORIGIN,
            referer: Some(LIVE_ORIGIN),
            body: RequestBody::Empty,
        })
        .await
}

pub async fn area_list(
    client: &BiliClient,
    credentials: &Credentials,
) -> Result<ApiResponse<Vec<ParentArea>>, ApiError> {
    let response = client
        .send::<Vec<ParentAreaDto>>(RequestSpec {
            method: Method::GET,
            url: format!("{LIVE_BASE}/room/v1/Area/getList?show_pinyin=1"),
            cookie: &credentials.cookie,
            origin: LIVE_BASE,
            referer: None,
            body: RequestBody::Empty,
        })
        .await?;

    Ok(map_response(response, |parents| {
        parents
            .into_iter()
            .map(|parent| ParentArea {
                id: parent.id.0,
                name: parent.name,
                list: parent
                    .list
                    .into_iter()
                    .map(|area| Area {
                        id: area.id.0,
                        name: area.name,
                    })
                    .collect(),
            })
            .collect()
    }))
}

pub async fn room_token(
    client: &BiliClient,
    credentials: &Credentials,
    room_id: u64,
) -> Result<ApiResponse<RoomTokenDto>, ApiError> {
    let params = form(&[("id", &room_id.to_string()), ("type", "0")]);
    let query = enc_wbi(&params, &credentials.img_key, &credentials.sub_key);

    client
        .send(RequestSpec {
            method: Method::GET,
            url: format!("{LIVE_BASE}/xlive/web-room/v1/index/getDanmuInfo?{query}"),
            cookie: &credentials.cookie,
            origin: LIVE_ORIGIN,
            referer: Some(LIVE_ORIGIN),
            body: RequestBody::Empty,
        })
        .await
}

pub async fn live_version(
    client: &BiliClient,
    credentials: &Credentials,
) -> Result<ApiResponse<LiveVersionDto>, ApiError> {
    let params = form(&[("system_version", "2"), ("ts", &now_ms().to_string())]);
    let query = app_sign(&params);

    client
        .send(RequestSpec {
            method: Method::GET,
            url: format!(
                "{LIVE_BASE}/xlive/app-blink/v1/liveVersionInfo/getHomePageLiveVersion?{query}"
            ),
            cookie: &credentials.cookie,
            origin: LIVE_BASE,
            referer: None,
            body: RequestBody::Empty,
        })
        .await
}

pub async fn update_title(
    client: &BiliClient,
    credentials: &Credentials,
    title: &str,
) -> Result<ApiResponse<Value>, ApiError> {
    let room_id = credentials.room_id.to_string();
    let body = form(&[
        ("room_id", &room_id),
        ("csrf", &credentials.csrf),
        ("csrf_token", &credentials.csrf),
        ("title", title),
        ("platform", "pc_link"),
    ]);

    client
        .send(RequestSpec {
            method: Method::POST,
            url: format!("{LIVE_BASE}/room/v1/Room/update"),
            cookie: &credentials.cookie,
            origin: LIVE_BASE,
            referer: None,
            body: RequestBody::Form(&body),
        })
        .await
}

pub async fn update_area(
    client: &BiliClient,
    credentials: &Credentials,
    area_id: &str,
) -> Result<ApiResponse<Value>, ApiError> {
    let room_id = credentials.room_id.to_string();
    let body = form(&[
        ("room_id", &room_id),
        ("csrf", &credentials.csrf),
        ("csrf_token", &credentials.csrf),
        ("area_id", area_id),
        ("platform", "pc_link"),
    ]);

    client
        .send(RequestSpec {
            method: Method::POST,
            url: format!("{LIVE_BASE}/room/v1/Room/update"),
            cookie: &credentials.cookie,
            origin: LIVE_BASE,
            referer: None,
            body: RequestBody::Form(&body),
        })
        .await
}

pub async fn master_info(
    client: &BiliClient,
    credentials: &Credentials,
    uid: u64,
) -> Result<ApiResponse<MasterInfoDto>, ApiError> {
    client
        .send(RequestSpec {
            method: Method::GET,
            url: format!("{LIVE_BASE}/live_user/v1/Master/info?uid={uid}"),
            cookie: &credentials.cookie,
            origin: LIVE_ORIGIN,
            referer: Some(LIVE_ORIGIN),
            body: RequestBody::Empty,
        })
        .await
}

pub async fn update_room_news(
    client: &BiliClient,
    credentials: &Credentials,
    content: &str,
) -> Result<ApiResponse<Value>, ApiError> {
    let room_id = credentials.room_id.to_string();
    let uid = credentials.uid.to_string();
    let body = form(&[
        ("room_id", &room_id),
        ("uid", &uid),
        ("content", content),
        ("csrf", &credentials.csrf),
        ("csrf_token", &credentials.csrf),
    ]);

    client
        .send(RequestSpec {
            method: Method::POST,
            url: format!("{LIVE_BASE}/xlive/app-blink/v1/index/updateRoomNews"),
            cookie: &credentials.cookie,
            origin: LIVE_BASE,
            referer: None,
            body: RequestBody::Form(&body),
        })
        .await
}

pub async fn upload_cover(
    client: &BiliClient,
    credentials: &Credentials,
    bytes: Vec<u8>,
    mime: &str,
) -> Result<ApiResponse<UploadImageDto>, ApiError> {
    let extension = match mime {
        "image/png" => "png",
        "image/webp" => "webp",
        _ => "jpg",
    };
    let part = multipart::Part::bytes(bytes)
        .file_name(format!("cover.{extension}"))
        .mime_str(mime)
        .map_err(ApiError::from)?;
    let form = multipart::Form::new()
        .text("bucket", "live")
        .text("dir", "new_room_cover")
        .text("csrf", credentials.csrf.clone())
        .part("file", part);

    client
        .send(RequestSpec {
            method: Method::POST,
            url: format!("{API_BASE}/x/upload/web/image?csrf={}", credentials.csrf),
            cookie: &credentials.cookie,
            origin: API_BASE,
            referer: None,
            body: RequestBody::Multipart(form),
        })
        .await
}

pub async fn update_pre_live_info(
    client: &BiliClient,
    credentials: &Credentials,
    cover: &str,
) -> Result<ApiResponse<PreLiveInfoDto>, ApiError> {
    let body = form(&[
        ("platform", "pc_link"),
        ("mobi_app", "pc_link"),
        ("build", "1"),
        ("cover", cover),
        ("coverVertical", ""),
        ("liveDirectionType", "1"),
        ("visit_id", ""),
        ("csrf", &credentials.csrf),
        ("csrf_token", &credentials.csrf),
    ]);

    client
        .send(RequestSpec {
            method: Method::POST,
            url: format!("{LIVE_BASE}/xlive/app-blink/v1/preLive/UpdatePreLiveInfo"),
            cookie: &credentials.cookie,
            origin: LIVE_BASE,
            referer: None,
            body: RequestBody::Form(&body),
        })
        .await
}

/// Turns the storage key returned by the image upload endpoint into a URL.
pub fn cover_url(location: &str) -> String {
    let location = location.trim();
    if location.starts_with("http://") || location.starts_with("https://") {
        return location.to_owned();
    }

    let path = location.trim_start_matches('/');
    if path.starts_with("bfs/") {
        format!("https://i0.hdslb.com/{path}")
    } else if path.starts_with("live/") {
        format!("https://i0.hdslb.com/bfs/{path}")
    } else if path.starts_with("new_room_cover/") {
        format!("https://i0.hdslb.com/bfs/live/{path}")
    } else {
        format!("https://i0.hdslb.com/{path}")
    }
}

pub async fn start_live(
    client: &BiliClient,
    credentials: &Credentials,
    version: &str,
    build: &str,
    area_id: &str,
) -> Result<ApiResponse<StartLiveResponse>, ApiError> {
    let room_id = credentials.room_id.to_string();
    let timestamp = now_ms().to_string();
    let body = form(&[
        ("room_id", &room_id),
        ("platform", "pc_link"),
        ("backup_stream", "0"),
        ("csrf", &credentials.csrf),
        ("csrf_token", &credentials.csrf),
        ("area_v2", area_id),
        ("version", version),
        ("build", build),
        ("ts", &timestamp),
    ]);

    client
        .send_raw(RequestSpec {
            method: Method::POST,
            url: format!("{LIVE_BASE}/room/v1/Room/startLive"),
            cookie: &credentials.cookie,
            origin: LIVE_BASE,
            referer: None,
            body: RequestBody::SignedForm(&body),
        })
        .await
}

pub async fn stop_live(
    client: &BiliClient,
    credentials: &Credentials,
) -> Result<ApiResponse<Value>, ApiError> {
    let room_id = credentials.room_id.to_string();
    let body = form(&[
        ("room_id", &room_id),
        ("csrf", &credentials.csrf),
        ("platform", "pc_link"),
        ("csrf_token", &credentials.csrf),
    ]);

    client
        .send(RequestSpec {
            method: Method::POST,
            url: format!("{LIVE_BASE}/room/v1/Room/stopLive"),
            cookie: &credentials.cookie,
            origin: LIVE_BASE,
            referer: None,
            body: RequestBody::Form(&body),
        })
        .await
}

pub async fn send_comment(
    client: &BiliClient,
    credentials: &Credentials,
    message: &str,
) -> Result<ApiResponse<Value>, ApiError> {
    let params = form(&[("web_location", "444.8")]);
    let query = enc_wbi(&params, &credentials.img_key, &credentials.sub_key);
    let room_id = credentials.room_id.to_string();
    let timestamp = now_ms().to_string();
    let body = form(&[
        ("msg", message),
        ("color", "16777215"),
        ("fontsize", "25"),
        ("rnd", &timestamp),
        ("roomid", &room_id),
        ("csrf_token", &credentials.csrf),
        ("csrf", &credentials.csrf),
    ]);

    client
        .send(RequestSpec {
            method: Method::POST,
            url: format!("{LIVE_BASE}/msg/send?{query}"),
            cookie: &credentials.cookie,
            origin: LIVE_BASE,
            referer: None,
            body: RequestBody::Form(&body),
        })
        .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn form_keeps_all_fields() {
        let values = form(&[("a", "1"), ("b", "2")]);
        assert_eq!(values.get("a").map(String::as_str), Some("1"));
        assert_eq!(values.get("b").map(String::as_str), Some("2"));
    }

    #[test]
    fn builds_cover_url_from_storage_location() {
        assert_eq!(
            cover_url("bfs/live/new_room_cover/a.jpg"),
            "https://i0.hdslb.com/bfs/live/new_room_cover/a.jpg"
        );
        assert_eq!(
            cover_url("/bfs/live/new_room_cover/a.jpg"),
            "https://i0.hdslb.com/bfs/live/new_room_cover/a.jpg"
        );
        assert_eq!(
            cover_url("new_room_cover/a.jpg"),
            "https://i0.hdslb.com/bfs/live/new_room_cover/a.jpg"
        );
        assert_eq!(
            cover_url("live/new_room_cover/a.jpg"),
            "https://i0.hdslb.com/bfs/live/new_room_cover/a.jpg"
        );
        assert_eq!(
            cover_url("https://i1.hdslb.com/bfs/live/a.png"),
            "https://i1.hdslb.com/bfs/live/a.png"
        );
    }

    #[test]
    fn live_timestamp_is_milliseconds() {
        assert!(now_ms() > 1_700_000_000_000);
        assert!(crate::bilibili::sign::now_secs() > 1_700_000_000);
    }
}
