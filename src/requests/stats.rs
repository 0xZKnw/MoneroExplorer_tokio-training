use serde_json::Value;
use reqwest::Error;


pub async fn get_stats() -> Result<Value, Error> {
    let url = "https://api.blockchair.com/monero/stats";

    let res: Value = reqwest::get(url)
    .await?
    .json()
    .await?;

    Ok(res)
}