use std::sync::Arc;

use crate::http::{ApiKey, BaseUrls, Http, NaverCookies, OAuthTokens};
use crate::{Categories, Channels, Chats, Lives, OAuth, Restrictions, Result, Sessions, Users};

/// 진입점. 복제해도 토큰 공유
#[derive(Debug, Clone)]
pub struct Chzzk {
    pub(crate) http: Arc<Http>,
}

/// [`Chzzk`] 설정. 아무것도 넣지 않으면 익명
#[derive(Debug, Default)]
pub struct ChzzkBuilder {
    api_key: Option<ApiKey>,
    cookies: Option<NaverCookies>,
    tokens: Option<OAuthTokens>,
    base_urls: BaseUrls,
}

impl ChzzkBuilder {
    pub fn api_key(
        mut self,
        client_id: impl Into<String>,
        client_secret: impl Into<String>,
    ) -> Self {
        self.api_key =
            Some(ApiKey { client_id: client_id.into(), client_secret: client_secret.into() });
        self
    }

    /// 네이버 로그인 쿠키 `NID_AUT`, `NID_SES`.
    pub fn cookies(mut self, nid_aut: impl Into<String>, nid_ses: impl Into<String>) -> Self {
        self.cookies = Some(NaverCookies { nid_aut: nid_aut.into(), nid_ses: nid_ses.into() });
        self
    }

    /// 발급받은 OAuth 토큰. 리프레시 토큰과 API 키가 있으면 자동 갱신
    pub fn oauth(mut self, access_token: impl Into<String>, refresh_token: Option<String>) -> Self {
        self.tokens = Some(OAuthTokens {
            access_token: access_token.into(),
            refresh_token,
            expires_in: None,
        });
        self
    }

    #[doc(hidden)]
    pub fn base_urls(mut self, api: &str, game_api: &str, open_api: &str) -> Self {
        self.base_urls = BaseUrls { api: api.into(), game: game_api.into(), open: open_api.into() };
        self
    }

    pub fn build(self) -> Result<Chzzk> {
        let http = Http::new(self.api_key, self.cookies, self.tokens, self.base_urls)?;
        Ok(Chzzk { http: Arc::new(http) })
    }
}

impl Chzzk {
    pub fn builder() -> ChzzkBuilder {
        ChzzkBuilder::default()
    }

    pub fn anonymous() -> Result<Self> {
        Self::builder().build()
    }

    pub fn is_anonymous(&self) -> bool {
        self.http.is_anonymous()
    }

    /// 현재 토큰. 자동 갱신 시 바뀌므로 저장할 때는 이 값 사용
    pub fn oauth_tokens(&self) -> Option<OAuthTokens> {
        self.http.tokens()
    }

    pub fn channels(&self) -> Channels<'_> {
        Channels(&self.http)
    }
    pub fn lives(&self) -> Lives<'_> {
        Lives(&self.http)
    }
    pub fn categories(&self) -> Categories<'_> {
        Categories(&self.http)
    }
    pub fn chats(&self) -> Chats<'_> {
        Chats(&self.http)
    }
    pub fn restrictions(&self) -> Restrictions<'_> {
        Restrictions(&self.http)
    }
    pub fn sessions(&self) -> Sessions<'_> {
        Sessions(&self.http)
    }
    pub fn users(&self) -> Users<'_> {
        Users(&self.http)
    }
    pub fn oauth(&self) -> OAuth<'_> {
        OAuth(&self.http)
    }
}
