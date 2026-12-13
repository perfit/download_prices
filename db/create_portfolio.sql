-- Portfolio database schema. Originally written by Michael Perfit, April 9, 2016.
-- Create the portfolio database, then import this file into it.

CREATE TABLE IF NOT EXISTS `prices` (
  `id` int(11) NOT NULL AUTO_INCREMENT,
  `ticker` char(8) NOT NULL,
  `row_names` date NOT NULL,
  `open` decimal(7,2) unsigned NOT NULL,
  `high` decimal(7,2) unsigned NOT NULL,
  `low` decimal(7,2) unsigned NOT NULL,
  `close` decimal(7,2) unsigned NOT NULL,
  `volume` int(10) unsigned NOT NULL,
  `adjusted` decimal(7,2) NOT NULL,
  `updated_at` timestamp NOT NULL DEFAULT current_timestamp() ON UPDATE current_timestamp(),
  PRIMARY KEY (`id`),
  UNIQUE KEY `price_index` (`row_names`,`ticker`)
) ENGINE=InnoDB DEFAULT CHARSET=latin1 COLLATE=latin1_swedish_ci;

CREATE TABLE IF NOT EXISTS `tickers` (
  `id` int(11) NOT NULL AUTO_INCREMENT,
  `ticker` char(8) NOT NULL,
  `description` char(255) DEFAULT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `ticker_index` (`ticker`)
) ENGINE=InnoDB DEFAULT CHARSET=latin1 COLLATE=latin1_swedish_ci;
