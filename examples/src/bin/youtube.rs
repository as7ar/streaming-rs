//! cargo run -p youtube-live-rs --example youtube -- <영상 ID>

use streaming_rs::youtube;

#[tokio::main]
async fn main() -> youtube::Result<()> {
    // let video = std::env::args().nth(1).expect("영상 ID 필요");
    let mut chat = youtube::YouTube::new()?.connect("video_id").await?;
    while let Some(event) = chat.next().await {
        println!("{event:?}");
    }
    Ok(())
}
