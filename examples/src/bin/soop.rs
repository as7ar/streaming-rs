//! cargo run -p stream-example --bin soop -- <스트리머 ID>
use streaming_rs::Event;
use streaming_rs::soop::{Soop, SoopEvent};

#[tokio::main]
async fn main() -> streaming_rs::Result<()> {
    let streamer_id = std::env::args().nth(1).expect("스트리머 ID 필요");
    let mut connection = Soop::connect(streamer_id).await?;

    while let Some(event) = connection.next().await {
        match event {
            Event::Message(SoopEvent::Chat(c)) => {
                println!("[채팅] {}: {}", c.user.nickname, c.message)
            }
            Event::Message(SoopEvent::Donation(d)) => {
                println!("[후원] {} {}원: {}", d.donor.nickname, d.amount, d.message);
            }
            Event::Error(error) => eprintln!("{error}"),
            other => println!("{other:?}"),
        }
    }
    Ok(())
}
