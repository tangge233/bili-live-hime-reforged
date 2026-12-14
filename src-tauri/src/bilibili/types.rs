use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

/// Many Bilibili fields are present but explicitly `null`. `serde(default)` only
/// covers missing fields, so use this to map null to the type's default too.
fn null_to_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Default + Deserialize<'de>,
{
    Ok(Option::<T>::deserialize(deserializer)?.unwrap_or_default())
}

/// Bilibili returns ids as numbers in some endpoints and as strings in others.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Id(pub String);

impl<'de> Deserialize<'de> for Id {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = Value::deserialize(deserializer)?;
        match value {
            Value::String(text) => Ok(Self(text)),
            Value::Number(number) => Ok(Self(number.to_string())),
            Value::Null => Ok(Self::default()),
            _ => Err(D::Error::custom("area id must be a string or number")),
        }
    }
}

#[derive(Debug, Deserialize, Default)]
pub struct QrGenerateDto {
    #[serde(default, deserialize_with = "null_to_default")]
    pub url: String,
    #[serde(default, deserialize_with = "null_to_default")]
    pub qrcode_key: String,
}

#[derive(Debug, Deserialize, Default)]
pub struct QrStatusDto {
    #[serde(default, deserialize_with = "null_to_default")]
    pub code: i64,
}

#[derive(Debug, Deserialize, Default)]
pub struct UserInfoDto {
    #[serde(default, deserialize_with = "null_to_default")]
    pub mid: u64,
    #[serde(default, deserialize_with = "null_to_default")]
    pub uname: String,
    #[serde(default, deserialize_with = "null_to_default")]
    pub face: String,
    #[serde(default, deserialize_with = "null_to_default")]
    pub wbi_img: WbiImgDto,
}

#[derive(Debug, Deserialize, Default)]
pub struct WbiImgDto {
    #[serde(default, deserialize_with = "null_to_default")]
    pub img_url: String,
    #[serde(default, deserialize_with = "null_to_default")]
    pub sub_url: String,
}

#[derive(Debug, Deserialize, Default)]
pub struct RoomIdDto {
    #[serde(default, deserialize_with = "null_to_default")]
    pub room_id: u64,
}

#[derive(Debug, Deserialize, Default)]
pub struct RoomInfoDto {
    #[serde(default, deserialize_with = "null_to_default")]
    pub live_status: i64,
    #[serde(default, deserialize_with = "null_to_default")]
    pub title: String,
    #[serde(default)]
    pub area_id: Id,
    #[serde(default)]
    pub parent_area_id: Id,
    #[serde(default, deserialize_with = "null_to_default")]
    pub user_cover: String,
}

#[derive(Debug, Deserialize, Default)]
pub struct MasterInfoDto {
    #[serde(default, deserialize_with = "null_to_default")]
    pub room_news: RoomNewsDto,
}

#[derive(Debug, Deserialize, Default)]
pub struct RoomNewsDto {
    #[serde(default, deserialize_with = "null_to_default")]
    pub content: String,
}

#[derive(Debug, Deserialize, Default)]
pub struct UploadImageDto {
    #[serde(default, deserialize_with = "null_to_default")]
    pub location: String,
}

#[derive(Debug, Deserialize, Default)]
pub struct ParentAreaDto {
    #[serde(default)]
    pub id: Id,
    #[serde(default, deserialize_with = "null_to_default")]
    pub name: String,
    #[serde(default, deserialize_with = "null_to_default")]
    pub list: Vec<AreaDto>,
}

#[derive(Debug, Deserialize, Default)]
pub struct AreaDto {
    #[serde(default)]
    pub id: Id,
    #[serde(default, deserialize_with = "null_to_default")]
    pub name: String,
}

#[derive(Debug, Deserialize, Default)]
pub struct RoomTokenDto {
    #[serde(default, deserialize_with = "null_to_default")]
    pub token: String,
}

