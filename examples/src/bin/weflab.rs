//! WEFLAB_KEY=... cargo run -p stream-example --bin weflab
use streaming_rs::Event;
use streaming_rs::weflab::Weflab;

#[tokio::main]
async fn main() -> streaming_rs::Result<()> {
    let key = std::env::var("WEFLAB_KEY").expect("WEFLAB_KEY 환경 변수 필요");
    let mut connection = Weflab::connect(&key).await?;

    while let Some(event) = connection.next().await {
        match event {
            Event::Message(d) => println!("[후원] {} {}: {}", d.user.nickname, d.amount, d.content),
            Event::Error(error) => eprintln!("{error}"),
            other => println!("{other:?}"),
        }
    }
    Ok(())
}
