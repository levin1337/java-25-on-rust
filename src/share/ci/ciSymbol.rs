/*
 * Port of OpenJDK 25 HotSpot ciSymbol
 * (share/ci/ciSymbol.hpp / ciSymbol.cpp)
 */

use super::ciBaseObject::CiBaseObject;

/// Compiler Interface wrapper around a VM `Symbol` (`ciSymbol`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CiSymbol {
    pub base: CiBaseObject,
    bytes: String,
}

impl CiSymbol {
    pub fn new(ident: u32, text: impl Into<String>) -> Self {
        Self {
            base: CiBaseObject::new(ident),
            bytes: text.into(),
        }
    }

    #[inline]
    pub fn as_utf8(&self) -> &str {
        &self.bytes
    }

    #[inline]
    pub fn utf8_length(&self) -> usize {
        self.bytes.len()
    }

    #[inline]
    pub fn char_at(&self, index: usize) -> Option<u8> {
        self.bytes.as_bytes().get(index).copied()
    }

    #[inline]
    pub fn equals(&self, s: &str) -> bool {
        self.bytes == s
    }

    #[inline]
    pub fn starts_with(&self, prefix: &str) -> bool {
        self.bytes.starts_with(prefix)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ci_symbol_queries() {
        let sym = CiSymbol::new(1, "java/lang/Object");
        assert!(sym.equals("java/lang/Object"));
        assert!(sym.starts_with("java/lang/"));
        assert_eq!(sym.char_at(0), Some(b'j'));
    }
}
