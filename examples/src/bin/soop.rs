use streaming_rs::soop;

#[tokio::main]
pub async fn main() -> soop::Result<()> {
    let mut soop = soop::Soop::connect("streamer-id").await?;
    while let Some(event) = soop.next().await {
        println!("{event:?}");
    }
    Ok(())
}
