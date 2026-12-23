//! 대량 메시지에서 누락과 순서 바뀜이 없는지 확인

use std::time::Instant;

use futures_util::{SinkExt, StreamExt};
use streaming_core_rs::socket::{Actions, Options, Protocol, connect};
use streaming_core_rs::{Event, Result};
use tokio::net::TcpListener;
use tokio::sync::oneshot;
use tokio_tungstenite::{accept_async, tungstenite::Message};

struct Count(String);

impl Protocol for Count {
    type Message = u64;
    type Command = ();

    async fn url(&mut self) -> Result<String> {
        Ok(self.0.clone())
    }

    fn on_open(&mut self, actions: &mut Actions<u64>) {
        actions.send.push("hello".into());
    }

    fn on_text(&mut self, text: &str, actions: &mut Actions<u64>) -> Result<()> {
        if text == "welcome" {
            actions.ready = true;
        } else if let Some((sequence, _)) = text.split_once(':') {
            actions.emit.extend(sequence.parse::<u64>().ok());
        }
        Ok(())
    }
}

fn total() -> u64 {
    std::env::var("LOAD_MESSAGES").ok().and_then(|v| v.parse().ok()).unwrap_or(100_000)
}

async fn flood(total: u64) -> (String, oneshot::Receiver<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("ws://{}", listener.local_addr().unwrap());
    let (sent, all_sent) = oneshot::channel();
    tokio::spawn(async move {
        let (stream, _) = listener.accept().await.unwrap();
        let mut ws = accept_async(stream).await.unwrap();
        ws.next().await;
        ws.send(Message::text("welcome")).await.unwrap();
        let padding = "x".repeat(500);
        for sequence in 0..total {
            ws.feed(Message::text(format!("{sequence}:{padding}"))).await.unwrap();
        }
        ws.flush().await.unwrap();
        sent.send(()).ok();
        ws.close(None).await.ok();
        while ws.next().await.is_some() {}
    });
    (url, all_sent)
}

async fn receive(read_after_all_sent: bool) {
    let total = total();
    let (url, all_sent) = flood(total).await;
    let started = Instant::now();
    let options = Options { auto_reconnect: false, ..Options::default() };
    let mut connection = connect(Count(url), options).await.unwrap();
    if read_after_all_sent {
        all_sent.await.unwrap();
    }

    let mut expected = 0;
    while let Some(event) = connection.next().await {
        match event {
            Event::Message(sequence) => {
                assert_eq!(sequence, expected, "lost or reordered message");
                expected += 1;
            }
            Event::Error(error) => panic!("{error}"),
            _ => {}
        }
    }
    assert_eq!(expected, total);
    let seconds = started.elapsed().as_secs_f64();
    println!("{total} messages, 0 lost, {:.0} messages/s", total as f64 / seconds);
}

#[tokio::test(flavor = "multi_thread")]
async fn nothing_is_lost_under_load() {
    receive(false).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn nothing_is_lost_with_a_stalled_consumer() {
    receive(true).await;
}
