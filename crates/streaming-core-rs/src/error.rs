#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// HTTP 요청 실패. 키가 섞일 수 있어 URL은 제거
    #[error("HTTP request failed: {0}")]
    Http(#[source] reqwest::Error),
    #[error("WebSocket error: {0}")]
    WebSocket(#[source] Box<tokio_tungstenite::tungstenite::Error>),
    #[error("invalid JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("API error (status {status}, code {code:?}): {message}")]
    Api { status: u16, code: Option<i64>, message: String },
    #[error("not logged in: {0}")]
    NotLoggedIn(String),
    #[error("missing credentials: {0}")]
    MissingAuth(String),
    #[error("unauthorized (status {status}): {message}")]
    Unauthorized { status: u16, message: String },
    #[error("not found: {0}")]
    NotFound(String),
    #[error("not live: {0}")]
    NotLive(String),
    /// 서버가 거절함. 결과가 같으므로 재연결 안 함
    #[error("rejected by server: {0}")]
    Rejected(String),
    #[error("unavailable: {0}")]
    Unavailable(String),
    #[error("unexpected data: {0}")]
    Parse(String),
    #[error("invalid argument: {0}")]
    InvalidArgument(String),
    #[error("connection closed")]
    Closed,
}

impl Error {
    /// 재시도해도 소용없는 오류인지.
    pub fn is_fatal(&self) -> bool {
        matches!(
            self,
            Self::Rejected(_)
                | Self::Unauthorized { .. }
                | Self::NotLoggedIn(_)
                | Self::MissingAuth(_)
                | Self::InvalidArgument(_)
        )
    }
}

impl From<reqwest::Error> for Error {
    fn from(error: reqwest::Error) -> Self {
        Self::Http(error.without_url())
    }
}

impl From<tokio_tungstenite::tungstenite::Error> for Error {
    fn from(error: tokio_tungstenite::tungstenite::Error) -> Self {
        Self::WebSocket(Box::new(error))
    }
}

pub type Result<T, E = Error> = std::result::Result<T, E>;
