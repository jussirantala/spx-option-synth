## ADDED Requirements

### Requirement: Data directory loading
The system SHALL load at startup, from the data directory, spx.csv (required) and vix.csv, treasury.csv and dividends.csv (each optional), and SHALL refuse to start with a clear message naming the file when the required file is missing.

#### Scenario: Missing SPX file
- **WHEN** the data directory has no spx.csv
- **THEN** startup fails with an error that names spx.csv

#### Scenario: Optional files missing
- **WHEN** only spx.csv exists
- **THEN** startup succeeds, rates and dividends use config defaults and VIX-based methods report that VIX is unavailable

### Requirement: Candle file validation
The system SHALL parse candle CSVs with header timestamp,open,high,low,close (timestamp = bar start in UTC ms), sort them, and fail startup naming file and line on duplicates, non-positive prices or inconsistent high/low.

#### Scenario: Bad row
- **WHEN** a row has high lower than its close
- **THEN** startup fails and the error names the file and line number

### Requirement: Regular trading hours only
The system SHALL drop SPX bars not fully inside 09:30-16:00 America/New_York and log how many were dropped.

#### Scenario: Pre-market row
- **WHEN** spx.csv contains a bar starting 08:00 ET
- **THEN** that bar is not used and the dropped count is logged

### Requirement: Base step
The system SHALL detect the SPX base step as the most common in-session gap between bars, unless data.base_step is set in config.

#### Scenario: Five-minute data
- **WHEN** spx.csv has 5-minute bars
- **THEN** the base step is 5 minutes

#### Scenario: Off-grid SPX bar
- **WHEN** an SPX bar lies fully inside RTH but its start is not a multiple of the base step from session open
- **THEN** startup fails naming `spx.csv` and the source line

### Requirement: As-of lookups
The system SHALL use the VIX bar close with the same start timestamp, else the latest earlier VIX bar within vix_max_staleness (default 1 day); and the rate and dividend yield of the UTC date, else the latest earlier date within max_lookback_days (default 7), else the config defaults (rate 0.04, dividend 0.015). Treasury yields in percent SHALL be converted with ln(1 + y/100).

#### Scenario: Daily VIX with minute SPX
- **WHEN** vix.csv holds daily bars and spx.csv minute bars
- **THEN** each minute bar uses the most recent daily VIX close within one day

#### Scenario: Weekend rate
- **WHEN** a bar falls on a date with no treasury row but the previous Friday has one
- **THEN** the Friday rate is used

#### Scenario: Stale VIX
- **WHEN** no VIX bar exists within vix_max_staleness before a bar
- **THEN** a VIX-based request covering that bar fails with HTTP 422 naming the timestamp
