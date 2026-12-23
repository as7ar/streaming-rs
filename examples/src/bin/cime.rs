//! CIME_ACCESS_TOKEN=... CIME_REFRESH_TOKEN=... CIME_CLIENT_ID=... CIME_CLIENT_SECRET=... cargo run -p stream-example --bin cime
use streaming_rs::Event;
use streaming_rs::cime::{Cime, CimeEvent};

#[tokio::main]
async fn main() -> streaming_rs::Result<()> {
    let access = std::env::var("CIME_ACCESS_TOKEN").expect("CIME_ACCESS_TOKEN 환경 변수 필요");
    let refresh = std::env::var("CIME_REFRESH_TOKEN").expect("CIME_REFRESH_TOKEN 환경 변수 필요");
    let id = std::env::var("CIME_CLIENT_ID").expect("CIME_CLIENT_ID 환경 변수 필요");
    let secret = std::env::var("CIME_CLIENT_SECRET").expect("CIME_CLIENT_SECRET 환경 변수 필요");
    let home = std::env::var("HOME").expect("HOME 환경 변수 필요");
    let mut connection = Cime::builder(access, refresh)
        .credentials(id, secret)
        .on_tokens(move |tokens| {
            // 저장소 밖에 저장. 커밋 방지
            let text = format!("{}\n{}\n", tokens.access, tokens.refresh);
            if let Err(error) = std::fs::write(format!("{home}/.cime-tokens"), text) {
                eprintln!("토큰 저장 실패: {error}");
            }
        })
        .connect()
        .await?;

    while let Some(event) = connection.next().await {
        match event {
            Event::Message(CimeEvent::Chat { nickname, message, .. }) => {
                println!("[채팅] {nickname}: {message}");
            }
            Event::Message(CimeEvent::Donation { nickname, amount, message, .. }) => {
                println!("[후원] {nickname} {amount}빔: {message}");
            }
            Event::Message(CimeEvent::Subscription { nickname, month, .. }) => {
                println!("[구독] {nickname} {month}개월");
            }
            // 토큰 값은 출력하지 않음
            Event::Message(CimeEvent::TokensRefreshed(_)) => println!("토큰 갱신"),
            Event::Error(error) => eprintln!("{error}"),
            other => println!("{other:?}"),
        }
    }
    Ok(())
}
