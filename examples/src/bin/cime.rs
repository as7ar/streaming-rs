//! CIME_ACCESS_TOKEN=... CIME_REFRESH_TOKEN=... CIME_CLIENT_ID=... CIME_CLIENT_SECRET=... cargo run -p stream-example --bin cime
use streaming_rs::Event;
use streaming_rs::cime::{Cime, CimeEvent};

#[tokio::main]
async fn main() -> streaming_rs::Result<()> {
    let access = std::env::var("CIME_ACCESS_TOKEN")
        .expect("The CIME_ACCESS_TOKEN environment variable is required");
    let refresh = std::env::var("CIME_REFRESH_TOKEN")
        .expect("The CIME_REFRESH_TOKEN environment variable is required");
    let id = std::env::var("CIME_CLIENT_ID")
        .expect("The CIME_CLIENT_ID environment variable is required");
    let secret = std::env::var("CIME_CLIENT_SECRET")
        .expect("The CIME_CLIENT_SECRET environment variable is required");
    let home = std::env::var("HOME").expect("The HOME environment variable is required");

    let mut connection = Cime::builder(access, refresh)
        .credentials(id, secret)
        .on_tokens(move |tokens| {
            // Store tokens outside the repository to prevent accidental commits.
            let text = format!("{}\n{}\n", tokens.access, tokens.refresh);
            if let Err(error) = std::fs::write(format!("{home}/.cime-tokens"), text) {
                eprintln!("Failed to save tokens: {error}");
            }
        })
        .connect()
        .await?;

    while let Some(event) = connection.next().await {
        match event {
            Event::Message(CimeEvent::Chat { nickname, message, .. }) => {
                println!("[Chat] {nickname}: {message}");
            }
            Event::Message(CimeEvent::Donation { nickname, amount, message, .. }) => {
                println!("[Donation] {nickname} {amount} Beam: {message}");
            }
            Event::Message(CimeEvent::Subscription { nickname, month, .. }) => {
                println!("[Subscription] {nickname} {month} months");
            }
            // Never print token values.
            Event::Message(CimeEvent::TokensRefreshed(_)) => println!("[Tokens Refreshed]"),
            Event::Error(error) => eprintln!("{error}"),
            other => println!("{other:?}"),
        }
    }
    Ok(())
}
