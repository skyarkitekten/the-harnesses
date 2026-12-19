use std::sync::Arc;
use std::time::Duration;

use copilot_sdk::handler::ApproveAllHandler;
use copilot_sdk::{Client, ClientOptions, MessageOptions, CreateSessionOptions};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::start(ClientOptions::new(copilot_sdk::ClientMode::CodingAgent)).await?;
    let session = client
        .create_session(
            CreateSessionOptions::default().with_permissions(|__sdk_group| {
                __sdk_group.with_on_request(Arc::new(ApproveAllHandler))
            }),
        )
        .await?;

    let response = session
        .send_and_wait(
            MessageOptions::new("What is 2 + 2?").with_wait_timeout(Duration::from_secs(120)),
        )
        .await?;

    if let Some(event) = response {
        if let Some(content) = event.data.get("content").and_then(|value| value.as_str()) {
            println!("{content}");
        }
    }

    session.disconnect().await?;
    client.stop().await?;
    Ok(())
}
