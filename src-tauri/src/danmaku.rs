use std::time::{SystemTime, UNIX_EPOCH};

use base64::Engine as _;
use prost::Message as _;
use serde::Serialize;
use serde_json::Value;

/// The base64 payload of an `INTERACT_WORD_V2` frame is attacker-controlled.
/// Bound it before decoding so a hostile frame cannot force a huge allocation.
const MAX_PROTOBUF_BASE64_LENGTH: usize = 1_000_000;

/// Minimal subset of `protos/InteractWordV2.proto` needed for enter messages.
/// Unknown fields are skipped by prost, so keeping only the used fields is safe.
#[derive(Clone, PartialEq, prost::Message)]
struct InteractWordV2 {
    #[prost(uint64, tag = "1")]
    uid: u64,
    #[prost(string, tag = "2")]
    uname: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum CommentKind {
    Chat,
    Enter,
    Gift,
    Superchat,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CommentEvent {
    pub kind: CommentKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uid: Option<u64>,
    pub username: String,
    pub avatar: String,
    pub message: String,
    /// Unix timestamp in milliseconds.
    pub timestamp: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gift_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gift_count: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<u64>,
}

/// A normalized event emitted to the frontend. The raw Bilibili payload never
/// leaves Rust, so the UI only receives the fields it renders.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum DanmakuEvent {
    Comment {
        comment: CommentEvent,
    },
    Watched {
        watched: u64,
    },
    Online {
        online: u64,
    },
    GuardBuy {
        username: String,
        #[serde(rename = "guardLevel")]
        guard_level: u64,
    },
}

pub fn parse(payload: &str) -> Option<DanmakuEvent> {
    let root: Value = match serde_json::from_str(payload) {
        Ok(root) => root,
        Err(_) => {
            eprintln!("Invalid danmaku payload");
            return None;
        }
    };

    match root.get("cmd").and_then(Value::as_str)? {
        "DANMU_MSG" => parse_danmu(&root),
        "WATCHED_CHANGE" => {
            number_at(&root, &["data", "num"]).map(|watched| DanmakuEvent::Watched { watched })
        }
        "INTERACT_WORD_V2" => parse_interact(&root),
        "ONLINE_RANK_COUNT" => {
            number_at(&root, &["data", "count"]).map(|online| DanmakuEvent::Online { online })
        }
        "SEND_GIFT" => parse_gift(&root),
        "GUARD_BUY" => parse_guard_buy(&root),
        "SUPER_CHAT_MESSAGE" => parse_super_chat(&root),
        // Unknown commands are expected; ignore them without logging payloads.
        _ => None,
    }
}

fn parse_danmu(root: &Value) -> Option<DanmakuEvent> {
    let info = root.get("info")?.as_array()?;
    let message = info.get(1).and_then(Value::as_str).unwrap_or_default();
    let meta = info.get(2).and_then(Value::as_array);
    let meta_uid = meta.and_then(|meta| meta.first()).and_then(as_u64);
    let meta_name = meta
        .and_then(|meta| meta.get(1))
        .and_then(Value::as_str)
        .unwrap_or_default();

    let extra = info
        .first()
        .and_then(Value::as_array)
        .and_then(|head| head.get(15));
    let (extra_uid, extra_name, extra_avatar) = match extra {
        Some(value @ Value::Object(_)) => extract_user(value),
        Some(Value::String(text)) => serde_json::from_str::<Value>(text)
            .ok()
            .map(|value| extract_user(&value))
            .unwrap_or_default(),
        _ => Default::default(),
    };

    let username = if extra_name.is_empty() {
        meta_name.to_owned()
    } else {
        extra_name
    };

    Some(DanmakuEvent::Comment {
        comment: CommentEvent {
            kind: CommentKind::Chat,
            uid: extra_uid.or(meta_uid),
            username,
            avatar: extra_avatar,
            message: message.to_owned(),
            timestamp: now_ms(),
            gift_name: None,
            gift_count: None,
            amount: None,
        },
    })
}

fn parse_interact(root: &Value) -> Option<DanmakuEvent> {
    let pb = root.get("data")?.get("pb")?.as_str()?;
    if pb.is_empty() || pb.len() > MAX_PROTOBUF_BASE64_LENGTH {
        return None;
    }

    let bytes = base64::engine::general_purpose::STANDARD.decode(pb).ok()?;
    let interact = InteractWordV2::decode(bytes.as_slice()).ok()?;
    if interact.uname.is_empty() {
        return None;
    }

    Some(DanmakuEvent::Comment {
        comment: CommentEvent {
            kind: CommentKind::Enter,
            uid: (interact.uid > 0).then_some(interact.uid),
            username: interact.uname,
            avatar: String::new(),
            message: "进入直播间".to_owned(),
            timestamp: now_ms(),
            gift_name: None,
            gift_count: None,
            amount: None,
        },
    })
}

fn parse_gift(root: &Value) -> Option<DanmakuEvent> {
    let data = root.get("data")?.as_object()?;

    Some(DanmakuEvent::Comment {
        comment: CommentEvent {
            kind: CommentKind::Gift,
            uid: data.get("uid").and_then(as_u64),
            username: data
                .get("uname")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
            avatar: String::new(),
            message: String::new(),
            timestamp: now_ms(),
            gift_name: data
                .get("giftName")
                .and_then(Value::as_str)
                .map(str::to_owned),
            gift_count: data.get("num").and_then(as_u64),
            amount: None,
        },
    })
}

fn parse_guard_buy(root: &Value) -> Option<DanmakuEvent> {
    let data = root.get("data")?.as_object()?;

    Some(DanmakuEvent::GuardBuy {
        username: data
            .get("username")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        guard_level: data.get("guard_level").and_then(as_u64).unwrap_or(0),
    })
}

fn parse_super_chat(root: &Value) -> Option<DanmakuEvent> {
    let data = root.get("data")?.as_object()?;
    let user_info = data.get("user_info")?.as_object()?;

    Some(DanmakuEvent::Comment {
        comment: CommentEvent {
            kind: CommentKind::Superchat,
            uid: data
                .get("uid")
                .and_then(as_u64)
                .or_else(|| user_info.get("uid").and_then(as_u64)),
            username: user_info
                .get("uname")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
            avatar: user_info
                .get("face")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
            message: data
                .get("message")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
            timestamp: now_ms(),
            gift_name: None,
            gift_count: None,
            amount: data.get("price").and_then(as_u64),
        },
    })
}

fn extract_user(extra: &Value) -> (Option<u64>, String, String) {
    let user = extra.get("user");
    let base = user.and_then(|user| user.get("base"));

    (
        user.and_then(|user| user.get("uid")).and_then(as_u64),
        base.and_then(|base| base.get("name"))
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        base.and_then(|base| base.get("face"))
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
    )
}

/// Walks a mixed object/array path. Array segments are decimal indices.
fn value_at<'a>(value: &'a Value, path: &[&str]) -> Option<&'a Value> {
    let mut current = value;

    for segment in path {
        current = match current {
            Value::Object(map) => map.get(*segment)?,
            Value::Array(items) => items.get(segment.parse::<usize>().ok()?)?,
            _ => return None,
        };
    }

    Some(current)
}

