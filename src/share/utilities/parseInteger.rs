/*
 * Port of OpenJDK 25 HotSpot parse_integer
 * (share/utilities/parseInteger.hpp)
 */

/// Parse integer with optional `k`/`m`/`g`/`t` binary suffix (`parse_integer`).
pub fn parse_integer_u64(s: &str) -> Result<u64, String> {
    let trimmed = s.trim();
    if trimmed.is_empty() {
        return Err("empty integer".into());
    }
    let (num_str, mult) = match trimmed.as_bytes().last().copied() {
        Some(b'k' | b'K') => (&trimmed[..trimmed.len() - 1], 1024u64),
        Some(b'm' | b'M') => (&trimmed[..trimmed.len() - 1], 1024u64 * 1024),
        Some(b'g' | b'G') => (&trimmed[..trimmed.len() - 1], 1024u64 * 1024 * 1024),
        Some(b't' | b'T') => (&trimmed[..trimmed.len() - 1], 1024u64 * 1024 * 1024 * 1024),
        _ => (trimmed, 1u64),
    };
    let base: u64 = if let Some(hex) = num_str.strip_prefix("0x").or_else(|| num_str.strip_prefix("0X")) {
        u64::from_str_radix(hex, 16).map_err(|e| e.to_string())?
    } else {
        num_str.parse::<u64>().map_err(|e| e.to_string())?
    };
    base.checked_mul(mult).ok_or_else(|| "integer overflow".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_integer_handles_suffixes_and_hex() {
        assert_eq!(parse_integer_u64("512k").unwrap(), 512 * 1024);
        assert_eq!(parse_integer_u64("2M").unwrap(), 2 * 1024 * 1024);
        assert_eq!(parse_integer_u64("0x10").unwrap(), 16);
    }
}
