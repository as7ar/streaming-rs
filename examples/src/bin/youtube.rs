//! cargo run -p stream-example --bin youtube -- <video ID>
use streaming_rs::Event;
use streaming_rs::youtube::{YouTube, YouTubeEvent};

#[tokio::main]
async fn main() -> streaming_rs::Result<()> {
    let video_id = std::env::args().nth(1).expect("A video ID is required");
    let mut connection = YouTube::new()?.connect(video_id).await?;

    while let Some(event) = connection.next().await {
        match event {
            Event::Message(YouTubeEvent::Chat { message, text }) => {
                println!("[Chat] {}: {text}", message.author.name);
            }
            Event::Message(YouTubeEvent::SuperChat { message, amount, comment }) => {
                println!("[Donation] {} {amount}: {comment}", message.author.name);
            }
            Event::Message(YouTubeEvent::Membership { message, text }) => {
                println!("[Subscription] {}: {text}", message.author.name);
            }
            Event::Error(error) => eprintln!("{error}"),
            other => println!("{other:?}"),
        }
    }
    Ok(())
}