fn number_at(value: &Value, path: &[&str]) -> Option<u64> {
    value_at(value, path).and_then(as_u64)
}

fn as_u64(value: &Value) -> Option<u64> {
    match value {
        Value::Number(number) => number.as_u64(),
        Value::String(text) => text.parse::<u64>().ok(),
        _ => None,
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn parse_value(value: Value) -> Option<DanmakuEvent> {
        parse(&value.to_string())
    }

    #[test]
    fn parses_danmu_message() {
        let payload = json!({
            "cmd": "DANMU_MSG",
            "info": [
                [0, 1, 25, 16777215, 0, 0, 0, "", 0, 0, 0, "", "", 0, 0,
                 {"user": {"uid": 42, "base": {"name": "观众", "face": "https://example/face.jpg"}}}],
                "你好",
                [42, "观众", 0, 0, 0]
            ]
        });

        let DanmakuEvent::Comment { comment } = parse_value(payload).unwrap() else {
            panic!("expected a comment event");
        };

        assert_eq!(comment.kind, CommentKind::Chat);
        assert_eq!(comment.uid, Some(42));
        assert_eq!(comment.username, "观众");
        assert_eq!(comment.avatar, "https://example/face.jpg");
        assert_eq!(comment.message, "你好");
    }

    #[test]
    fn danmu_falls_back_to_info_meta() {
        let payload = json!({
            "cmd": "DANMU_MSG",
            "info": [
                [0, 1, 25, 16777215, 0, 0, 0, "", 0, 0, 0, "", "", 0, 0],
                "兜底",
                [7, "兜底用户", 0, 0, 0]
            ]
        });

        let DanmakuEvent::Comment { comment } = parse_value(payload).unwrap() else {
            panic!("expected a comment event");
        };

        assert_eq!(comment.uid, Some(7));
        assert_eq!(comment.username, "兜底用户");
        assert_eq!(comment.avatar, "");
        assert_eq!(comment.message, "兜底");
    }

    #[test]
    fn danmu_accepts_stringified_extra() {
        let extra = json!({
            "user": {"uid": 9, "base": {"name": "字符串用户", "face": "face.jpg"}}
        })
        .to_string();
        let payload = json!({
            "cmd": "DANMU_MSG",
            "info": [
                [0, 1, 25, 16777215, 0, 0, 0, "", 0, 0, 0, "", "", 0, 0, extra],
                "内容",
                [9, "字符串用户", 0, 0, 0]
            ]
        });

        let DanmakuEvent::Comment { comment } = parse_value(payload).unwrap() else {
            panic!("expected a comment event");
        };

        assert_eq!(comment.username, "字符串用户");
        assert_eq!(comment.avatar, "face.jpg");
    }

    #[test]
    fn parses_interact_word_v2() {
        let interact = InteractWordV2 {
            uid: 7,
            uname: "路人".to_owned(),
        };
        let pb = base64::engine::general_purpose::STANDARD.encode(interact.encode_to_vec());
        let payload = json!({
            "cmd": "INTERACT_WORD_V2",
            "data": {"pb": pb}
        });

        let DanmakuEvent::Comment { comment } = parse_value(payload).unwrap() else {
            panic!("expected a comment event");
        };

        assert_eq!(comment.kind, CommentKind::Enter);
        assert_eq!(comment.uid, Some(7));
        assert_eq!(comment.username, "路人");
        assert_eq!(comment.message, "进入直播间");
    }

    #[test]
    fn parses_room_stats() {
        let watched = parse_value(json!({"cmd": "WATCHED_CHANGE", "data": {"num": 1234}})).unwrap();
        let online =
            parse_value(json!({"cmd": "ONLINE_RANK_COUNT", "data": {"count": 56}})).unwrap();

        assert!(matches!(watched, DanmakuEvent::Watched { watched: 1234 }));
        assert!(matches!(online, DanmakuEvent::Online { online: 56 }));
    }

    #[test]
    fn parses_gift_and_guard_buy() {
        let gift = parse_value(json!({
            "cmd": "SEND_GIFT",
            "data": {"uid": 3, "uname": "送礼人", "giftName": "辣条", "num": 5}
        }))
        .unwrap();
        let guard = parse_value(json!({
            "cmd": "GUARD_BUY",
            "data": {"username": "舰长", "guard_level": 3}
        }))
        .unwrap();

        let DanmakuEvent::Comment { comment } = gift else {
            panic!("expected a comment event");
        };
        assert_eq!(comment.kind, CommentKind::Gift);
        assert_eq!(comment.gift_name.as_deref(), Some("辣条"));
        assert_eq!(comment.gift_count, Some(5));
        assert!(matches!(
            guard,
            DanmakuEvent::GuardBuy {
                username,
                guard_level: 3
            } if username == "舰长"
        ));
    }

    #[test]
    fn serializes_frontend_contract() {
        let guard = DanmakuEvent::GuardBuy {
            username: "舰长".to_owned(),
            guard_level: 3,
        };
        assert_eq!(
            serde_json::to_value(guard).unwrap(),
            json!({"type": "guardBuy", "username": "舰长", "guardLevel": 3})
        );

        let comment = DanmakuEvent::Comment {
            comment: CommentEvent {
                kind: CommentKind::Gift,
                uid: Some(1),
                username: "u".to_owned(),
                avatar: String::new(),
                message: String::new(),
                timestamp: 123,
                gift_name: Some("辣条".to_owned()),
                gift_count: Some(2),
                amount: None,
            },
        };
        assert_eq!(
            serde_json::to_value(comment).unwrap(),
            json!({
                "type": "comment",
                "comment": {
                    "kind": "gift",
                    "uid": 1,
                    "username": "u",
                    "avatar": "",
                    "message": "",
                    "timestamp": 123,
                    "giftName": "辣条",
                    "giftCount": 2
                }
            })
        );
    }

    #[test]
    fn ignores_malformed_and_unknown_payloads() {
        assert!(parse("not json").is_none());
        assert!(parse_value(json!({"cmd": "UNKNOWN"})).is_none());
        assert!(parse_value(json!({"cmd": "DANMU_MSG"})).is_none());
    }
}
