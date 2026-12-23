//! cargo run -p stream-example --bin soop -- <streamer ID>
use streaming_rs::Event;
use streaming_rs::soop::{Soop, SoopEvent};

#[tokio::main]
async fn main() -> streaming_rs::Result<()> {
    let streamer_id = std::env::args().nth(1).expect("A streamer ID is required");
    let mut connection = Soop::connect(streamer_id).await?;

    while let Some(event) = connection.next().await {
        match event {
            Event::Message(SoopEvent::Chat(c)) => {
                println!("[Chat] {}: {}", c.user.nickname, c.message)
            }
            Event::Message(SoopEvent::Donation(d)) => {
                println!("[Donation] {} {} KRW: {}", d.donor.nickname, d.amount, d.message);
            }
            Event::Error(error) => eprintln!("{error}"),
            other => println!("{other:?}"),
        }
    }
    Ok(())
}
