//! cargo run -p stream-example --bin youtube -- <영상 ID>
use streaming_rs::Event;
use streaming_rs::youtube::{YouTube, YouTubeEvent};

#[tokio::main]
async fn main() -> streaming_rs::Result<()> {
    let video_id = std::env::args().nth(1).expect("영상 ID 필요");
    let mut connection = YouTube::new()?.connect(video_id).await?;

    while let Some(event) = connection.next().await {
        match event {
            Event::Message(YouTubeEvent::Chat { message, text }) => {
                println!("[채팅] {}: {text}", message.author.name);
            }
            Event::Message(YouTubeEvent::SuperChat { message, amount, comment }) => {
                println!("[후원] {} {amount}: {comment}", message.author.name);
            }
            Event::Message(YouTubeEvent::Membership { message, text }) => {
                println!("[구독] {}: {text}", message.author.name);
            }
            Event::Error(error) => eprintln!("{error}"),
            other => println!("{other:?}"),
        }
    }
    Ok(())
}
