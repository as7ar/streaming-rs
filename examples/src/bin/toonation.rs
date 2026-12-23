//! TOONATION_KEY=... cargo run -p stream-example --bin toonation
use streaming_rs::Event;
use streaming_rs::toonation::Toonation;

#[tokio::main]
async fn main() -> streaming_rs::Result<()> {
    let key = std::env::var("TOONATION_KEY").expect("TOONATION_KEY 환경 변수 필요");
    let mut connection = Toonation::connect(key).await?;

    while let Some(event) = connection.next().await {
        match event {
            Event::Message(d) => {
                println!("[후원] {} {}: {}", d.nickname, d.amount, d.display_comment())
            }
            Event::Error(error) => eprintln!("{error}"),
            other => println!("{other:?}"),
        }
    }
    Ok(())
}
