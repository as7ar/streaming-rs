//
// #[tokio::main]
// async fn main() -> cime::Result<()> {
//     let mut connection = Cime::builder("access_token", "refresh_token")
//         .credentials("client_id", "client_secret")
//         .connect().await?;
//     while let Some(event) = connection.next().await {
//         match event {
//             Event::Message(message) => println!("{message:?}"),
//             other => println!("{other:?}"),
//         }
//     }
//     Ok(())
// }

fn main() {

}