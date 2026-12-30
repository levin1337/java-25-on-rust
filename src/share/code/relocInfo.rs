/*
 * Port of OpenJDK 25 HotSpot RelocInfo & RelocIterator
 * (share/code/relocInfo.hpp / relocInfo.cpp)
 */

/// Relocation record type (`relocInfo::relocType`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum RelocType {
    None = 0,
    Oop = 1,
    VirtualCall = 2,
    OptVirtualCall = 3,
    StaticCall = 4,
    StaticStub = 5,
    RuntimeCall = 6,
    ExternalWord = 7,
    InternalWord = 8,
    Poll = 9,
    PollReturn = 10,
    SectionWord = 11,
    TrampolineStub = 12,
    RuntimeCallW = 13,
    Metadata = 14,
    PostCallNop = 15,
    EntryGuard = 16,
}

/// Compact relocation entry (`RelocInfo`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RelocInfo {
    pub rtype: RelocType,
    pub offset: u32,
    pub format: u8,
    pub data: u64,
}

impl RelocInfo {
    pub const fn new(rtype: RelocType, offset: u32, data: u64) -> Self {
        Self {
            rtype,
            offset,
            format: 0,
            data,
        }
    }

    #[inline]
    pub const fn is_call(&self) -> bool {
        matches!(
            self.rtype,
            RelocType::VirtualCall
                | RelocType::OptVirtualCall
                | RelocType::StaticCall
                | RelocType::RuntimeCall
                | RelocType::RuntimeCallW
        )
    }
}

/// Iterator over a slice of `RelocInfo` records (`RelocIterator`).
pub struct RelocIterator<'a> {
    records: &'a [RelocInfo],
    pos: usize,
    limit_offset: Option<u32>,
}

impl<'a> RelocIterator<'a> {
    pub fn new(records: &'a [RelocInfo]) -> Self {
        Self {
            records,
            pos: 0,
            limit_offset: None,
        }
    }

    pub fn with_range(records: &'a [RelocInfo], begin_offset: u32, end_offset: u32) -> Self {
        let start = records.partition_point(|r| r.offset < begin_offset);
        Self {
            records,
            pos: start,
            limit_offset: Some(end_offset),
        }
    }

    pub fn next_reloc(&mut self) -> Option<&'a RelocInfo> {
        let rec = self.records.get(self.pos)?;
        if let Some(lim) = self.limit_offset
            && rec.offset >= lim
        {
            return None;
        }
        self.pos += 1;
        Some(rec)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reloc_iterator_filters_range() {
        let recs = [
            RelocInfo::new(RelocType::Oop, 0x10, 1),
            RelocInfo::new(RelocType::StaticCall, 0x20, 0x1234),
            RelocInfo::new(RelocType::Poll, 0x40, 0),
        ];
        let mut it = RelocIterator::with_range(&recs, 0x18, 0x30);
        let r = it.next_reloc().unwrap();
        assert_eq!(r.rtype, RelocType::StaticCall);
        assert!(r.is_call());
        assert!(it.next_reloc().is_none());
    }
}
