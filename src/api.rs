use crate::{
    candles::build_candles,
    config::Config,
    data::{Coverage, MarketData},
    types::{ApiError, CandleFormat, CandleRequest, CandleResponse},
};
use axum::{
    Json, Router,
    extract::{Query, State, rejection::QueryRejection},
    http::{StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use chrono::NaiveDate;
use serde::{Serialize, de::DeserializeOwned};
use std::{collections::HashMap, str::FromStr, sync::Arc};
use utoipa::{OpenApi, ToSchema};
use utoipa_swagger_ui::SwaggerUi;

#[derive(Clone)]
pub struct AppState {
    data: Arc<MarketData>,
    config: Arc<Config>,
}

impl AppState {
    pub fn new(data: MarketData, config: Config) -> Self {
        Self {
            data: Arc::new(data),
            config: Arc::new(config),
        }
    }
}

#[derive(OpenApi)]
#[openapi(paths(candle_handler, coverage, health))]
struct ApiDoc;

pub fn router(state: AppState) -> Router {
    let mut openapi = ApiDoc::openapi();
    openapi.info.description = Some(format!(
        "Synthetic, theoretical SPX option candles. Licensed under AGPL-3.0-only; source: {}",
        state.config.api.source_url
    ));
    Router::new()
        .route("/v1/candles", get(candle_handler))
        .route("/v1/data", get(coverage))
        .route("/healthz", get(health))
        .fallback(|| async { ApiError::NotFound })
        .with_state(state)
        .merge(SwaggerUi::new("/docs").url("/openapi.json", openapi))
}

#[derive(Serialize, ToSchema)]
struct ErrorResponse {
    error: ErrorDetail,
}

#[derive(Serialize, ToSchema)]
struct ErrorDetail {
    code: &'static str,
    message: String,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = StatusCode::from_u16(self.status()).expect("fixed HTTP error status");
        let error = ErrorDetail {
            code: self.code(),
            message: self.to_string(),
        };
        (status, Json(ErrorResponse { error })).into_response()
    }
}

fn enum_value<T: DeserializeOwned>(value: &str, error: ApiError) -> Result<T, ApiError> {
    use serde::de::value::{Error, StrDeserializer};
    T::deserialize(StrDeserializer::<Error>::new(value)).map_err(|_| error)
}

fn value<T: FromStr>(s: &str, error: ApiError) -> Result<T, ApiError> {
    s.parse().map_err(|_| error)
}

fn optional<T: FromStr>(
    query: &HashMap<String, String>,
    key: &'static str,
) -> Result<Option<T>, ApiError> {
    query
        .get(key)
        .map(|s| value(s, ApiError::InvalidParameter(key)))
        .transpose()
}

fn parse_request(query: HashMap<String, String>) -> Result<CandleRequest, ApiError> {
    let get = |key| query.get(key).map(String::as_str);
    let expiration = get("expiration").ok_or(ApiError::InvalidExpiration)?;
    let date = NaiveDate::parse_from_str(expiration, "%Y-%m-%d")
        .ok()
        .filter(|date| expiration.len() == 10 && date.to_string() == expiration)
        .ok_or(ApiError::InvalidExpiration)?;
    Ok(CandleRequest {
        strike: value(get("strike").unwrap_or(""), ApiError::InvalidStrike)?,
        expiration: date,
        right: enum_value(get("right").unwrap_or(""), ApiError::InvalidRight)?,
        start: value(get("start").unwrap_or(""), ApiError::InvalidSpan)?,
        end: value(get("end").unwrap_or(""), ApiError::InvalidSpan)?,
        interval: get("interval").ok_or(ApiError::InvalidInterval)?.to_owned(),
        settlement: enum_value(
            get("settlement").unwrap_or("pm"),
            ApiError::InvalidSettlement,
        )?,
        vol_method: get("vol_method")
            .map(|s| enum_value(s, ApiError::InvalidParameter("vol_method")))
            .transpose()?,
        iv: optional(&query, "iv")?,
        rate: optional(&query, "rate")?,
        div_yield: optional(&query, "div_yield")?,
        skew: optional(&query, "skew")?,
        greeks: optional(&query, "greeks")?.unwrap_or_default(),
        tick_round: optional(&query, "tick_round")?,
        format: enum_value(
            get("format").unwrap_or("json"),
            ApiError::InvalidParameter("format"),
        )?,
    })
}

#[utoipa::path(
    get, path = "/v1/candles", params(CandleRequest),
    responses(
        (status = 200, description = "Synthetic candles", content((CandleResponse = "application/json"), (String = "text/csv"))),
        (status = 400, description = "Invalid request", body = ErrorResponse),
        (status = 422, description = "Missing required volatility data", body = ErrorResponse),
        (status = 500, description = "Internal error", body = ErrorResponse)
    )
)]
async fn candle_handler(
    State(state): State<AppState>,
    query: Result<Query<Vec<(String, String)>>, QueryRejection>,
) -> Result<Response, ApiError> {
    let Query(query) = query.map_err(|_| ApiError::InvalidParameter("query"))?;
    let mut params = HashMap::with_capacity(query.len());
    for (key, value) in query {
        if params.insert(key, value).is_some() {
            return Err(ApiError::InvalidParameter("query"));
        }
    }
    let request = parse_request(params)?;
    tokio::task::spawn_blocking(move || {
        let format = request.format;
        let response = build_candles(&state.data, &state.config.model, &state.config.api, request)?;
        match format {
            CandleFormat::Json => Ok(Json(response).into_response()),
            CandleFormat::Csv => {
                Ok(([(header::CONTENT_TYPE, "text/csv")], csv(response)?).into_response())
            }
        }
    })
    .await
    .map_err(|e| {
        tracing::error!(error = %e, "candle task failed");
        ApiError::Internal
    })?
}

fn csv(response: CandleResponse) -> Result<Vec<u8>, ApiError> {
    let mut writer = csv::WriterBuilder::new()
        .has_headers(false)
        .from_writer(Vec::new());
    let write = || -> Result<Vec<u8>, csv::Error> {
        if response.meta.request.greeks {
            writer.write_record([
                "t", "o", "h", "l", "c", "delta", "gamma", "theta", "vega", "iv",
            ])?;
        } else {
            writer.write_record(["t", "o", "h", "l", "c"])?;
        }
        for c in response.candles {
            writer.serialize(c)?;
        }
        Ok(writer.into_inner().map_err(|e| e.into_error())?)
    };
    write().map_err(|e| {
        tracing::error!(error = %e, "failed to serialize candle CSV");
        ApiError::Internal
    })
}

#[derive(Serialize, ToSchema)]
struct DataResponse {
    #[serde(flatten)]
    coverage: Coverage,
    source_url: String,
}

#[utoipa::path(get, path = "/v1/data", responses((status = 200, body = DataResponse)))]
async fn coverage(State(state): State<AppState>) -> Json<DataResponse> {
    Json(DataResponse {
        coverage: state.data.coverage(),
        source_url: state.config.api.source_url.clone(),
    })
}

#[derive(Serialize, ToSchema)]
struct Health {
    status: &'static str,
}

#[utoipa::path(get, path = "/healthz", responses((status = 200, body = Health)))]
async fn health() -> Json<Health> {
    Json(Health { status: "ok" })
}
