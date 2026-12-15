## ADDED Requirements

### Requirement: Black-Scholes-Merton pricing
The system SHALL price European SPX options with the Black-Scholes-Merton formula with a continuous dividend yield, using its own normal CDF accurate to at least 1e-12.

#### Scenario: Textbook reference value
- **WHEN** a call is priced with S=42, K=40, r=0.10, q=0, sigma=0.20, t=0.5
- **THEN** the price equals 4.7594 within 1e-4, and the put with the same inputs equals 0.8086 within 1e-4

#### Scenario: Put-call parity
- **WHEN** a call and a put with the same random valid inputs are priced
- **THEN** call - put equals S*e^(-q*t) - K*e^(-r*t) within 1e-9 relative

### Requirement: Greeks
The system SHALL compute delta, gamma, theta per calendar day and vega per one volatility point, and report the volatility used.

#### Scenario: Greeks match finite differences
- **WHEN** greeks are computed for valid inputs
- **THEN** each greek matches a central finite difference of the price within 1e-4 relative

### Requirement: Time to maturity from settlement
The system SHALL measure time to maturity in years of 365.25 days from the timestamp to the settlement time (PM 16:00 or AM 09:30 America/New_York on the expiration date), floored at the configured minimum (default 0.0001 years).

#### Scenario: PM settlement across DST
- **WHEN** the expiration date is 2024-03-15 with PM settlement
- **THEN** the settlement instant is 2024-03-15T20:00:00Z

#### Scenario: AM settlement in winter
- **WHEN** the expiration date is 2024-01-19 with AM settlement
- **THEN** the settlement instant is 2024-01-19T14:30:00Z

#### Scenario: Floor at expiry
- **WHEN** the timestamp is at or after the settlement instant
- **THEN** time to maturity equals the configured minimum

### Requirement: Volatility methods
The system SHALL support the volatility methods vix-raw, vix-dte-interpolation, vix-dte-blend (default) and fixed, with the blend threshold configurable (default 30 days), and with defaults that reproduce the option-bot formulas exactly.

#### Scenario: Blend at 15 days
- **WHEN** VIX is 20, days to expiry is 15 and the method is vix-dte-blend with threshold 30
- **THEN** volatility equals 0.2*0.5 + 0.2*sqrt(0.5)*0.5 within 1e-12

#### Scenario: Blend beyond threshold
- **WHEN** VIX is 20 and days to expiry is 60 with vix-dte-blend
- **THEN** volatility equals 0.2*sqrt(2) within 1e-12

#### Scenario: Fixed volatility
- **WHEN** the method is fixed with iv 0.25
- **THEN** volatility equals 0.25 regardless of VIX

### Requirement: Moneyness skew
The system SHALL, when skew is enabled (default), multiply volatility by 1 + beta_put*(1 - K/S) for puts with K/S < 1 and by 1 - beta_call*(K/S - 1) for calls with K/S > 1, choosing beta from configurable DTE buckets with the option-bot default tables, and SHALL floor the result at min_volatility (default 0.01).

#### Scenario: OTM put skew
- **WHEN** a put has K/S = 0.9, 15 days to expiry and default betas
- **THEN** the skew factor is 1.05

#### Scenario: ATM and ITM unchanged
- **WHEN** a put has K/S >= 1 or a call has K/S <= 1
- **THEN** the skew factor is 1

#### Scenario: Floor
- **WHEN** a deep OTM call would get volatility at or below zero
- **THEN** the volatility used equals min_volatility

#### Scenario: Skew disabled
- **WHEN** skew is disabled in config or by the request
- **THEN** the skew factor is 1 for every option

### Requirement: Tick rounding
The system SHALL, when tick rounding is on (default), round prices below 3.00 to the nearest 0.05 and other prices to the nearest 0.10.

#### Scenario: Rounding
- **WHEN** prices 2.12, 2.98 and 12.34 are rounded
- **THEN** the results are 2.10, 3.00 and 12.30
