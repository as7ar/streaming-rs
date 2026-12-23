//! WEFLAB_KEY=... cargo run -p weflab-rs --example weflab
#[tokio::main]
async fn main() -> weflab_rs::Result<()> {
    let key = std::env::var("WEFLAB_KEY").expect("WEFLAB_KEY 환경 변수 필요");
    let mut weflab = weflab_rs::Weflab::connect(&key).await?;
    while let Some(event) = weflab.next().await {
        println!("{event:?}");
    }
    Ok(())
}
