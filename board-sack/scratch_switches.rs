//! Scratch (job wboard-9): switches read from the environment. Unset means the code as it is.
use std::sync::OnceLock;

pub(crate) struct Switches {
    pub cash_only: bool,
    pub cap: bool,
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
        let cap = match read("OFM_CAP").as_deref() {
            None | Some("on") => true,
            Some("off") => false,
            other => panic!("OFM_CAP {other:?}"),
        };
        let lambda: Option<f64> = read("OFM_LAMBDA").map(|v| v.parse().expect("a lambda"));
        println!(
            "SWITCHES money {} cap {} lambda {}",
            if cash_only { "V2" } else { "V3" },
            if cap { "on" } else { "off" },
            lambda.map_or("unset".to_string(), |v| v.to_string()),
        );
        Switches { cash_only, cap, lambda }
    })
}
