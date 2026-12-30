//! Disposable #1680 experiments. One policy per process, including the nightly reproduction.
use std::sync::LazyLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arm {
    Control,
    Rested,
    Individual,
    EarlyWeek,
    Reserves,
}

pub static ARM: LazyLock<Arm> = LazyLock::new(|| match std::env::var("ARM") {
    Err(std::env::VarError::NotPresent) => Arm::Control,
    Ok(name) => parse(&name),
    Err(error) => panic!("invalid ARM: {error}"),
});

fn parse(name: &str) -> Arm {
    match name {
        "control" => Arm::Control,
        "rested" => Arm::Rested,
        "individual" => Arm::Individual,
        "early_week" => Arm::EarlyWeek,
        "reserves" => Arm::Reserves,
        _ => panic!("unknown ARM: {name:?}"),
    }
}

impl Arm {
    pub fn name(self) -> &'static str {
        match self {
            Self::Control => "control",
            Self::Rested => "rested",
            Self::Individual => "individual",
            Self::EarlyWeek => "early_week",
            Self::Reserves => "reserves",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Given a typo, when selecting a run, then it cannot silently become control.
    #[test]
    #[should_panic(expected = "unknown ARM")]
    fn an_unknown_arm_stops_the_run() {
        parse("rest");
    }
}
