//! TOONATION_KEY=... cargo run -p toonation-rs --example toonation
#[tokio::main]
async fn main() -> toonation_rs::Result<()> {
    let key = std::env::var("TOONATION_KEY").expect("TOONATION_KEY 환경 변수 필요");
    let mut toonation = toonation_rs::Toonation::connect(key).await?;
    while let Some(event) = toonation.next().await {
        println!("{event:?}");
    }
    Ok(())
}
