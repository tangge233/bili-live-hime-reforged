use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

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
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub qrcode_key: String,
}

#[derive(Debug, Deserialize, Default)]
pub struct QrStatusDto {
    #[serde(default)]
    pub code: i64,
}

#[derive(Debug, Deserialize, Default)]
pub struct UserInfoDto {
    #[serde(default)]
    pub mid: u64,
    #[serde(default)]
    pub uname: String,
    #[serde(default)]
    pub face: String,
    #[serde(default)]
    pub wbi_img: WbiImgDto,
}

#[derive(Debug, Deserialize, Default)]
pub struct WbiImgDto {
    #[serde(default)]
    pub img_url: String,
    #[serde(default)]
    pub sub_url: String,
}

#[derive(Debug, Deserialize, Default)]
pub struct RoomIdDto {
    #[serde(default)]
    pub room_id: u64,
}

#[derive(Debug, Deserialize, Default)]
pub struct RoomInfoDto {
    #[serde(default)]
    pub live_status: i64,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub area_id: Id,
    #[serde(default)]
    pub parent_area_id: Id,
    #[serde(default)]
    pub user_cover: String,
    #[serde(default)]
    pub allow_upload_cover_time: u64,
}

#[derive(Debug, Deserialize, Default)]
pub struct MasterInfoDto {
    #[serde(default)]
    pub room_news: RoomNewsDto,
}

#[derive(Debug, Deserialize, Default)]
pub struct RoomNewsDto {
    #[serde(default)]
    pub content: String,
    #[serde(default)]
    pub ctime: String,
}

#[derive(Debug, Deserialize, Default)]
pub struct UploadImageDto {
    #[serde(default)]
    pub location: String,
}

#[derive(Debug, Deserialize, Default)]
pub struct PreLiveInfoDto {
    #[serde(default)]
    pub audit_info: Option<AuditInfoDto>,
}

#[derive(Debug, Deserialize, Default)]
pub struct AuditInfoDto {
    #[serde(default)]
    pub audit_title_status: i64,
    #[serde(default)]
    pub audit_title_reason: String,
}

#[derive(Debug, Deserialize, Default)]
pub struct ParentAreaDto {
    #[serde(default)]
    pub id: Id,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub list: Vec<AreaDto>,
}

#[derive(Debug, Deserialize, Default)]
pub struct AreaDto {
    #[serde(default)]
    pub id: Id,
    #[serde(default)]
    pub name: String,
}

#[derive(Debug, Deserialize, Default)]
pub struct RoomTokenDto {
    #[serde(default)]
    pub token: String,
}

#[derive(Debug, Deserialize, Default)]
pub struct LiveVersionDto {
    #[serde(default)]
    pub curr_version: String,
    #[serde(default)]
    pub build: u64,
}

#[derive(Debug, Deserialize, Default)]
pub struct StartLiveResponse {
    #[serde(default)]
    pub code: i64,
    #[serde(default)]
    pub message: String,
    #[serde(default)]
    pub data: Option<StartLiveData>,
}

#[derive(Debug, Deserialize, Default)]
pub struct StartLiveData {
    #[serde(default)]
    pub qr: String,
    #[serde(default)]
    pub rtmp: Option<RtmpDto>,
    #[serde(default)]
    pub protocols: Vec<ProtocolDto>,
}

#[derive(Debug, Deserialize, Default)]
pub struct RtmpDto {
    #[serde(default)]
    pub addr: String,
    #[serde(default)]
    pub code: String,
}

#[derive(Debug, Deserialize, Default)]
pub struct ProtocolDto {
    #[serde(default)]
    pub protocol: String,
    #[serde(default)]
    pub addr: String,
    #[serde(default)]
    pub code: String,
}

#[derive(Debug, Deserialize, Default)]
pub struct PageDto {
    #[serde(default)]
    pub total_page: i64,
}

#[derive(Debug, Deserialize, Default)]
pub struct RoomAdminsResponse {
    #[serde(default)]
    pub page: PageDto,
    #[serde(default)]
    pub data: Option<Vec<AdminDto>>,
    #[serde(default)]
    pub max_room_anchors_number: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AdminDto {
    #[serde(default)]
    pub uid: u64,
    #[serde(default)]
    pub uname: String,
    #[serde(default)]
    pub face: String,
    #[serde(default)]
    pub ctime: String,
}

#[derive(Debug, Deserialize, Default)]
pub struct SilentUserPage {
    #[serde(default)]
    pub data: Option<Vec<SilentUserDto>>,
    #[serde(default)]
    pub total: i64,
    #[serde(default)]
    pub total_page: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SilentUserDto {
    #[serde(default)]
    pub tuid: u64,
    #[serde(default)]
    pub tname: String,
    #[serde(default)]
    pub uid: u64,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub ctime: String,
    #[serde(default)]
    pub face: String,
    #[serde(default)]
    pub block_end_time: String,
}

#[derive(Debug, Deserialize, Default)]
pub struct SearchUserResponse {
    #[serde(default)]
    pub items: Vec<SearchUserDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SearchUserDto {
    #[serde(default)]
    pub uid: u64,
    #[serde(default)]
    pub uname: String,
    #[serde(default)]
    pub face: String,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct RoomSilentDto {
    #[serde(rename = "type", default)]
    pub kind: String,
    #[serde(default)]
    pub level: u64,
    #[serde(default)]
    pub second: u64,
    #[serde(default)]
    pub expire_time: u64,
    #[serde(default)]
    pub minute: u64,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct KeywordListDto {
    #[serde(default)]
    pub keyword_list: Vec<KeywordDto>,
    #[serde(default)]
    pub max_limit: u64,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct KeywordDto {
    #[serde(default)]
    pub keyword: String,
}

#[derive(Debug, Deserialize, Default)]
pub struct ContributionRankDto {
    #[serde(default)]
    pub item: Option<Vec<ContributionRankItemDto>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ContributionRankItemDto {
    #[serde(default)]
    pub uid: u64,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub face: String,
    #[serde(default)]
    pub rank: u64,
    #[serde(default)]
    pub score: u64,
    #[serde(default)]
    pub wealth_level: u64,
    #[serde(default)]
    pub medal_info: Value,
}
