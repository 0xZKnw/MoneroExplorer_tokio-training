use MoneroExplorer::requests::stats::get_stats;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let stats = get_stats().await?;

    let blocks = &stats["data"]["blocks"];
    let txs = &stats["data"]["transactions"];
    let price_usd = &stats["data"]["market_price_usd"];
    let price_btc = &stats["data"]["market_price_btc"];
    let mcap_usd = &stats["data"]["market_cap_usd"];

    let mcap_val = mcap_usd.as_f64().unwrap_or(0.0);
    let mcap_dominance = &stats["data"]["market_dominance_percentage"];

    let hashrate_24h = &stats["data"]["hashrate_24h"];
    let hashrate_val = hashrate_24h.as_f64().unwrap_or(0.0);

    println!("Number of blocks : {}, Txs : {}, 24h Hashrate : {:.2}MH/s
Price : {}$ : {} btc
Market cap : {:.2}B$, Dominance : {}%", 
        blocks, 
        txs, 
        hashrate_val / 1_000_000.0,
        price_usd,
        price_btc,
        mcap_val/1_000_000_000.0,
        mcap_dominance
    );

    Ok(())
}