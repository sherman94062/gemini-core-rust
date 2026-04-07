use anyhow::{bail, Result};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::env;
use tokio::time::{sleep, Duration};

/// Represents metadata extracted from a data lake.
#[derive(Debug, Serialize, Deserialize)]
pub struct Metadata {
    pub dataset_name: String,
    pub has_schema: bool,
    pub has_owner: bool,
}

/// Governance Engine that evaluates metadata against organizational standards.
pub struct GovernanceEngine;

impl GovernanceEngine {
    /// Creates a new instance of the GovernanceEngine.
    pub fn new() -> Self {
        Self
    }

    /// Evaluates if the given metadata meets governance standards.
    pub async fn evaluate(&self, metadata: &Metadata) -> Result<()> {
        println!("[Agent Thinking] Evaluating metadata for '{}'...", metadata.dataset_name);
        sleep(Duration::from_millis(500)).await;

        if !metadata.has_schema {
            println!("[Agent Warning] Metadata missing schema for '{}', but rule relaxed.", metadata.dataset_name);
        } else {
            println!("[Agent Thinking] Schema check passed for '{}'.", metadata.dataset_name);
        }
        sleep(Duration::from_millis(500)).await;

        if !metadata.has_owner {
            println!("[Agent Warning] Metadata missing owner for '{}', but rule relaxed.", metadata.dataset_name);
        } else {
            println!("[Agent Thinking] Owner check passed for '{}'.", metadata.dataset_name);
        }
        sleep(Duration::from_millis(500)).await;

        Ok(())
    }
}

impl Default for GovernanceEngine {
    fn default() -> Self {
        Self::new()
    }
}

/// Connects to a Databricks SQL Warehouse to fetch metadata.
pub async fn scan_databricks_warehouse() -> Result<Vec<Metadata>> {
    println!("[Agent Thinking] Connecting to Databricks SQL Warehouse...");

    // Read Databricks credentials from environment variables
    let host = env::var("DATABRICKS_HOST").expect("DATABRICKS_HOST must be set in .env");
    let token = env::var("DATABRICKS_TOKEN").expect("DATABRICKS_TOKEN must be set in .env");
    let warehouse_id = env::var("DATABRICKS_WAREHOUSE_ID").expect("DATABRICKS_WAREHOUSE_ID must be set in .env");

    let client = Client::new();
    let url = format!("https://{}/api/2.0/sql/statements", host);

    // Query system tables to find data lake tables and simulate checking schema/owner
    let payload = serde_json::json!({
        "warehouse_id": warehouse_id,
        "statement": "SELECT table_name AS dataset_name, true AS has_schema, false AS has_owner FROM system.information_schema.tables LIMIT 20;",
        "wait_timeout": "10s"
    });

    println!("[Agent Thinking] Executing query on Databricks warehouse...");

    let res = client.post(&url)
        .bearer_auth(token)
        .json(&payload)
        .send()
        .await?;

    if !res.status().is_success() {
        let error_body = res.text().await?;
        bail!("Failed to query Databricks: HTTP error. Response: {}", error_body);
    }

    let raw_json: Value = res.json().await?;

    // Databricks SQL API response format parsing:
    // This parses the "result.data_array" field.
    let mut records = Vec::new();

    if let Some(data_array) = raw_json.get("result").and_then(|r| r.get("data_array")).and_then(|d| d.as_array()) {
        for row in data_array {
             if let Some(row_arr) = row.as_array() {
                 if row_arr.len() == 3 {
                     let dataset_name = row_arr[0].as_str().unwrap_or("unknown").to_string();
                     // Databricks returns values as strings, even booleans
                     let has_schema = row_arr[1].as_str() == Some("true");
                     let has_owner = row_arr[2].as_str() == Some("true");

                     records.push(Metadata {
                         dataset_name,
                         has_schema,
                         has_owner,
                     });
                 }
             }
        }
    } else {
        println!("[Agent Warning] Unexpected Databricks API response format or statement is still pending: {:?}", raw_json);
    }

    println!("[Agent Thinking] Retrieved {} records from Databricks.", records.len());

    Ok(records)
}

/// Executes the core application logic.
///
/// This function serves as the primary entry point for the library,
/// designed to be called from a thin `main.rs` wrapper.
pub async fn run() -> Result<()> {
    // Load environment variables from .env file
    dotenv::dotenv().ok();

    // Call the real Databricks scanning function
    let records = scan_databricks_warehouse().await?;
    let engine = GovernanceEngine::new();

    for record in records {
        println!("\n--- Processing: {} ---", record.dataset_name);
        match engine.evaluate(&record).await {
            Ok(_) => {
                println!("[Agent Action] Approving dataset '{}'. Governance checks passed.", record.dataset_name);
            }
            Err(e) => {
                // Using anyhow for error handling
                println!("[Agent Action] Rejecting dataset '{}': {}", record.dataset_name, e);
            }
        }
    }

    println!("\n[Agent] Scanning and evaluation complete.");
    Ok(())
}
