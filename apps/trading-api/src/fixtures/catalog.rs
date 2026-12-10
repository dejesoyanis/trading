//! Illustrative fixture catalog.
//!
//! Symbols and names are labels for a stable local id. They are not
//! authoritative instrument metadata and they are not a broker contract.

/// Wire marker for every fixture payload. This is not a market-data vendor.
pub(crate) const SOURCE: &str = "SYNTHETIC_FIXTURE";

/// Revision of the deterministic fixture generator.
pub(crate) const DATA_VERSION: &str = "fixture-v1";

/// One synthetic catalog row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct FixtureInstrument {
    /// Stable fixture id. This is never used as a filesystem path.
    pub id: &'static str,
    /// Illustrative ticker.
    pub symbol: &'static str,
    /// Illustrative display name.
    pub name: &'static str,
    /// Illustrative currency code.
    pub currency: &'static str,
    /// `stock` or `etf`. Illustrative only.
    pub kind: &'static str,
    /// Stable seed for the price generator.
    pub seed: u32,
}

/// Catalog order is symbol, then id. Search preserves this order.
pub(crate) const CATALOG: &[FixtureInstrument] = &[
    FixtureInstrument {
        id: "fixture-aapl",
        symbol: "AAPL",
        name: "Apple Inc.",
        currency: "USD",
        kind: "stock",
        seed: 1_101,
    },
    FixtureInstrument {
        id: "fixture-amzn",
        symbol: "AMZN",
        name: "Amazon.com Inc.",
        currency: "USD",
        kind: "stock",
        seed: 1_201,
    },
    FixtureInstrument {
        id: "fixture-googl",
        symbol: "GOOGL",
        name: "Alphabet Inc.",
        currency: "USD",
        kind: "stock",
        seed: 1_301,
    },
    FixtureInstrument {
        id: "fixture-msft",
        symbol: "MSFT",
        name: "Microsoft Corporation",
        currency: "USD",
        kind: "stock",
        seed: 1_401,
    },
    FixtureInstrument {
        id: "fixture-nvda",
        symbol: "NVDA",
        name: "NVIDIA Corporation",
        currency: "USD",
        kind: "stock",
        seed: 1_501,
    },
    FixtureInstrument {
        id: "fixture-qqq",
        symbol: "QQQ",
        name: "Invesco QQQ Trust",
        currency: "USD",
        kind: "etf",
        seed: 1_601,
    },
    FixtureInstrument {
        id: "fixture-spy",
        symbol: "SPY",
        name: "SPDR S&P 500 ETF Trust",
        currency: "USD",
        kind: "etf",
        seed: 1_701,
    },
    FixtureInstrument {
        id: "fixture-tsla",
        symbol: "TSLA",
        name: "Tesla Inc.",
        currency: "USD",
        kind: "stock",
        seed: 1_801,
    },
];

/// Returns the catalog row for an exact id.
///
/// The id is compared as text. It is not joined to a path and it is not
/// resolved through any external service.
pub(crate) fn find_instrument(id: &str) -> Option<&'static FixtureInstrument> {
    if id.len() > 32 || !id.is_ascii() {
        return None;
    }
    CATALOG.iter().find(|item| item.id == id)
}

/// Case-insensitive symbol or name search.
///
/// An empty needle returns the catalog. `limit` is applied after filtering.
/// Callers reject limits outside `1..=50` before calling this function.
pub(crate) fn search_instruments(query: &str, limit: usize) -> Vec<&'static FixtureInstrument> {
    let needle = query.trim();
    CATALOG
        .iter()
        .filter(|item| instrument_matches(item, needle))
        .take(limit)
        .collect()
}

fn instrument_matches(item: &FixtureInstrument, needle: &str) -> bool {
    if needle.is_empty() {
        return true;
    }
    contains_ascii_ignore_case(item.symbol, needle) || contains_ascii_ignore_case(item.name, needle)
}

fn contains_ascii_ignore_case(haystack: &str, needle: &str) -> bool {
    if needle.is_empty() {
        return true;
    }
    let haystack = haystack.as_bytes();
    let needle = needle.as_bytes();
    if needle.len() > haystack.len() {
        return false;
    }
    haystack
        .windows(needle.len())
        .any(|window| window.eq_ignore_ascii_case(needle))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::{CATALOG, find_instrument, search_instruments};

    #[test]
    fn catalog_has_the_stable_ids() {
        let ids: BTreeSet<&str> = CATALOG.iter().map(|item| item.id).collect();
        assert_eq!(ids.len(), CATALOG.len());
        assert!(ids.len() >= 8);
        for id in [
            "fixture-aapl",
            "fixture-msft",
            "fixture-nvda",
            "fixture-spy",
            "fixture-amzn",
            "fixture-googl",
            "fixture-tsla",
            "fixture-qqq",
        ] {
            assert!(ids.contains(id), "{id}");
        }
        let mut seeds = BTreeSet::new();
        for item in CATALOG {
            assert!(seeds.insert(item.seed));
            assert_eq!(item.currency, "USD");
            assert!(item.kind == "stock" || item.kind == "etf");
            assert!(item.id.starts_with("fixture-"));
        }
    }

    #[test]
    fn search_is_case_insensitive_trimmed_and_ordered() {
        let nvda = search_instruments("  NvDa ", 20);
        assert_eq!(nvda.len(), 1);
        assert_eq!(nvda[0].id, "fixture-nvda");

        let apple = search_instruments("aPpLe", 20);
        assert_eq!(apple.len(), 1);
        assert_eq!(apple[0].symbol, "AAPL");

        let trusts = search_instruments("trust", 20);
        assert_eq!(
            trusts.iter().map(|item| item.symbol).collect::<Vec<_>>(),
            vec!["QQQ", "SPY"]
        );

        let all = search_instruments("   ", 20);
        assert_eq!(all.len(), CATALOG.len());
        let symbols: Vec<&str> = all.iter().map(|item| item.symbol).collect();
        let mut sorted = symbols.clone();
        sorted.sort_unstable();
        assert_eq!(symbols, sorted);
        assert_eq!(search_instruments("", 20), search_instruments(" ", 20));
    }

    #[test]
    fn search_applies_the_limit_without_reordering() {
        let first = search_instruments("", 1);
        assert_eq!(first.len(), 1);
        assert_eq!(first[0].symbol, "AAPL");
        let three: Vec<&str> = search_instruments("", 3)
            .iter()
            .map(|item| item.symbol)
            .collect();
        assert_eq!(three, vec!["AAPL", "AMZN", "GOOGL"]);
        assert!(search_instruments("zzzz", 20).is_empty());
    }

    #[test]
    fn unknown_id_is_absent_and_lookup_does_not_need_a_path() {
        assert!(find_instrument("fixture-aapl").is_some());
        assert!(find_instrument("fixture-nope").is_none());
        assert!(find_instrument("../fixture-aapl").is_none());
        assert!(find_instrument("fixture-aapl/../../etc/passwd").is_none());
        assert!(find_instrument("FIXTURE-AAPL").is_none());
    }
}
