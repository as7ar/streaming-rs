//! cargo run -p soop-rs --example soop -- <스트리머 ID>
#[tokio::main]
async fn main() -> soop_rs::Result<()> {
    let id = std::env::args().nth(1).expect("스트리머 ID 필요");
    let mut soop = soop_rs::Soop::connect(id).await?;
    while let Some(event) = soop.next().await {
        println!("{event:?}");
    }
    Ok(())
}
