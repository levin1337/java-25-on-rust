/*
 * Port of OpenJDK 25 HotSpot SerializeClosure
 * (share/cds/serializeClosure.hpp)
 */

/// Binary reader/writer closure for CDS archive header/root serialization (`SerializeClosure`).
pub trait SerializeClosure {
    fn reading(&self) -> bool;
    fn do_u4(&mut self, val: &mut u32);
    fn do_u8(&mut self, val: &mut u64);
    fn do_tag(&mut self, tag: i32) {
        let mut t = tag as u32;
        self.do_u4(&mut t);
        debug_assert_eq!(t as i32, tag, "CDS SerializeClosure tag mismatch");
    }
}

/// Writing closure (`WriteClosure`).
#[derive(Clone, Debug, Default)]
pub struct WriteClosure {
    words: Vec<u64>,
}

impl WriteClosure {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn words(&self) -> &[u64] {
        &self.words
    }
}

impl SerializeClosure for WriteClosure {
    fn reading(&self) -> bool {
        false
    }

    fn do_u4(&mut self, val: &mut u32) {
        self.words.push(*val as u64);
    }

    fn do_u8(&mut self, val: &mut u64) {
        self.words.push(*val);
    }
}

/// Reading closure (`ReadClosure`).
#[derive(Clone, Debug)]
pub struct ReadClosure<'a> {
    words: &'a [u64],
    pos: usize,
}

impl<'a> ReadClosure<'a> {
    pub fn new(words: &'a [u64]) -> Self {
        Self { words, pos: 0 }
    }
}

impl<'a> SerializeClosure for ReadClosure<'a> {
    fn reading(&self) -> bool {
        true
    }

    fn do_u4(&mut self, val: &mut u32) {
        *val = self.words.get(self.pos).copied().unwrap_or(0) as u32;
        self.pos += 1;
    }

    fn do_u8(&mut self, val: &mut u64) {
        *val = self.words.get(self.pos).copied().unwrap_or(0);
        self.pos += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serialize_closure_roundtrip() {
        let mut w = WriteClosure::new();
        let mut a = 42u32;
        let mut b = 0x1234_5678_9abc_def0u64;
        w.do_u4(&mut a);
        w.do_u8(&mut b);
        w.do_tag(0x55AA);

        let mut r = ReadClosure::new(w.words());
        let (mut a2, mut b2) = (0u32, 0u64);
        r.do_u4(&mut a2);
        r.do_u8(&mut b2);
        r.do_tag(0x55AA);
        assert_eq!(a2, 42);
        assert_eq!(b2, 0x1234_5678_9abc_def0);
    }
}
