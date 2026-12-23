use serde_json::json;
use wiremock::matchers::{method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};
use youtube_live_rs::{Event, YouTube, YouTubeEvent};

const PAGE: &str = r#"ytcfg.set({"INNERTUBE_API_KEY":"key","INNERTUBE_CONTEXT":{"client":{"clientVersion":"1"}}}); ytInitialData = {"liveChatRenderer":{"continuations":[{"timedContinuationData":{"continuation":"token"}}]}};"#;

async fn server() -> MockServer {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/watch"))
        .and(query_param("v", "v"))
        .respond_with(ResponseTemplate::new(200).set_body_string(PAGE))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/youtubei/v1/live_chat/get_live_chat"))
        .and(query_param("key", "key"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "continuationContents":{"liveChatContinuation":{"actions":[
                {"addChatItemAction":{"item":{"liveChatTextMessageRenderer":{
                    "id":"1","authorName":{"simpleText":"n"},"message":{"runs":[{"text":"hi"}]}
                }}}}
            ],"continuations":[]}}
        })))
        .mount(&server)
        .await;
    server
}

#[tokio::test]
async fn polls_and_ends() {
    let server = server().await;
    let youtube = YouTube::new().unwrap().base_url(server.uri());
    let mut chat = youtube.connect_with("v", true).await.unwrap();
    assert!(matches!(chat.next().await, Some(Event::Connected { .. })));
    assert!(
        matches!(chat.next().await, Some(Event::Message(YouTubeEvent::Chat { text, .. })) if text == "hi")
    );
    assert!(matches!(chat.next().await, Some(Event::Disconnected { will_reconnect: false, .. })));
    assert!(chat.next().await.is_none());
}

#[tokio::test]
async fn skips_history_by_default() {
    let server = server().await;
    let youtube = YouTube::new().unwrap().base_url(server.uri());
    let mut chat = youtube.connect("v").await.unwrap();
    assert!(matches!(chat.next().await, Some(Event::Connected { .. })));
    assert!(matches!(chat.next().await, Some(Event::Disconnected { .. })));
}

#[tokio::test]
async fn unavailable_chat_fails_on_connect() {
    let server = MockServer::start().await;
    Mock::given(path("/watch"))
        .respond_with(ResponseTemplate::new(200).set_body_string("ytInitialData = {}"))
        .mount(&server)
        .await;
    let youtube = YouTube::new().unwrap().base_url(server.uri());
    assert!(matches!(youtube.connect("v").await, Err(youtube_live_rs::Error::NotLive(_))));
}
