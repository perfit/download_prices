use sqlx::MySqlPool;
use time::OffsetDateTime;
use yahoo_finance_api as yahoo;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let refresh = match std::env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [] => false,
        [flag] if flag == "--refresh" => true,
        _ => return Err("Usage: download_prices [--refresh]".into()),
    };

    let database_url = std::env::var("DATABASE_URL")
        .map_err(|err| format!("Could not read DATABASE_URL: {err}"))?;
    let pool = MySqlPool::connect(&database_url)
        .await
        .map_err(|err| format!("Could not connect to portfolio: {err}"))?;
    let tickers = load_tickers(&pool).await?;
    println!("Found {} tickers: {tickers:?}", tickers.len());
    if !refresh {
        return Ok(());
    }

    let provider = yahoo::YahooConnector::new()
        .map_err(|err| format!("Could not initialize the Yahoo Finance client: {err}"))?;
    let end = OffsetDateTime::now_utc();
    for symbol in tickers {
        let response = provider
            .get_quote_history(&symbol, OffsetDateTime::UNIX_EPOCH, end)
            .await
            .map_err(|err| format!("Could not download history for {symbol}: {err}"))?;
        let quotes = response
            .quotes()
            .map_err(|err| format!("Could not read quotes for {symbol}: {err}"))?;
        replace_price_history(&pool, &symbol, &quotes)
            .await
            .map_err(|err| format!("Could not replace price history for {symbol}: {err}"))?;
        println!(
            "Replaced history for {symbol} with {} daily quotes",
            quotes.len()
        );
    }

    Ok(())
}

async fn load_tickers(pool: &MySqlPool) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let tickers = sqlx::query_scalar::<_, String>("SELECT ticker FROM tickers ORDER BY id")
        .fetch_all(pool)
        .await
        .map_err(|err| format!("Could not read tickers: {err}"))?;
    Ok(tickers)
}

async fn replace_price_history(
    pool: &MySqlPool,
    symbol: &str,
    quotes: &[yahoo::Quote],
) -> Result<(), Box<dyn std::error::Error>> {
    if quotes.is_empty() {
        return Err("Yahoo returned no quotes; existing rows were kept".into());
    }

    let mut tx = pool.begin().await?;
    sqlx::query("DELETE FROM prices WHERE ticker = ?")
        .bind(symbol)
        .execute(&mut *tx)
        .await?;

    for quote in quotes {
        // The daily bar timestamps for this US portfolio fall on the trading date in UTC.
        let date = OffsetDateTime::from_unix_timestamp(quote.timestamp.try_into()?)?
            .date()
            .to_string();
        let volume = u32::try_from(quote.volume)?;
        sqlx::query(
            "INSERT INTO prices (ticker, row_names, open, high, low, close, volume, adjusted)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(symbol)
        .bind(&date)
        .bind(format!("{:.2}", quote.open))
        .bind(format!("{:.2}", quote.high))
        .bind(format!("{:.2}", quote.low))
        .bind(format!("{:.2}", quote.close))
        .bind(volume)
        .bind(format!("{:.2}", quote.adjclose))
        .execute(&mut *tx)
        .await
        .map_err(|err| format!("Could not insert quote for {date}: {err}"))?;
    }

    tx.commit().await?;
    Ok(())
}
