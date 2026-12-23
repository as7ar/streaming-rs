//! cargo run -p twitch-live-rs --example twitch -- <채널 로그인 이름>
#[tokio::main]
async fn main() -> twitch_live_rs::Result<()> {
    let channel = std::env::args().nth(1).expect("채널 이름 필요");
    let mut chat = twitch_live_rs::TwitchChat::connect(&channel).await?;
    while let Some(event) = chat.next().await {
        println!("{event:?}");
    }
    Ok(())
}
