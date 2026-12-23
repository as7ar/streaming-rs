//! cargo run -p youtube-live-rs --example youtube -- <영상 ID>
#[tokio::main]
async fn main() -> youtube_live_rs::Result<()> {
    let video = std::env::args().nth(1).expect("영상 ID 필요");
    let mut chat = youtube_live_rs::YouTube::new()?.connect(video).await?;
    while let Some(event) = chat.next().await {
        println!("{event:?}");
    }
    Ok(())
}
