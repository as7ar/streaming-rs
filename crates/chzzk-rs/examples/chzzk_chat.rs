//! cargo run -p chzzk-rs --example chzzk_chat -- <채널 ID>

use chzzk_rs::chat::ChatEvent;
use chzzk_rs::{Chzzk, Event};

#[tokio::main]
async fn main() -> chzzk_rs::Result<()> {
    let channel_id = std::env::args().nth(1).expect("채널 ID 필요");
    let chzzk = Chzzk::anonymous()?;
    let mut chat = chzzk.connect_chat(channel_id).await?;

    while let Some(event) = chat.next().await {
        match event {
            Event::Message(ChatEvent::Message(m)) => {
                println!("{}: {}", m.nickname().unwrap_or("익명"), m.content);
            }
            Event::Message(ChatEvent::Donation { message, amount, .. }) => {
                println!("{amount}치즈 후원: {}", message.content);
            }
            Event::Error(error) => eprintln!("{error}"),
            _ => {}
        }
    }
    Ok(())
}
