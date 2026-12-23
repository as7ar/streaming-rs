//! TOONATION_KEY=... cargo run -p stream-example --bin toonation
use streaming_rs::Event;
use streaming_rs::toonation::Toonation;

#[tokio::main]
async fn main() -> streaming_rs::Result<()> {
    let key = std::env::var("TOONATION_KEY")
        .expect("The TOONATION_KEY environment variable is required");
    let mut connection = Toonation::connect(key).await?;

    while let Some(event) = connection.next().await {
        match event {
            Event::Message(d) => {
                println!("[Donation] {} {}: {}", d.nickname, d.amount, d.display_comment())
            }
            Event::Error(error) => eprintln!("{error}"),
            other => println!("{other:?}"),
        }
    }
    Ok(())
}
