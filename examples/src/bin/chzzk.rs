//! cargo run -p stream-example --bin chzzk -- <channel ID>
use streaming_rs::Event;
use streaming_rs::chzzk::Chzzk;
use streaming_rs::chzzk::chat::ChatEvent;

#[tokio::main]
async fn main() -> streaming_rs::Result<()> {
    let channel_id = std::env::args().nth(1).expect("A channel ID is required");
    let mut connection = Chzzk::anonymous()?.connect_chat(channel_id).await?;

    while let Some(event) = connection.next().await {
        match event {
            Event::Message(ChatEvent::Message(m)) => {
                println!("[Chat] {}: {}", m.nickname().unwrap_or("Anonymous"), m.content);
            }
            Event::Message(ChatEvent::Donation { message, amount, .. }) => {
                let nickname = message.nickname().unwrap_or("Anonymous");
                println!("[Donation] {nickname} {amount} Cheese: {}", message.content);
            }
            Event::Message(ChatEvent::Subscription { message, months, .. }) => {
                println!(
                    "[Subscription] {} {months} months",
                    message.nickname().unwrap_or("Anonymous")
                );
            }
            Event::Error(error) => eprintln!("{error}"),
            other => println!("{other:?}"),
        }
    }
    Ok(())
}
