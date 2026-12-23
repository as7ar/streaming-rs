//! cargo run -p stream-example --bin twitch -- <채널 이름>
use streaming_rs::Event;
use streaming_rs::twitch::TwitchChat;

#[tokio::main]
async fn main() -> streaming_rs::Result<()> {
    let channel = std::env::args().nth(1).expect("채널 이름 필요");
    let mut connection = TwitchChat::connect(&channel).await?;

    while let Some(event) = connection.next().await {
        match event {
            Event::Message(m) => println!("[채팅] {}: {}", m.display_name, m.text),
            Event::Error(error) => eprintln!("{error}"),
            other => println!("{other:?}"),
        }
    }
    Ok(())
}
