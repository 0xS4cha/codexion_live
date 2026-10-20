use serde::{Deserialize, Serialize};

#[derive(Serialize, Debug, Clone, PartialEq)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum ServerMessage {
    Meta {
        version: String,
        command: Option<String>,
        exec: bool,
    },
    Lines {
        lines: Vec<String>,
    },
    Reset,
    Eof {
        code: Option<i32>,
        signal: Option<i32>,
    },
}

impl ServerMessage {
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|_| String::from("{\"type\":\"reset\"}"))
    }
}

#[derive(Deserialize, Debug, Clone, PartialEq)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum ClientMessage {
    Rerun,
}

impl ClientMessage {
    pub fn parse(raw: &str) -> Option<Self> {
        serde_json::from_str(raw).ok()
    }
}

pub fn leading_timestamp(line: &str) -> Option<i64> {
    line.split_whitespace().next()?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_tagged_messages() {
        assert_eq!(ServerMessage::Reset.to_json(), r#"{"type":"reset"}"#);
        assert_eq!(
            ServerMessage::Lines {
                lines: vec!["0 1 is compiling".into()]
            }
            .to_json(),
            r#"{"type":"lines","lines":["0 1 is compiling"]}"#
        );
        assert_eq!(
            ServerMessage::Eof {
                code: Some(1),
                signal: None
            }
            .to_json(),
            r#"{"type":"eof","code":1,"signal":null}"#
        );
        let meta = ServerMessage::Meta {
            version: "1.3.0".into(),
            command: Some("./codexion 4".into()),
            exec: true,
        }
        .to_json();
        assert!(meta.starts_with(r#"{"type":"meta""#));
        assert!(meta.contains(r#""exec":true"#));
    }

    #[test]
    fn parses_client_messages() {
        assert_eq!(
            ClientMessage::parse(r#"{"type":"rerun"}"#),
            Some(ClientMessage::Rerun)
        );
        assert_eq!(ClientMessage::parse(r#"{"type":"unknown"}"#), None);
        assert_eq!(ClientMessage::parse("not json"), None);
    }

    #[test]
    fn extracts_leading_timestamp() {
        assert_eq!(leading_timestamp("120 3 is debugging"), Some(120));
        assert_eq!(leading_timestamp("  7 1 has taken a dongle"), Some(7));
        assert_eq!(leading_timestamp("hello world"), None);
        assert_eq!(leading_timestamp(""), None);
    }
}