#[derive(Debug, Deserialize, Default)]
pub struct LiveVersionDto {
    #[serde(default, deserialize_with = "null_to_default")]
    pub curr_version: String,
    #[serde(default, deserialize_with = "null_to_default")]
    pub build: u64,
}

#[derive(Debug, Deserialize, Default)]
pub struct StartLiveResponse {
    #[serde(default, deserialize_with = "null_to_default")]
    pub code: i64,
    #[serde(default, deserialize_with = "null_to_default")]
    pub message: String,
    #[serde(default)]
    pub data: Option<StartLiveData>,
}

#[derive(Debug, Deserialize, Default)]
pub struct StartLiveData {
    #[serde(default, deserialize_with = "null_to_default")]
    pub qr: String,
    #[serde(default)]
    pub rtmp: Option<RtmpDto>,
    #[serde(default)]
    pub protocols: Option<Vec<ProtocolDto>>,
}

#[derive(Debug, Deserialize, Default)]
pub struct RtmpDto {
    #[serde(default, deserialize_with = "null_to_default")]
    pub addr: String,
    #[serde(default, deserialize_with = "null_to_default")]
    pub code: String,
}

#[derive(Debug, Deserialize, Default)]
pub struct ProtocolDto {
    #[serde(default, deserialize_with = "null_to_default")]
    pub protocol: String,
    #[serde(default, deserialize_with = "null_to_default")]
    pub addr: String,
    #[serde(default, deserialize_with = "null_to_default")]
    pub code: String,
}

#[derive(Debug, Deserialize, Default)]
pub struct PageDto {
    #[serde(default, deserialize_with = "null_to_default")]
    pub total_page: i64,
}

#[derive(Debug, Deserialize, Default)]
pub struct RoomAdminsResponse {
    #[serde(default, deserialize_with = "null_to_default")]
    pub page: PageDto,
    #[serde(default)]
    pub data: Option<Vec<AdminDto>>,
    #[serde(default, deserialize_with = "null_to_default")]
    pub max_room_anchors_number: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AdminDto {
    #[serde(default, deserialize_with = "null_to_default")]
    pub uid: u64,
    #[serde(default, deserialize_with = "null_to_default")]
    pub uname: String,
    #[serde(default, deserialize_with = "null_to_default")]
    pub face: String,
    #[serde(default, deserialize_with = "null_to_default")]
    pub ctime: String,
}

#[derive(Debug, Deserialize, Default)]
pub struct SilentUserPage {
    #[serde(default)]
    pub data: Option<Vec<SilentUserDto>>,
    #[serde(default, deserialize_with = "null_to_default")]
    pub total: i64,
    #[serde(default, deserialize_with = "null_to_default")]
    pub total_page: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SilentUserDto {
    #[serde(default, deserialize_with = "null_to_default")]
    pub tuid: u64,
    #[serde(default, deserialize_with = "null_to_default")]
    pub tname: String,
    #[serde(default, deserialize_with = "null_to_default")]
    pub uid: u64,
    #[serde(default, deserialize_with = "null_to_default")]
    pub name: String,
    #[serde(default, deserialize_with = "null_to_default")]
    pub ctime: String,
    #[serde(default, deserialize_with = "null_to_default")]
    pub face: String,
    #[serde(
        default,
        alias = "block_end_time",
        deserialize_with = "null_to_default"
    )]
    pub block_end_time: String,
}

#[derive(Debug, Deserialize, Default)]
pub struct SearchUserResponse {
    #[serde(default, deserialize_with = "null_to_default")]
    pub items: Vec<SearchUserDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SearchUserDto {
    #[serde(default, deserialize_with = "null_to_default")]
    pub uid: u64,
    #[serde(default, deserialize_with = "null_to_default")]
    pub uname: String,
    #[serde(default, deserialize_with = "null_to_default")]
    pub face: String,
}

#[derive(Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct RoomSilentDto {
    #[serde(rename = "type", default, deserialize_with = "null_to_default")]
    pub kind: String,
    #[serde(default, deserialize_with = "null_to_default")]
    pub level: u64,
    #[serde(default, deserialize_with = "null_to_default")]
    pub second: u64,
    #[serde(default, alias = "expire_time", deserialize_with = "null_to_default")]
    pub expire_time: u64,
    #[serde(default, deserialize_with = "null_to_default")]
    pub minute: u64,
}

