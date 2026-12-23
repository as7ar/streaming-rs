//! cargo run -p stream-example --bin chzzk -- <채널 ID>
use streaming_rs::Event;
use streaming_rs::chzzk::Chzzk;
use streaming_rs::chzzk::chat::ChatEvent;

#[tokio::main]
async fn main() -> streaming_rs::Result<()> {
    let channel_id = std::env::args().nth(1).expect("채널 ID 필요");
    let mut connection = Chzzk::anonymous()?.connect_chat(channel_id).await?;

    while let Some(event) = connection.next().await {
        match event {
            Event::Message(ChatEvent::Message(m)) => {
                println!("[채팅] {}: {}", m.nickname().unwrap_or("익명"), m.content);
            }
            Event::Message(ChatEvent::Donation { message, amount, .. }) => {
                let nickname = message.nickname().unwrap_or("익명");
                println!("[후원] {nickname} {amount}치즈: {}", message.content);
            }
            Event::Message(ChatEvent::Subscription { message, months, .. }) => {
                println!("[구독] {} {months}개월", message.nickname().unwrap_or("익명"));
            }
            Event::Error(error) => eprintln!("{error}"),
            other => println!("{other:?}"),
        }
    }
    Ok(())
}
