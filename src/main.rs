use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use serde::Deserialize;
use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::Path,
    thread,
    time::{Duration, Instant},
};
use urlencoding::encode;

#[derive(Debug, Deserialize)]
struct YahooChart {
    chart: Chart,
}

#[derive(Debug, Deserialize)]
struct Chart {
    result: Option<Vec<ResultItem>>,
}

#[derive(Debug, Deserialize)]
struct ResultItem {
    meta: Meta,
}

#[derive(Debug, Deserialize)]
struct Meta {
    #[serde(rename = "regularMarketPrice")]
    regular_market_price: Option<f64>,

    #[serde(rename = "previousClose")]
    previous_close: Option<f64>,
}

trait Pricing {
    fn symbol(&self) -> &str;
    fn outfile(&self) -> &str;

    fn fetch_price(&self) -> Result<f64> {
        fetch_yahoo_price(self.symbol())
    }

    fn save_to_file(&self, price: f64) -> Result<()> {
        let ts: DateTime<Utc> = Utc::now();
        let line = format!("{},{}\n", ts.to_rfc3339(), price);
        let path = self.outfile();

        let file_exists = Path::new(path).exists();
        let mut f = OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .with_context(|| format!("opening {}", path))?;

        if !file_exists || fs::metadata(path)?.len() == 0 {
            f.write_all(b"timestamp,price\n")?;
        }

        f.write_all(line.as_bytes())?;
        Ok(())
    }
}

struct Bitcoin;
struct Ethereum;
struct SP500;

impl Pricing for Bitcoin {
    fn symbol(&self) -> &str {
        "BTC-USD"
    }
    fn outfile(&self) -> &str {
        "bitcoin.csv"
    }
}

impl Pricing for Ethereum {
    fn symbol(&self) -> &str {
        "ETH-USD"
    }
    fn outfile(&self) -> &str {
        "ethereum.csv"
    }
}

impl Pricing for SP500 {
    fn symbol(&self) -> &str {
        "^GSPC"
    }
    fn outfile(&self) -> &str {
        "sp500.csv"
    }
}

fn fetch_yahoo_price(symbol: &str) -> Result<f64> {
    let base = "https://query2.finance.yahoo.com/v8/finance/chart/";
    let url = format!("{}{}?interval=1m&range=1d", base, encode(symbol));
    let resp: YahooChart = ureq::get(&url)
        .call()
        .context("HTTP request failed")?
        .into_json()
        .context("JSON parse failed")?;

    let price = resp
        .chart
        .result
        .as_ref()
        .and_then(|v| v.get(0))
        .and_then(|r| r.meta.regular_market_price.or(r.meta.previous_close))
        .context("price not found in Yahoo response")?;

    Ok(price)
}

fn main() -> Result<()> {
    let assets: Vec<Box<dyn Pricing>> = vec![
        Box::new(Bitcoin),
        Box::new(Ethereum),
        Box::new(SP500),
    ];

    println!("Starting financial data fetcher (every 10s). Press Ctrl+C to stop.");

    loop {
        let start = Instant::now();

        for asset in &assets {
            match asset.fetch_price() {
                Ok(price) => {
                    asset.save_to_file(price)?;
                    println!("{} -> ${}", asset.symbol(), price);
                }
                Err(e) => eprintln!("{} fetch error: {:?}", asset.symbol(), e),
            }
        }

        let elapsed = start.elapsed();
        if elapsed < Duration::from_secs(10) {
            thread::sleep(Duration::from_secs(10) - elapsed);
        }
    }
}
