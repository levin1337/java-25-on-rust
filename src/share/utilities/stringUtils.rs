/*
 * Port of OpenJDK 25 HotSpot StringUtils
 * (share/utilities/stringUtils.hpp / stringUtils.cpp)
 */

/// Port of HotSpot `StringUtils`.
pub struct StringUtils;

impl StringUtils {
    /// Dice coefficient string similarity in `[0.0, 1.0]` (`StringUtils::similarity`).
    pub fn similarity(str1: &str, str2: &str) -> f64 {
        let b1 = str1.as_bytes();
        let b2 = str2.as_bytes();
        if b1.len() < 2 || b2.len() < 2 {
            return if str1 == str2 { 1.0 } else { 0.0 };
        }
        let mut hits = 0usize;
        let mut used = vec![false; b2.len() - 1];
        for i in 0..b1.len() - 1 {
            for j in 0..b2.len() - 1 {
                if !used[j] && b1[i] == b2[j] && b1[i + 1] == b2[j + 1] {
                    used[j] = true;
                    hits += 1;
                    break;
                }
            }
        }
        (2.0 * hits as f64) / ((b1.len() - 1 + b2.len() - 1) as f64)
    }
}
