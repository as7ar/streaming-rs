//! WEFLAB_KEY=... cargo run -p stream-example --bin weflab
use streaming_rs::Event;
use streaming_rs::weflab::Weflab;

#[tokio::main]
async fn main() -> streaming_rs::Result<()> {
    let key = std::env::var("WEFLAB_KEY").expect("The WEFLAB_KEY environment variable is required");
    let mut connection = Weflab::connect(&key).await?;

    while let Some(event) = connection.next().await {
        match event {
            Event::Message(d) => {
                println!("[Donation] {} {}: {}", d.user.nickname, d.amount, d.content)
            }
            Event::Error(error) => eprintln!("{error}"),
            other => println!("{other:?}"),
        }
    }
    Ok(())
}
