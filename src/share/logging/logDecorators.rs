/*
 * Port of OpenJDK 25 HotSpot LogDecorators
 * (share/logging/logDecorators.hpp / logDecorators.cpp)
 */

/// Bitmask of enabled `-Xlog` line decorators (`LogDecorators`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LogDecorators(u32);

impl LogDecorators {
    pub const TIME_BIT: u32 = 1 << 0;
    pub const UTCTIME_BIT: u32 = 1 << 1;
    pub const UPTIME_BIT: u32 = 1 << 2;
    pub const TIMEMILLIS_BIT: u32 = 1 << 3;
    pub const UPTIMEMILLIS_BIT: u32 = 1 << 4;
    pub const TIMENANOS_BIT: u32 = 1 << 5;
    pub const UPTIMENANOS_BIT: u32 = 1 << 6;
    pub const HOSTNAME_BIT: u32 = 1 << 7;
    pub const PID_BIT: u32 = 1 << 8;
    pub const TID_BIT: u32 = 1 << 9;
    pub const LEVEL_BIT: u32 = 1 << 10;
    pub const TAGS_BIT: u32 = 1 << 11;

    pub const DEFAULT_DECORATORS: u32 = Self::UPTIME_BIT | Self::LEVEL_BIT | Self::TAGS_BIT;

    pub const fn new(mask: u32) -> Self {
        Self(mask)
    }

    pub const fn default_decorators() -> Self {
        Self(Self::DEFAULT_DECORATORS)
    }

    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    pub const fn is_decorator(self, bit: u32) -> bool {
        (self.0 & bit) != 0
    }

    pub fn parse(spec: &str) -> Result<Self, String> {
        if spec == "none" {
            return Ok(Self(0));
        }
        let mut mask = 0u32;
        for part in spec.split(',') {
            match part.trim() {
                "time" | "t" => mask |= Self::TIME_BIT,
                "utctime" | "utc" => mask |= Self::UTCTIME_BIT,
                "uptime" | "u" => mask |= Self::UPTIME_BIT,
                "timemillis" | "tm" => mask |= Self::TIMEMILLIS_BIT,
                "uptimemillis" | "um" => mask |= Self::UPTIMEMILLIS_BIT,
                "timenanos" | "tn" => mask |= Self::TIMENANOS_BIT,
                "uptimenanos" | "un" => mask |= Self::UPTIMENANOS_BIT,
                "hostname" | "hn" => mask |= Self::HOSTNAME_BIT,
                "pid" | "p" => mask |= Self::PID_BIT,
                "tid" | "ti" => mask |= Self::TID_BIT,
                "level" | "l" => mask |= Self::LEVEL_BIT,
                "tags" | "tg" => mask |= Self::TAGS_BIT,
                other => return Err(format!("unknown log decorator: {other}")),
            }
        }
        Ok(Self(mask))
    }
}

impl Default for LogDecorators {
    fn default() -> Self {
        Self::default_decorators()
    }
}
