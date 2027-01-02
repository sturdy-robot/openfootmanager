//! Scratch (job wboard-9): switches read from the environment. Unset means the code as it is.
use std::sync::OnceLock;

pub(crate) struct Switches {
    pub cash_only: bool,
    pub last: Option<u32>,
    pub lambda: Option<f64>,
}

pub(crate) fn switches() -> &'static Switches {
    static SWITCHES: OnceLock<Switches> = OnceLock::new();
    SWITCHES.get_or_init(|| {
        let read = |name: &str| std::env::var(name).ok();
        let cash_only = match read("OFM_MONEY").as_deref() {
            None | Some("V3") => false,
            Some("V2") => true,
            other => panic!("OFM_MONEY {other:?}"),
        };
        let last: Option<u32> = read("OFM_LAST").map(|v| v.parse().expect("0..=3"));
        assert!(last.is_none_or(|n| n <= 3), "OFM_LAST {last:?}");
        let lambda: Option<f64> = read("OFM_LAMBDA").map(|v| v.parse().expect("a lambda"));
        println!(
            "SWITCHES money {} last {} lambda {}",
            if cash_only { "V2" } else { "V3" },
            last.map_or("unset".to_string(), |v| v.to_string()),
            lambda.map_or("unset".to_string(), |v| v.to_string()),
        );
        Switches { cash_only, last, lambda }
    })
}
