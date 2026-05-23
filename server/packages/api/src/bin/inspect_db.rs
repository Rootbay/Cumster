use sqlx::Row;
use shared::models::audio::AudioResponse;
use shared::models::task::TaskResult;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let db = sqlx::SqlitePool::connect("sqlite://cumster.db").await?;
    let records = sqlx::query("SELECT id, hwid, plugin_id, status, message, data, created_at FROM task_results WHERE hwid = '3B386FF4CEA372CD' AND plugin_id = 6 ORDER BY id DESC LIMIT 5")
        .fetch_all(&db)
        .await?;
    
    let mut results = Vec::new();
    for row in records {
        let id: i64 = row.get("id");
        let hwid_db: String = row.get("hwid");
        let plugin_id: i32 = row.get("plugin_id");
        let status: String = row.get("status");
        let message: Option<String> = row.try_get("message").ok();
        let raw_data: Option<Vec<u8>> = row.try_get("data").ok().flatten();
        let created_at: String = row.get("created_at");

        let decoded_data = raw_data.and_then(|data| {
            match bincode::deserialize::<AudioResponse>(&data) {
                Ok(r) => serde_json::to_value(r).ok(),
                Err(e) => {
                    println!("Row {id} deserialization failed: {e:?}");
                    None
                }
            }
        });

        results.push(TaskResult {
            id,
            hwid: hwid_db,
            plugin_id: plugin_id as u16,
            status,
            message,
            data: decoded_data,
            created_at,
        });
    }

    let json_output = serde_json::to_string_pretty(&results)?;
    println!("API Response Mock:\n{json_output}");

    Ok(())
}
