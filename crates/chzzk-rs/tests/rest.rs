use chzzk_rs::{Chzzk, ChzzkBuilder, Error};
use serde_json::json;
use wiremock::matchers::{header, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn builder(server: &MockServer) -> ChzzkBuilder {
    let uri = server.uri();
    Chzzk::builder().base_urls(&uri, &uri, &uri)
}

fn ok(content: serde_json::Value) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(json!({ "code": 200, "content": content }))
}

#[tokio::test]
async fn reads_channel_and_reports_missing() {
    let server = MockServer::start().await;
    Mock::given(path("/service/v1/channels/abc"))
        .respond_with(ok(json!({ "channelId": "abc", "channelName": "테스트",
            "followerCount": "3", "openLive": true, "channelImageUrl": null, "new": 1 })))
        .mount(&server)
        .await;
    Mock::given(path("/service/v1/channels/none"))
        .respond_with(ok(json!(null)))
        .mount(&server)
        .await;

    let chzzk = builder(&server).build().unwrap();
    let channel = chzzk.channels().get("abc").await.unwrap();
    assert_eq!((channel.follower_count, channel.is_live), (3, true));
    assert!(matches!(chzzk.channels().get("none").await, Err(Error::NotFound(_))));
    assert!(matches!(chzzk.channels().get("../x").await, Err(Error::InvalidArgument(_))));
}

#[tokio::test]
async fn refreshes_the_token_once_on_401() {
    let server = MockServer::start().await;
    Mock::given(path("/open/v1/users/me"))
        .and(header("authorization", "Bearer old"))
        .respond_with(ResponseTemplate::new(401))
        .mount(&server)
        .await;
    Mock::given(path("/open/v1/users/me"))
        .and(header("authorization", "Bearer new"))
        .respond_with(ok(json!({ "channelId": "c1", "nickname": "nick" })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/auth/v1/token"))
        .respond_with(ok(json!({ "accessToken": "new", "expiresIn": "86400" })))
        .expect(1)
        .mount(&server)
        .await;

    let chzzk =
        builder(&server).api_key("id", "secret").oauth("old", Some("r1".into())).build().unwrap();
    assert_eq!(chzzk.users().me().await.unwrap().user_id.as_deref(), Some("c1"));
    let tokens = chzzk.oauth_tokens().unwrap();
    assert_eq!(tokens.refresh_token.as_deref(), Some("r1"));
    assert_eq!(tokens.expires_in, Some(86400));
}

#[tokio::test]
async fn pages_and_guards() {
    let server = MockServer::start().await;
    Mock::given(path("/open/v1/lives"))
        .and(query_param("size", "10"))
        .and(header("client-id", "id"))
        .respond_with(ok(json!({ "data": [{ "liveId": 1, "categoryType": "NEW" }],
            "page": { "next": "abc" } })))
        .mount(&server)
        .await;

    let chzzk = builder(&server).api_key("id", "secret").build().unwrap();
    let page = chzzk.lives().list(10, None).await.unwrap();
    assert!(page.has_next());
    assert_eq!(page.items[0].category_type, None);
    assert!(matches!(chzzk.channels().followers(0, 30).await, Err(Error::NotLoggedIn(_))));
    assert!(matches!(chzzk.chats().send(&"a".repeat(101)).await, Err(Error::InvalidArgument(_))));
}
