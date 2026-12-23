//! YOUTUBE_API_KEY=... cargo run -p youtube-live-rs --example youtube -- <영상 ID>
#[tokio::main]
async fn main() -> youtube_live_rs::Result<()> {
    let key = std::env::var("YOUTUBE_API_KEY").expect("YOUTUBE_API_KEY 환경 변수 필요");
    let video = std::env::args().nth(1).expect("영상 ID 필요");
    let mut chat = youtube_live_rs::YouTube::new(key)?.connect(video).await?;
    while let Some(event) = chat.next().await {
        println!("{event:?}");
    }
    Ok(())
}
