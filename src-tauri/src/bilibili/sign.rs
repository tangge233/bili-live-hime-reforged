use std::collections::BTreeMap;
use std::time::{SystemTime, UNIX_EPOCH};

use md5::{Digest, Md5};
use percent_encoding::{AsciiSet, NON_ALPHANUMERIC};

const APP_KEY: &str = "aae92bc66f3edfab";
const APP_SECRET: &str = "af125a0d5279fd576c1b4418a3e8276d";

const MIXIN_KEY_ENC_TAB: [usize; 64] = [
    46, 47, 18, 2, 53, 8, 23, 32, 15, 50, 10, 31, 58, 3, 45, 35, 27, 43, 5, 49, 33, 9, 42, 19, 29,
    28, 14, 39, 12, 38, 41, 13, 37, 48, 7, 16, 24, 55, 40, 61, 26, 17, 0, 1, 60, 51, 30, 4, 22, 25,
    54, 21, 56, 59, 6, 63, 57, 62, 11, 36, 20, 34, 44, 52,
];

/// Matches encodeURIComponent after the WBI filter strips !'()*.
const ENCODE_URI_COMPONENT: AsciiSet = NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'_')
    .remove(b'.')
    .remove(b'~');

pub fn md5_hex(input: &str) -> String {
    use std::fmt::Write as _;

    let digest = Md5::digest(input.as_bytes());
    let mut hex = String::with_capacity(32);
    for byte in digest {
        let _ = write!(hex, "{byte:02x}");
    }
    hex
}

pub fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

fn mixin_key(img_key: &str, sub_key: &str) -> String {
    let combined = format!("{img_key}{sub_key}");
    let bytes = combined.as_bytes();

    MIXIN_KEY_ENC_TAB
        .iter()
        .filter_map(|&index| bytes.get(index))
        .map(|&byte| byte as char)
        .take(32)
        .collect()
}

fn encode_component(value: &str) -> String {
    percent_encoding::utf8_percent_encode(value, &ENCODE_URI_COMPONENT).to_string()
}

fn filter_wbi_value(value: &str) -> String {
    value.replace(['!', '\'', '(', ')', '*'], "")
}

/// Signs query parameters with WBI at a fixed timestamp.
pub fn enc_wbi_at(
    params: &BTreeMap<String, String>,
    img_key: &str,
    sub_key: &str,
    timestamp: u64,
) -> String {
    let mut params = params.clone();
    params.insert("wts".to_owned(), timestamp.to_string());

    let query = params
        .iter()
        .map(|(key, value)| {
            format!(
                "{}={}",
                encode_component(key),
                encode_component(&filter_wbi_value(value))
            )
        })
        .collect::<Vec<_>>()
        .join("&");

    let signature = md5_hex(&format!("{query}{}", mixin_key(img_key, sub_key)));
    format!("{query}&w_rid={signature}")
}

/// Signs query parameters with the current WBI timestamp.
pub fn enc_wbi(params: &BTreeMap<String, String>, img_key: &str, sub_key: &str) -> String {
    enc_wbi_at(params, img_key, sub_key, now_secs())
}

/// Signs a form body with the app key, matching URLSearchParams ordering.
pub fn app_sign(params: &BTreeMap<String, String>) -> String {
    let mut params = params.clone();
    params.insert("appkey".to_owned(), APP_KEY.to_owned());

    let query = url::form_urlencoded::Serializer::new(String::new())
        .extend_pairs(params.iter())
        .finish();

    let signature = md5_hex(&format!("{query}{APP_SECRET}"));
    format!("{query}&sign={signature}")
}

#[cfg(test)]
mod tests {
    use super::*;

    const IMG_KEY: &str = "7cd084941338484aae1ad9425b84077c";
    const SUB_KEY: &str = "4932caff0ff746eab6f01bf08b70ac45";

    fn params(values: &[(&str, &str)]) -> BTreeMap<String, String> {
        values
            .iter()
            .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
            .collect()
    }

    #[test]
    fn computes_wbi_signature() {
        let query = enc_wbi_at(
            &params(&[("id", "1017"), ("type", "0")]),
            IMG_KEY,
            SUB_KEY,
            1_700_000_000,
        );

        assert_eq!(
            query,
            "id=1017&type=0&wts=1700000000&w_rid=2b49aaafd2d3b051e529b4cc89bff3ec"
        );
    }

    #[test]
    fn strips_wbi_special_characters() {
        let query = enc_wbi_at(
            &params(&[("keyword", "a!b'c(d)e*f")]),
            IMG_KEY,
            SUB_KEY,
            1_700_000_000,
        );

        assert!(query.starts_with("keyword=abcdef&wts=1700000000&w_rid="));
    }

    #[test]
    fn computes_app_signature() {
        let signed = app_sign(&params(&[("room_id", "12345"), ("platform", "pc_link")]));

        assert_eq!(
            signed,
            "appkey=aae92bc66f3edfab&platform=pc_link&room_id=12345&sign=2dc4eaee468d8dd82bfd6ba053a6398b"
        );
    }

    #[test]
    fn mixin_key_uses_first_32_characters() {
        assert_eq!(
            mixin_key(IMG_KEY, SUB_KEY),
            "ea1db124af3c7062474693fa704f4ff8"
        );
    }
}
