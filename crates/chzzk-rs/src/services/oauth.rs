use serde_json::json;

use crate::http::{Auth, Http, OAuthTokens};
use crate::{Error, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenType {
    Access,
    Refresh,
}

/// 공식 OAuth. 개발자 센터에 Redirect URL 등록 필요
#[derive(Debug)]
pub struct OAuth<'a>(pub(crate) &'a Http);

impl OAuth<'_> {
    pub fn authorize_url(&self, redirect_uri: &str, state: &str) -> Result<String> {
        let key = self.0.require_api_key("build the authorize url")?;
        let url = url::Url::parse_with_params(
            "https://chzzk.naver.com/account-interlock",
            [("clientId", key.client_id.as_str()), ("redirectUri", redirect_uri), ("state", state)],
        )
        .map_err(|e| Error::InvalidArgument(e.to_string()))?;
        Ok(url.into())
    }

    /// 콜백의 `code`를 토큰으로 바꿔 이 클라이언트에 설정
    pub async fn exchange_code(&self, code: &str, state: &str) -> Result<OAuthTokens> {
        let tokens = self
            .0
            .issue_token(
                "authorization_code",
                "exchange the authorization code",
                &[("code", code), ("state", state)],
            )
            .await?;
        self.0.set_tokens(Some(tokens.clone()));
        Ok(tokens)
    }

    pub async fn refresh(&self) -> Result<OAuthTokens> {
        let current = self.0.tokens().ok_or_else(|| Error::NotLoggedIn("no token".into()))?;
        if current.refresh_token.is_none() {
            return Err(Error::MissingAuth("no refresh token".into()));
        }
        self.0.require_api_key("refresh the token")?;
        self.0.refresh(&current.access_token).await?;
        self.0.tokens().ok_or_else(|| Error::NotLoggedIn("logged out while refreshing".into()))
    }

    pub async fn revoke(&self, token: &str, kind: TokenType) -> Result<()> {
        let key = self.0.require_api_key("revoke the token")?;
        let body = json!({
            "clientId": key.client_id,
            "clientSecret": key.client_secret,
            "token": token,
            "tokenTypeHint": match kind {
                TokenType::Access => "access_token",
                TokenType::Refresh => "refresh_token",
            },
        });
        let url = format!("{}/auth/v1/token/revoke", self.0.base.open);
        self.0.post(&url, body, Auth::NoBearer).await?;
        Ok(())
    }

    pub async fn logout(&self) -> Result<()> {
        let Some(current) = self.0.tokens() else { return Ok(()) };
        self.revoke(&current.access_token, TokenType::Access).await?;
        self.0.set_tokens(None);
        Ok(())
    }
}

#[cfg(feature = "oauth-login")]
mod login {
    use std::time::Duration;

    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::{TcpListener, TcpStream};
    use tokio::time::timeout;

    use super::*;

    const SUCCESS: &str = "<html><body><h3>로그인 완료! 앱으로 돌아가기</h3></body></html>";
    const FAILURE: &str = "<html><body><h3>로그인 실패. 다시 시도 필요</h3></body></html>";

    impl OAuth<'_> {
        /// 임시 로컬 서버로 승인을 받아 로그인 (개발·CLI용).
        ///
        /// `on_url`로 받은 주소를 브라우저에서 열기. 승인 제한 시간 5분
        pub async fn login(
            &self,
            redirect_uri: &str,
            on_url: impl FnOnce(&str),
        ) -> Result<OAuthTokens> {
            let mut bytes = [0u8; 16];
            getrandom::fill(&mut bytes).map_err(|e| Error::Unavailable(e.to_string()))?;
            let state: String = bytes.iter().map(|b| format!("{b:02x}")).collect();

            let redirect =
                url::Url::parse(redirect_uri).map_err(|e| Error::InvalidArgument(e.to_string()))?;
            let port = redirect
                .port()
                .ok_or_else(|| Error::InvalidArgument("redirect_uri must include a port".into()))?;
            let authorize = self.authorize_url(redirect_uri, &state)?;

            let listener = TcpListener::bind(("127.0.0.1", port))
                .await
                .map_err(|e| Error::Unavailable(format!("can't listen on port {port}: {e}")))?;
            on_url(&authorize);
            let code =
                timeout(Duration::from_secs(300), wait_for_code(&listener, &redirect, &state))
                    .await
                    .map_err(|_| {
                        Error::Unavailable("timed out waiting for authorization".into())
                    })??;
            self.exchange_code(&code, &state).await
        }
    }

    async fn wait_for_code(
        listener: &TcpListener,
        redirect: &url::Url,
        state: &str,
    ) -> Result<String> {
        loop {
            let (mut stream, _) =
                listener.accept().await.map_err(|e| Error::Unavailable(e.to_string()))?;
            // 아무것도 보내지 않는 연결이 로그인을 막는 것 방지
            let Ok(Some(target)) =
                timeout(Duration::from_secs(5), request_target(&mut stream)).await
            else {
                continue;
            };
            let Ok(url) = redirect.join(&target) else { continue };
            if url.path() != redirect.path() {
                respond(&mut stream, "404 Not Found", FAILURE).await;
                continue;
            }
            let param = |name: &str| {
                url.query_pairs().find(|(k, _)| k == name).map(|(_, v)| v.into_owned())
            };
            // state가 다른 콜백은 무시하고 계속 대기
            if param("state").as_deref() != Some(state) {
                respond(&mut stream, "403 Forbidden", FAILURE).await;
            } else if let Some(error) = param("error") {
                respond(&mut stream, "400 Bad Request", FAILURE).await;
                return Err(Error::Rejected(format!("authorization failed: {error}")));
            } else if let Some(code) = param("code") {
                respond(&mut stream, "200 OK", SUCCESS).await;
                return Ok(code);
            } else {
                respond(&mut stream, "400 Bad Request", FAILURE).await;
            }
        }
    }

    async fn request_target(stream: &mut TcpStream) -> Option<String> {
        let mut request = Vec::new();
        let mut buffer = [0u8; 1024];
        while !request.windows(4).any(|w| w == b"\r\n\r\n") && request.len() < 16 * 1024 {
            let n = stream.read(&mut buffer).await.ok()?;
            if n == 0 {
                break;
            }
            request.extend_from_slice(&buffer[..n]);
        }
        String::from_utf8_lossy(&request).split_whitespace().nth(1).map(Into::into)
    }

    async fn respond(stream: &mut TcpStream, status: &str, html: &str) {
        let response = format!(
            "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\n\
             Content-Length: {}\r\nConnection: close\r\n\r\n{html}",
            html.len()
        );
        let _ = stream.write_all(response.as_bytes()).await;
    }
}
