use serde_json::{Value, json};

/// A refusal the other side can act on. `code` is stable; `message` says what to do instead.
#[derive(Clone, Debug, PartialEq)]
pub struct Error {
    pub code: String,
    pub message: String,
    pub retry_ms: Option<u64>,
}

impl Error {
    pub fn new(code: &str, message: impl Into<String>) -> Self {
        Self { code: code.into(), message: message.into(), retry_ms: None }
    }
    pub(crate) fn retry(mut self, ms: u64) -> Self {
        self.retry_ms = Some(ms);
        self
    }
    pub fn to_json(&self) -> Value {
        let mut v = json!({ "code": self.code, "message": self.message });
        if let Some(ms) = self.retry_ms {
            v["retry_ms"] = ms.into();
        }
        v
    }
    pub(crate) fn from_json(v: &Value) -> Self {
        Self {
            code: v["code"].as_str().unwrap_or("unknown").into(),
            message: v["message"].as_str().unwrap_or("the plugin gave no reason").into(),
            retry_ms: v["retry_ms"].as_u64(),
        }
    }
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}
impl std::error::Error for Error {}
