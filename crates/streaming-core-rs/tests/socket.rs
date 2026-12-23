//! 로컬 WebSocket 서버로 연결, 재연결, 명령, 종료 확인

use futures_util::{SinkExt, StreamExt};
use streaming_core_rs::socket::{Actions, Options, Protocol, connect};
use streaming_core_rs::{Error, Event, Result};
use tokio::net::TcpListener;
use tokio_tungstenite::{accept_async, tungstenite::Message};

struct Echo(String);

impl Protocol for Echo {
    type Message = String;
    type Command = String;

    async fn url(&mut self) -> Result<String> {
        Ok(self.0.clone())
    }

    fn on_open(&mut self, actions: &mut Actions<String>) {
        actions.send.push("hello".into());
    }

    fn on_text(&mut self, text: &str, actions: &mut Actions<String>) -> Result<()> {
        match text {
            "welcome" => actions.ready = true,
            "denied" => return Err(Error::Rejected("denied".into())),
            other => actions.emit.push(other.to_owned()),
        }
        Ok(())
    }

    fn on_command(&mut self, command: String, actions: &mut Actions<String>) -> Result<()> {
        actions.send.push(command);
        Ok(())
    }
}

/// 첫 연결은 메시지 하나를 보내고 종료, 이후는 받은 것을 그대로 반환
async fn server(greeting: &'static str) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("ws://{}", listener.local_addr().unwrap());
    tokio::spawn(async move {
        let mut first = true;
        loop {
            let (stream, _) = listener.accept().await.unwrap();
            let mut ws = accept_async(stream).await.unwrap();
            ws.next().await;
            ws.send(Message::text(greeting)).await.unwrap();
            if std::mem::take(&mut first) {
                ws.send(Message::text("first")).await.unwrap();
                ws.close(None).await.ok();
                continue;
            }
            while let Some(Ok(message)) = ws.next().await {
                if message.is_text() {
                    ws.send(message).await.ok();
                }
            }
        }
    });
    url
}

#[tokio::test]
async fn reconnects_sends_and_closes() {
    let url = server("welcome").await;
    let mut connection = connect(Echo(url), Options::default()).await.unwrap();

    assert!(matches!(connection.next().await, Some(Event::Connected { reconnect: false })));
    assert!(matches!(connection.next().await, Some(Event::Message(m)) if m == "first"));
    assert!(matches!(
        connection.next().await,
        Some(Event::Disconnected { will_reconnect: true, .. })
    ));
    assert!(matches!(connection.next().await, Some(Event::Connected { reconnect: true })));

    connection.command("ping".into()).await.unwrap();
    assert!(matches!(connection.next().await, Some(Event::Message(m)) if m == "ping"));
    connection.close().await;
}

#[tokio::test]
async fn rejected_handshake_is_returned_from_connect() {
    let url = server("denied").await;
    let result = connect(Echo(url), Options::default()).await;
    assert!(matches!(result, Err(Error::Rejected(_))));
}

/// TLS 암호 제공자가 잘못 섞이면 wss 접속에서 panic 발생
#[tokio::test]
async fn wss_fails_with_an_error_instead_of_panicking() {
    let url = server("welcome").await.replace("ws://", "wss://");
    let result = connect(Echo(url), Options::default()).await;
    assert!(matches!(result, Err(Error::WebSocket(_))));
}
