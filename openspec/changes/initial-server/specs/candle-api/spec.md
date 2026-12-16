## ADDED Requirements

### Requirement: Candles endpoint
The system SHALL serve GET /v1/candles with required parameters strike, expiration (YYYY-MM-DD), right (call|put), start and end (UTC ms), interval, and optional settlement (pm default | am), vol_method, iv, rate, div_yield, skew (bool), greeks (bool, default false), tick_round (bool, default true) and format (json default | csv).

#### Scenario: Basic JSON request
- **WHEN** a valid request is made for a span covered by data
- **THEN** the response is 200 with meta (echoed inputs and model settings used) and candles of t, o, h, l, c

#### Scenario: CSV output
- **WHEN** format=csv
- **THEN** the response is text/csv with header t,o,h,l,c (plus greek columns when greeks=true)

#### Scenario: Greeks
- **WHEN** greeks=true
- **THEN** each candle also has delta, gamma, theta, vega and iv at its close

### Requirement: Request validation
The system SHALL reject with HTTP 400 and a JSON error {error:{code,message}}: strike not a positive multiple of strike_step (default 5), unparseable expiration, unknown right or settlement, start >= end, interval not of the form Nm, Nh or 1d, interval not a multiple of the base step, am settlement on a date that is not the third Friday of its month, and requests whose candle count would exceed max_candles (default 100000).

#### Scenario: Bad strike
- **WHEN** strike=4502
- **THEN** the response is 400 with code invalid_strike

#### Scenario: Interval not a multiple of base step
- **WHEN** the base step is 5 minutes and interval=3m
- **THEN** the response is 400 with code invalid_interval

#### Scenario: AM on a non-monthly date
- **WHEN** settlement=am and expiration is not a third Friday
- **THEN** the response is 400 with code invalid_settlement

#### Scenario: Fixed method without iv
- **WHEN** vol_method=fixed and iv is missing
- **THEN** the response is 422 with code missing_iv

#### Scenario: Oversized pricing work
- **WHEN** more than `api.max_base_bars` (default 200000) SPX bars are selected
- **THEN** the response is 400 with `too_much_work`, naming the count and limit

#### Scenario: Oversized output
- **WHEN** more than `api.max_candles` output buckets are selected
- **THEN** the response is 400 with `too_many_candles` before pricing, as with the base-bar limit

#### Scenario: Numerical request limits
- **WHEN** a request supplies iv outside (0, 5], rate outside [-0.1, 0.5], div_yield outside [0, 0.2], or strike above 100000
- **THEN** the response is 400 with `invalid_parameter` naming the field; strike increments are compared in integer cents

The system SHALL reject settlement instants more than 3652.5 days (10 model years) after `start` with JSON HTTP 400 and code `invalid_expiration`.

#### Scenario: Expiration exceeds the maturity horizon
- **WHEN** a fixed-IV put for a span in March 2024 supplies `expiration=9999-12-31`, `iv=0.25` and `rate=-0.1`
- **THEN** the response is 400 with `invalid_expiration`, before pricing

#### Scenario: Non-finite results
- **WHEN** a calculated price or requested greek is non-finite
- **THEN** the response is JSON 500 with `internal_error`, including for CSV requests

### Requirement: Candle construction
The system SHALL price each SPX base bar at its open (bar start), high and low (bar midpoint) and close (bar end), set the bar high and low to the max and min of these four values, and aggregate bars into buckets aligned to the 09:30 ET session open with the last bucket cut at session end, 1d being one bucket per session; candle t is the bucket start.

#### Scenario: OHLC invariant
- **WHEN** any candles are returned
- **THEN** every candle has l <= o <= h and l <= c <= h

#### Scenario: Put moves opposite to SPX
- **WHEN** SPX rises over a bar
- **THEN** the call candle closes above its open and the put candle closes below its open

#### Scenario: Hourly alignment
- **WHEN** interval=1h on 1-minute data
- **THEN** buckets start at 09:30, 10:30, ... 15:30 ET and the last covers 15:30-16:00

#### Scenario: Aggregation consistency
- **WHEN** the same span is requested at 1m and at 5m without tick rounding
- **THEN** each 5m candle has the first 1m open, the max 1m high, the min 1m low and the last 1m close of its bucket

### Requirement: Span and expiry handling
The system SHALL use only base bars with start >= start, start < end and start < the settlement instant, and return 200 with an empty candles list when none match.

#### Scenario: Span past expiry
- **WHEN** end is after the settlement instant
- **THEN** no candle starts at or after the settlement instant

#### Scenario: No data in span
- **WHEN** the span has no SPX data
- **THEN** the response is 200 with an empty candles list

### Requirement: Service endpoints
The system SHALL serve GET /healthz, GET /v1/data (data coverage: first and last timestamp, base step, which optional files were loaded), GET /openapi.json and Swagger UI at /docs.

#### Scenario: Data coverage
- **WHEN** GET /v1/data is called
- **THEN** the response lists the SPX first and last timestamps, the base step in ms and loaded flags for vix, treasury and dividends
