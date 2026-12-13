# download_prices

Maintain a local MariaDB database of daily historical stock prices from Yahoo Finance. The Rust CLI downloads prices, and an optional LibreOffice Calc macro looks up closing prices by ticker and date.

## Requirements

- Rust and Cargo (tested with Rust 1.100.1)
- MariaDB server and client, plus an administrator account for setup
- For spreadsheets: LibreOffice Calc and Base, with a MySQL-compatible JDBC driver configured in LibreOffice

## Set up MariaDB

1. Create a database named `portfolio` as a MariaDB administrator.
2. Import the schema with `mariadb portfolio < db/create_portfolio.sql` using your administrator connection options. It creates missing tables without dropping existing tables or changing their definitions.
3. Add your own symbols to `portfolio.tickers`, or optionally run `mariadb portfolio < db/example_tickers.sql` to load the example list. The example import leaves existing ticker entries unchanged.
4. Provision separate local accounts as described below. Run the account statements as a MariaDB administrator, not as either application account.

### Downloader account

Create a password-protected `downloadPrices` account. Replace the placeholder with a unique password when running this SQL; do not save the real password in the repository. If the account already exists, use `ALTER USER` instead of `CREATE USER` and review its existing grants.

```sql
CREATE USER 'downloadPrices'@'localhost' IDENTIFIED BY 'REPLACE_WITH_A_UNIQUE_PASSWORD';
GRANT SELECT ON portfolio.tickers TO 'downloadPrices'@'localhost';
GRANT SELECT, DELETE, INSERT ON portfolio.prices TO 'downloadPrices'@'localhost';
```

These examples use `localhost` for the MariaDB account host. For a client connecting over IPv4 loopback TCP, use `127.0.0.1` instead in the account and grant statements if required by your MariaDB configuration. Do not use `%` for these local accounts. To verify which account matched, run `SELECT CURRENT_USER();` from the client connection.

## Run the downloader

Set `DATABASE_URL` privately in the environment. For a local TCP connection it has the form `mysql://downloadPrices:<url-encoded-password>@127.0.0.1:3306/portfolio`. Do not commit the real URL or password.

```sh
cargo run --locked                # List configured tickers without updating prices
cargo run --locked -- --refresh   # Download and replace each ticker's full history
```

A refresh replaces each ticker's rows in a separate transaction. An empty response leaves that ticker's existing rows intact. If a later ticker fails, any earlier successful replacements stay committed.

## Optional: Look up prices in LibreOffice Calc

For a local installation where other local users and processes may read price history, you can opt into a passwordless, read-only `getPrice` account:

```sql
CREATE USER 'getPrice'@'localhost' IDENTIFIED BY '';
GRANT SELECT ON portfolio.prices TO 'getPrice'@'localhost';
```

Use the local host entry that matches your JDBC connection. If that account already exists, inspect its grants and use `ALTER USER 'getPrice'@'localhost' IDENTIFIED BY '';` (adjust the host if needed). A passwordless account does not verify which local OS user is connecting. Do not use it for remote connections or data you need to keep private from other local users. Keep the downloader password-protected.

1. In LibreOffice Base, connect to the existing `portfolio` database using JDBC and username `getPrice`. Leave **Password required** unchecked, and register the data source as `portfolio`.
2. Open `prices` in Base to verify access. **It is expected that `tickers` is not visible** with this account.
3. In LibreOffice, create a Basic module under **My Macros** and paste in `src/get_price.xba`. The comments in that file describe the optional application start and close events. If you embed the macro in a spreadsheet instead, use a dedicated trusted folder rather than lowering macro security globally.
4. In Calc, use `=getPrice(A2; B2)` with a ticker in `A2` and a trading date in `B2`. Use your locale's formula argument separator.
