/*
 * Port of OpenJDK 25 HotSpot MethodMatcher / BasicMatcher
 * (share/compiler/methodMatcher.hpp / methodMatcher.cpp)
 */

/// Glob-style wildcard matcher (`*` matches 0+ chars, `?` matches 1 char) used by
/// `CompilerOracle` and `CompilerDirectives`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BasicMatcher {
    pub class_pattern: String,
    pub method_pattern: String,
    pub signature_pattern: Option<String>,
}

impl BasicMatcher {
    pub fn parse(spec: &str) -> Result<Self, String> {
        let trimmed = spec.trim();
        if trimmed.is_empty() {
            return Err("empty method matcher pattern".into());
        }
        // Format: class.method[(sig)] or class::method[(sig)]
        let (head, sig) = if let Some(idx) = trimmed.find('(') {
            (&trimmed[..idx], Some(trimmed[idx..].to_string()))
        } else {
            (trimmed, None)
        };
        let (cls, meth) = if let Some(idx) = head.rfind("::") {
            (&head[..idx], &head[idx + 2..])
        } else if let Some(idx) = head.rfind('.') {
            (&head[..idx], &head[idx + 1..])
        } else {
            ("*", head)
        };
        Ok(Self {
            class_pattern: cls.replace('.', "/"),
            method_pattern: meth.to_string(),
            signature_pattern: sig,
        })
    }

    pub fn matches(&self, class_name: &str, method_name: &str, signature: &str) -> bool {
        let norm_cls = class_name.replace('.', "/");
        if !wildcard_match(&self.class_pattern, &norm_cls) {
            return false;
        }
        if !wildcard_match(&self.method_pattern, method_name) {
            return false;
        }
        if let Some(ref sig) = self.signature_pattern
            && !wildcard_match(sig, signature)
        {
            return false;
        }
        true
    }
}

pub type MethodMatcher = BasicMatcher;

/// Classic wildcard matching (`*` = any sequence, `?` = single byte).
pub fn wildcard_match(pattern: &str, text: &str) -> bool {
    let p = pattern.as_bytes();
    let t = text.as_bytes();
    let (mut pi, mut ti) = (0usize, 0usize);
    let (mut star_idx, mut match_idx) = (None, 0usize);

    while ti < t.len() {
        if pi < p.len() && (p[pi] == b'?' || p[pi] == t[ti]) {
            pi += 1;
            ti += 1;
        } else if pi < p.len() && p[pi] == b'*' {
            star_idx = Some(pi);
            match_idx = ti;
            pi += 1;
        } else if let Some(si) = star_idx {
            pi = si + 1;
            match_idx += 1;
            ti = match_idx;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == b'*' {
        pi += 1;
    }
    pi == p.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn method_matcher_glob_patterns() {
        let m = BasicMatcher::parse("java/lang/String.*(I)*").unwrap();
        assert!(m.matches("java/lang/String", "charAt", "(I)C"));
        assert!(!m.matches("java/lang/Object", "charAt", "(I)C"));
        assert!(!m.matches("java/lang/String", "length", "()I"));
    }
}
