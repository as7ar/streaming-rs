//! cargo run -p stream-example --bin twitch -- <channel name>
use streaming_rs::Event;
use streaming_rs::twitch::TwitchChat;

#[tokio::main]
async fn main() -> streaming_rs::Result<()> {
    let channel = std::env::args().nth(1).expect("A channel name is required");
    let mut connection = TwitchChat::connect(&channel).await?;

    while let Some(event) = connection.next().await {
        match event {
            Event::Message(m) => println!("[Chat] {}: {}", m.display_name, m.text),
            Event::Error(error) => eprintln!("{error}"),
            other => println!("{other:?}"),
        }
    }
    Ok(())
}
