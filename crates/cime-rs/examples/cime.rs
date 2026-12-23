//! CIME_ACCESS_TOKEN=... CIME_REFRESH_TOKEN=... CIME_CLIENT_ID=... CIME_CLIENT_SECRET=... cargo run -p cime-rs --example cime
use cime_rs::{Cime, Event};

fn var(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| panic!("{name} 환경 변수 필요"))
}

#[tokio::main]
async fn main() -> cime_rs::Result<()> {
    let mut cime = Cime::builder(var("CIME_ACCESS_TOKEN"), var("CIME_REFRESH_TOKEN"))
        .credentials(var("CIME_CLIENT_ID"), var("CIME_CLIENT_SECRET"))
        .on_tokens(|tokens| {
            // 저장소 밖에 저장. 커밋 방지
            let path = format!("{}/.cime-tokens", var("HOME"));
            let text = format!("{}\n{}\n", tokens.access, tokens.refresh);
            match std::fs::write(&path, text) {
                Ok(()) => eprintln!("새 토큰 저장: {path}"),
                Err(error) => eprintln!("토큰 저장 실패: {error}"),
            }
        })
        .connect()
        .await?;
    println!("연결됨");

    while let Some(event) = cime.next().await {
        match event {
            Event::Message(message) => println!("{message:?}"),
            Event::Error(error) => eprintln!("{error}"),
            _ => {}
        }
    }
    Ok(())
}