#[derive(Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct KeywordListDto {
    #[serde(default, alias = "keyword_list", deserialize_with = "null_to_default")]
    pub keyword_list: Vec<KeywordDto>,
    #[serde(default, alias = "max_limit", deserialize_with = "null_to_default")]
    pub max_limit: u64,
}

#[derive(Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct KeywordDto {
    #[serde(default, deserialize_with = "null_to_default")]
    pub keyword: String,
}

#[derive(Debug, Deserialize, Default)]
pub struct ContributionRankDto {
    #[serde(default)]
    pub item: Option<Vec<ContributionRankItemDto>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ContributionRankItemDto {
    #[serde(default, deserialize_with = "null_to_default")]
    pub uid: u64,
    #[serde(default, deserialize_with = "null_to_default")]
    pub name: String,
    #[serde(default, deserialize_with = "null_to_default")]
    pub face: String,
    #[serde(default, deserialize_with = "null_to_default")]
    pub rank: u64,
    #[serde(default, deserialize_with = "null_to_default")]
    pub score: u64,
    #[serde(default, alias = "wealth_level", deserialize_with = "null_to_default")]
    pub wealth_level: u64,
    #[serde(default, alias = "medal_info", deserialize_with = "null_to_default")]
    pub medal_info: Value,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn tolerates_null_fields_in_api_responses() {
        let start: StartLiveResponse = serde_json::from_value(json!({
            "code": 60043,
            "message": null,
            "data": { "qr": null, "rtmp": null, "protocols": null }
        }))
        .unwrap();
        assert_eq!(start.code, 60043);
        assert!(start.message.is_empty());
        let data = start.data.unwrap();
        assert!(data.qr.is_empty());
        assert!(data.protocols.is_none());

        let area: ParentAreaDto =
            serde_json::from_value(json!({"id": null, "name": null, "list": null})).unwrap();
        assert!(area.list.is_empty());

        let keywords: KeywordListDto =
            serde_json::from_value(json!({"keyword_list": null, "max_limit": null})).unwrap();
        assert!(keywords.keyword_list.is_empty());

        let master: MasterInfoDto = serde_json::from_value(json!({"room_news": null})).unwrap();
        assert!(master.room_news.content.is_empty());

        let admins: RoomAdminsResponse = serde_json::from_value(json!({
            "page": {"total_page": null},
            "data": null,
            "max_room_anchors_number": null
        }))
        .unwrap();
        assert_eq!(admins.page.total_page, 0);
    }

    #[test]
    fn serializes_frontend_dtos_in_camel_case() {
        let silent: SilentUserDto = serde_json::from_value(json!({
            "tuid": 1,
            "tname": "t",
            "uid": 2,
            "name": "n",
            "ctime": "c",
            "face": "f",
            "block_end_time": "2026"
        }))
        .unwrap();
        let value = serde_json::to_value(&silent).unwrap();
        assert_eq!(value["blockEndTime"], "2026");

        let keywords: KeywordListDto = serde_json::from_value(json!({
            "keyword_list": [{"keyword": "x"}],
            "max_limit": 10
        }))
        .unwrap();
        let value = serde_json::to_value(&keywords).unwrap();
        assert_eq!(value["maxLimit"], 10);
        assert_eq!(value["keywordList"][0]["keyword"], "x");

        let rank: ContributionRankItemDto = serde_json::from_value(json!({
            "uid": 1,
            "wealth_level": 5,
            "medal_info": {"medal_name": "m"}
        }))
        .unwrap();
        let value = serde_json::to_value(&rank).unwrap();
        assert_eq!(value["wealthLevel"], 5);
        assert_eq!(value["medalInfo"]["medal_name"], "m");
    }
}
