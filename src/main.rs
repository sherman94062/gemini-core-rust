use anyhow::Result;
use gemini_core_rust::run;

#[tokio::main]
async fn main() -> Result<()> {
    run().await
}
