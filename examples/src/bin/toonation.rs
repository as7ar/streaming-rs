use streaming_rs::toonation;

#[tokio::main]
async fn main() -> toonation::Result<()> {
    let mut toonation = toonation::Toonation::connect("alertbox_key").await?;
    while let Some(event) = toonation.next().await {
        println!("{event:?}");
    }
    Ok(())
}
