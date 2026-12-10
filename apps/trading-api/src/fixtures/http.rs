//! HTTP adapters for the synthetic fixture catalog.
//!
//! Error bodies are local to these routes. They are not a canonical trading
//! error schema. Responses use `Cache-Control: no-store`.

use axum::Json;
use axum::extract::{Path, RawQuery};
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde::Serialize;

use super::catalog::{DATA_VERSION, SOURCE, find_instrument, search_instruments};
use super::series::{CandleRange, SeriesBuildError, format_cents, synthetic_candles};

const MAX_RAW_QUERY_LEN: usize = 512;
const MAX_QUERY_CHARS: usize = 100;
const DEFAULT_LIMIT: usize = 20;

#[derive(Serialize)]
struct ErrorBody {
    error: &'static str,
    detail: &'static str,
}

#[derive(Serialize)]
struct InstrumentItem<'a> {
    id: &'a str,
    symbol: &'a str,
    name: &'a str,
    currency: &'a str,
    kind: &'a str,
    source: &'static str,
}

#[derive(Serialize)]
struct InstrumentListBody<'a> {
    source: &'static str,
    synthetic: bool,
    data_version: &'static str,
    items: Vec<InstrumentItem<'a>>,
}

#[derive(Serialize)]
struct CandleBody {
    time: i64,
    open: String,
    high: String,
    low: String,
    close: String,
    volume: u64,
}

#[derive(Serialize)]
struct CandleListBody {
    instrument_id: String,
    currency: &'static str,
    range: &'static str,
    interval: &'static str,
    source: &'static str,
    synthetic: bool,
    data_version: &'static str,
    candles: Vec<CandleBody>,
}

struct InstrumentParams {
    text: String,
    limit: usize,
}

/// `GET /api/v1/fixtures/instruments`.
pub(crate) async fn list_instruments(RawQuery(query): RawQuery) -> Response {
    let params = match parse_instrument_query(query.as_deref()) {
        Ok(params) => params,
        Err(detail) => return invalid(detail),
    };
    let items = search_instruments(&params.text, params.limit)
        .into_iter()
        .map(|item| InstrumentItem {
            id: item.id,
            symbol: item.symbol,
            name: item.name,
            currency: item.currency,
            kind: item.kind,
            source: SOURCE,
        })
        .collect();
    json_response(
        StatusCode::OK,
        &InstrumentListBody {
            source: SOURCE,
            synthetic: true,
            data_version: DATA_VERSION,
            items,
        },
    )
}

/// `GET /api/v1/fixtures/instruments/{id}/candles`.
pub(crate) async fn instrument_candles(
    Path(id): Path<String>,
    RawQuery(query): RawQuery,
) -> Response {
    let range = match parse_candle_query(query.as_deref()) {
        Ok(range) => range,
        Err(detail) => return invalid(detail),
    };
    let Some(instrument) = find_instrument(&id) else {
        return unknown();
    };
    let candles = match synthetic_candles(instrument, range) {
        Ok(candles) => candles,
        Err(SeriesBuildError) => {
            return error_response(
                StatusCode::INTERNAL_SERVER_ERROR,
                "fixture_generator",
                "synthetic series could not be built",
            );
        }
    };
    json_response(
        StatusCode::OK,
        &CandleListBody {
            instrument_id: instrument.id.to_owned(),
            currency: instrument.currency,
            range: range.as_str(),
            interval: range.interval(),
            source: SOURCE,
            synthetic: true,
            data_version: DATA_VERSION,
            candles: candles
                .iter()
                .map(|candle| CandleBody {
                    time: candle.time,
                    open: format_cents(candle.open_cents),
                    high: format_cents(candle.high_cents),
                    low: format_cents(candle.low_cents),
                    close: format_cents(candle.close_cents),
                    volume: candle.volume,
                })
                .collect(),
        },
    )
}

fn invalid(detail: &'static str) -> Response {
    error_response(StatusCode::BAD_REQUEST, "invalid_parameter", detail)
}

fn unknown() -> Response {
    error_response(
        StatusCode::NOT_FOUND,
        "unknown_instrument",
        "unknown instrument",
    )
}

fn error_response(status: StatusCode, error: &'static str, detail: &'static str) -> Response {
    json_response(status, &ErrorBody { error, detail })
}

fn json_response<T: Serialize>(status: StatusCode, body: &T) -> Response {
    (
        status,
        [(header::CACHE_CONTROL, HeaderValue::from_static("no-store"))],
        Json(body),
    )
        .into_response()
}

fn parse_instrument_query(raw: Option<&str>) -> Result<InstrumentParams, &'static str> {
    let mut text = None;
    let mut limit = None;
    for (key, value) in query_pairs(raw)? {
        match key.as_str() {
            "q" => {
                if text.is_some() {
                    return Err("repeated query parameter");
                }
                if value.chars().count() > MAX_QUERY_CHARS {
                    return Err("query is too long");
                }
                text = Some(value);
            }
            "limit" => {
                if limit.is_some() {
                    return Err("repeated query parameter");
                }
                limit = Some(parse_limit(&value)?);
            }
            _ => return Err("unknown query parameter"),
        }
    }
    Ok(InstrumentParams {
        text: text.unwrap_or_default().trim().to_owned(),
        limit: limit.unwrap_or(DEFAULT_LIMIT),
    })
}

