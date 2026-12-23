use streaming_rs::cime::{Cime, CimeEvent};

#[tokio::main]
async fn main() -> streaming_rs::cime::Result<()> {
    let mut connection = Cime::builder("access_token", "refresh_token")
        .credentials("client_id", "client_secret")
        .connect()
        .await?;

    while let Some(event) = connection.next().await {
        match event {
            streaming_rs::Event::Message(message) => match message {
                CimeEvent::Chat { nickname, message, .. } => {
                    println!("{nickname}: {message}");
                }
                other => println!("{other:?}"),
            },
            other => println!("{other:?}"),
        }
    }

    Ok(())
}
