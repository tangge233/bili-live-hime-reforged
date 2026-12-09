use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CookiePair {
    pub name: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Stream {
    #[serde(rename = "type")]
    pub kind: String,
    pub address: String,
    pub key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Area {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ParentArea {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub list: Vec<Area>,
}

#[allow(dead_code)] // used by the live and relay command layers
impl Stream {
    pub fn security_rank(&self) -> u8 {
        let address = self.address.trim().to_ascii_lowercase();
        if address.starts_with("rtmps://") {
            0
        } else if address.starts_with("srt://") {
            1
        } else if address.starts_with("rtmp://") {
            2
        } else {
            3
        }
    }

    pub fn security_label(&self) -> Option<&'static str> {
        match self.security_rank() {
            0 => Some("TLS"),
            1 => Some("SRT"),
            _ => None,
        }
    }

    pub fn full_url(&self) -> String {
        let address = self.address.trim();
        let key = self.key.trim().trim_start_matches(['?', '&']);
        if key.is_empty() {
            return address.to_owned();
        }
        if address.ends_with('?') || address.ends_with('&') {
            return format!("{address}{key}");
        }

        let separator = if address.contains('?') { '&' } else { '?' };
        format!("{address}{separator}{key}")
    }
}

#[allow(dead_code)] // used by the live and relay command layers
pub fn sort_streams(mut streams: Vec<Stream>) -> Vec<Stream> {
    streams.sort_by(|left, right| {
        left.security_rank()
            .cmp(&right.security_rank())
            .then_with(|| left.kind.cmp(&right.kind))
    });
    streams
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stream(kind: &str, address: &str, key: &str) -> Stream {
        Stream {
            kind: kind.to_owned(),
            address: address.to_owned(),
            key: key.to_owned(),
        }
    }

    #[test]
    fn builds_full_stream_url() {
        assert_eq!(
            stream("rtmp", "rtmp://example.com/live", "abc").full_url(),
            "rtmp://example.com/live?abc"
        );
        assert_eq!(
            stream("rtmp", "rtmp://example.com/live?token=1", "abc").full_url(),
            "rtmp://example.com/live?token=1&abc"
        );
        assert_eq!(
            stream("rtmp", "rtmp://example.com/live?", "?abc").full_url(),
            "rtmp://example.com/live?abc"
        );
        assert_eq!(
            stream("rtmp", "rtmp://example.com/live", "").full_url(),
            "rtmp://example.com/live"
        );
    }

    #[test]
    fn sorts_streams_by_security() {
        let sorted = sort_streams(vec![
            stream("rtmp-1", "rtmp://a", "1"),
            stream("srt", "srt://b", "2"),
            stream("rtmps", "rtmps://c", "3"),
        ]);

        assert_eq!(
            sorted
                .iter()
                .map(|item| item.kind.as_str())
                .collect::<Vec<_>>(),
            vec!["rtmps", "srt", "rtmp-1"]
        );
        assert_eq!(sorted[0].security_label(), Some("TLS"));
        assert_eq!(sorted[1].security_label(), Some("SRT"));
        assert_eq!(sorted[2].security_label(), None);
    }
}
