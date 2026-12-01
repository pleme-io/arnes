use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash)]
pub enum Breakpoint {
    #[default]
    None,
    FiveMinutes,
    OneHour,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct CacheControl {
    #[serde(rename = "type")]
    kind: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    ttl: Option<&'static str>,
}

impl Breakpoint {
    #[must_use]
    pub const fn control(self) -> Option<CacheControl> {
        match self {
            Self::None => None,
            Self::FiveMinutes => Some(CacheControl { kind: "ephemeral", ttl: None }),
            Self::OneHour => Some(CacheControl { kind: "ephemeral", ttl: Some("1h") }),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash)]
pub struct Breakpoints {
    pub tools: Breakpoint,
    pub system: Breakpoint,
    pub tail: Breakpoint,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash)]
pub struct CachePlan(Breakpoints);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("a one-hour breakpoint on {later} follows a five-minute one on {earlier}; a longer TTL must come first")]
pub struct CacheOrderError {
    pub earlier: &'static str,
    pub later: &'static str,
}

impl TryFrom<Breakpoints> for CachePlan {
    type Error = CacheOrderError;

    fn try_from(b: Breakpoints) -> Result<Self, CacheOrderError> {
        let order = [("tools", b.tools), ("system", b.system), ("tail", b.tail)];
        let first_short = order.iter().find(|(_, p)| *p == Breakpoint::FiveMinutes);
        let long_after = first_short.and_then(|(at, _)| order.iter().skip_while(|(n, _)| n != at).find(|(_, p)| *p == Breakpoint::OneHour).map(|(later, _)| (*at, *later)));
        match long_after {
            Some((earlier, later)) => Err(CacheOrderError { earlier, later }),
            None => Ok(Self(b)),
        }
    }
}

impl CachePlan {
    pub const OFF: Self = Self(Breakpoints { tools: Breakpoint::None, system: Breakpoint::None, tail: Breakpoint::None });

    #[must_use]
    pub const fn breakpoints(self) -> Breakpoints {
        self.0
    }

    #[must_use]
    pub const fn tools(self) -> Breakpoint {
        self.0.tools
    }

    #[must_use]
    pub const fn system(self) -> Breakpoint {
        self.0.system
    }

    #[must_use]
    pub const fn tail(self) -> Breakpoint {
        self.0.tail
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_one_hour_breakpoint_after_a_five_minute_one_is_refused_and_the_reverse_is_not() {
        let (none, five, hour) = (Breakpoint::None, Breakpoint::FiveMinutes, Breakpoint::OneHour);
        let plan = |tools, system, tail| CachePlan::try_from(Breakpoints { tools, system, tail });
        assert_eq!(plan(five, hour, none), Err(CacheOrderError { earlier: "tools", later: "system" }));
        assert_eq!(plan(none, five, hour), Err(CacheOrderError { earlier: "system", later: "tail" }));
        assert_eq!(plan(five, none, hour), Err(CacheOrderError { earlier: "tools", later: "tail" }));
        for ok in [(hour, hour, five), (hour, five, five), (none, hour, none), (five, five, five), (none, none, none)] {
            assert!(plan(ok.0, ok.1, ok.2).is_ok(), "{ok:?}");
        }
        assert_eq!(CachePlan::default(), CachePlan::OFF);
    }

    #[test]
    fn the_five_minute_ttl_is_the_default_and_carries_no_ttl_field() {
        assert_eq!(serde_json::to_string(&Breakpoint::FiveMinutes.control()).unwrap(), r#"{"type":"ephemeral"}"#);
        assert_eq!(serde_json::to_string(&Breakpoint::OneHour.control()).unwrap(), r#"{"type":"ephemeral","ttl":"1h"}"#);
        assert_eq!(Breakpoint::None.control(), None);
    }
}