fn parse_candle_query(raw: Option<&str>) -> Result<CandleRange, &'static str> {
    let mut range = None;
    for (key, value) in query_pairs(raw)? {
        match key.as_str() {
            "range" => {
                if range.is_some() {
                    return Err("repeated query parameter");
                }
                range =
                    Some(CandleRange::parse(&value).ok_or("range must be 1D, 1W, 1M, 3M, or 1Y")?);
            }
            _ => return Err("unknown query parameter"),
        }
    }
    range.ok_or("range must be 1D, 1W, 1M, 3M, or 1Y")
}

fn query_pairs(raw: Option<&str>) -> Result<Vec<(String, String)>, &'static str> {
    let raw = raw.unwrap_or("");
    if raw.len() > MAX_RAW_QUERY_LEN {
        return Err("query string is too long");
    }
    if raw.is_empty() {
        return Ok(Vec::new());
    }
    let mut pairs = Vec::new();
    for part in raw.split('&') {
        if part.is_empty() {
            return Err("query encoding is invalid");
        }
        let (key, value) = part.split_once('=').unwrap_or((part, ""));
        pairs.push((percent_decode(key)?, percent_decode(value)?));
    }
    Ok(pairs)
}

fn parse_limit(value: &str) -> Result<usize, &'static str> {
    if value.is_empty()
        || value.len() > 2
        || !value.bytes().all(|byte| byte.is_ascii_digit())
        || (value.len() > 1 && value.starts_with('0'))
    {
        return Err("limit must be an integer from 1 to 50");
    }
    let parsed: u32 = value
        .parse()
        .map_err(|_| "limit must be an integer from 1 to 50")?;
    if (1..=50).contains(&parsed) {
        Ok(usize::try_from(parsed).map_err(|_| "limit must be an integer from 1 to 50")?)
    } else {
        Err("limit must be an integer from 1 to 50")
    }
}

fn percent_decode(input: &str) -> Result<String, &'static str> {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'+' => out.push(b' '),
            b'%' => {
                if index + 2 >= bytes.len() {
                    return Err("query encoding is invalid");
                }
                let high = hex_value(bytes[index + 1]).ok_or("query encoding is invalid")?;
                let low = hex_value(bytes[index + 2]).ok_or("query encoding is invalid")?;
                out.push((high << 4) | low);
                index += 2;
            }
            byte => out.push(byte),
        }
        index += 1;
    }
    let text = String::from_utf8(out).map_err(|_| "query encoding is invalid")?;
    if text.chars().any(char::is_control) {
        return Err("query contains a control character");
    }
    Ok(text)
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{parse_candle_query, parse_instrument_query};
    use crate::fixtures::series::CandleRange;

    #[test]
    fn instrument_query_defaults_and_trims() {
        let parsed = parse_instrument_query(None).expect("empty");
        assert_eq!(parsed.text, "");
        assert_eq!(parsed.limit, 20);
        let parsed = parse_instrument_query(Some("q=%20NvDa%20&limit=5")).expect("encoded");
        assert_eq!(parsed.text, "NvDa");
        assert_eq!(parsed.limit, 5);
        let parsed = parse_instrument_query(Some("q=%6E%76%64%61")).expect("nvda");
        assert_eq!(parsed.text, "nvda");
    }

    #[test]
    fn instrument_query_rejects_invalid_limits_and_text() {
        for raw in [
            "limit=0",
            "limit=51",
            "limit=abc",
            "limit=",
            "limit=01",
            "limit=-1",
            "limit=20&limit=3",
            "bogus=1",
            "q=%",
            "q=%ZZ",
            "q=%0A",
        ] {
            assert!(parse_instrument_query(Some(raw)).is_err(), "{raw}");
        }
        let long = format!("q={}", "a".repeat(101));
        assert!(parse_instrument_query(Some(&long)).is_err());
        let ok = format!("q={}", "a".repeat(100));
        assert_eq!(
            parse_instrument_query(Some(&ok)).expect("100").text.len(),
            100
        );
    }

    #[test]
    fn candle_query_accepts_only_the_five_ranges() {
        assert_eq!(
            parse_candle_query(Some("range=1D")).expect("1D"),
            CandleRange::OneDay
        );
        assert_eq!(
            parse_candle_query(Some("range=1Y")).expect("1Y"),
            CandleRange::OneYear
        );
        for raw in [
            None,
            Some(""),
            Some("range=1d"),
            Some("range=2Y"),
            Some("range=1M&extra=1"),
        ] {
            assert!(parse_candle_query(raw).is_err(), "{raw:?}");
        }
    }
}
