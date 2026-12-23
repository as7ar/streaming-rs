use serde_json::json;
use wiremock::matchers::{header, path};
use wiremock::{Mock, MockServer, ResponseTemplate};
use youtube_live_rs::{Error, Event, YouTube, YouTubeEvent};

#[tokio::test]
async fn polls_until_the_broadcast_ends() {
    let server = MockServer::start().await;
    Mock::given(path("/videos"))
        .and(header("x-goog-api-key", "k"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "items": [{ "liveStreamingDetails": { "activeLiveChatId": "c" } }] })))
        .mount(&server)
        .await;
    Mock::given(path("/liveChat/messages"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "offlineAt": "2026-01-01T00:00:00Z",
            "items": [{ "id": "1", "authorDetails": { "displayName": "n" },
                "snippet": { "type": "textMessageEvent", "displayMessage": "hi" } }] })))
        .mount(&server)
        .await;

    let youtube = YouTube::new("k").unwrap().base_url(server.uri());
    let mut chat = youtube.connect_with("v", true).await.unwrap();
    assert!(matches!(chat.next().await, Some(Event::Connected { .. })));
    assert!(matches!(chat.next().await,
        Some(Event::Message(YouTubeEvent::Chat { text, .. })) if text == "hi"));
    assert!(matches!(chat.next().await, Some(Event::Disconnected { will_reconnect: false, .. })));
    assert!(chat.next().await.is_none());
}

#[tokio::test]
async fn history_is_skipped_by_default() {
    let server = MockServer::start().await;
    Mock::given(path("/videos"))
        .and(header("x-goog-api-key", "k"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "items": [{ "liveStreamingDetails": { "activeLiveChatId": "c" } }] })))
        .mount(&server)
        .await;
    Mock::given(path("/liveChat/messages"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "offlineAt": "2026-01-01T00:00:00Z",
            "items": [{ "id": "1", "authorDetails": { "displayName": "n" },
                "snippet": { "type": "textMessageEvent", "displayMessage": "hi" } }] })))
        .mount(&server)
        .await;

    let youtube = YouTube::new("k").unwrap().base_url(server.uri());
    let mut chat = youtube.connect("v").await.unwrap();
    assert!(matches!(chat.next().await, Some(Event::Connected { .. })));
    assert!(matches!(chat.next().await, Some(Event::Disconnected { will_reconnect: false, .. })));
    assert!(chat.next().await.is_none());
}

#[tokio::test]
async fn invalid_key_fails_on_connect() {
    let server = MockServer::start().await;
    Mock::given(path("/videos"))
        .respond_with(ResponseTemplate::new(400).set_body_json(json!({
            "error": { "message": "API key not valid", "errors": [{ "reason": "badRequest" }] } })))
        .mount(&server)
        .await;
    let youtube = YouTube::new("bad").unwrap().base_url(server.uri());
    assert!(matches!(youtube.connect("v").await, Err(Error::Unauthorized { .. })));
}
