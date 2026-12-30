/*
 * Port of OpenJDK 25 HotSpot BSMAttributeEntry / BSMAttributeEntries
 * (share/oops/bsmAttribute.hpp, bsmAttribute.cpp)
 *
 * Compact flat-array storage for the classfile `BootstrapMethods` attribute:
 * - `_offsets`: Array<u32> mapping BSM attribute index -> offset in `_bootstrap_methods`
 * - `_bootstrap_methods`: Array<u16> storing `[bsmi, argc, arg_0, ..., arg_{argc-1}]`
 */

/// View over a single `BootstrapMethods` attribute entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BSMAttributeEntry {
    pub bootstrap_method_index: u16,
    pub arguments: Vec<u16>,
}

impl BSMAttributeEntry {
    pub const BSMI_OFFSET: usize = 0;
    pub const ARGC_OFFSET: usize = 1;
    pub const ARGV_OFFSET: usize = 2;

    #[inline]
    pub fn new(bootstrap_method_index: u16, arguments: Vec<u16>) -> Self {
        Self {
            bootstrap_method_index,
            arguments,
        }
    }

    #[inline]
    pub fn bootstrap_method_index(&self) -> u16 {
        self.bootstrap_method_index
    }

    #[inline]
    pub fn argument_count(&self) -> u16 {
        self.arguments.len() as u16
    }

    #[inline]
    pub fn argument(&self, n: usize) -> u16 {
        self.arguments[n]
    }

    #[inline]
    pub fn set_argument(&mut self, index: usize, value: u16) {
        self.arguments[index] = value;
    }

    /// Number of `u16` slots required in the packed `_bootstrap_methods` array.
    #[inline]
    pub const fn u2s_required(argc: u16) -> usize {
        1 + 1 + argc as usize
    }
}

/// Packed storage for all `BootstrapMethods` attribute entries of a `ConstantPool`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BSMAttributeEntries {
    offsets: Vec<u32>,
    bootstrap_methods: Vec<u16>,
}

impl BSMAttributeEntries {
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.offsets.is_empty() && self.bootstrap_methods.is_empty()
    }

    #[inline]
    pub fn number_of_entries(&self) -> usize {
        self.offsets.len()
    }

    #[inline]
    pub fn array_length(&self) -> usize {
        self.bootstrap_methods.len()
    }

    #[inline]
    pub fn offsets(&self) -> &[u32] {
        &self.offsets
    }

    #[inline]
    pub fn bootstrap_methods(&self) -> &[u16] {
        &self.bootstrap_methods
    }

    /// Appends a new BSM entry and returns its BSM attribute index.
    pub fn push_entry(&mut self, bsmi: u16, args: &[u16]) -> usize {
        let idx = self.offsets.len();
        let off = self.bootstrap_methods.len() as u32;
        self.offsets.push(off);
        self.bootstrap_methods.push(bsmi);
        self.bootstrap_methods.push(args.len() as u16);
        self.bootstrap_methods.extend_from_slice(args);
        idx
    }

    /// Returns the `bootstrap_method_index` of entry `i`.
    #[inline]
    pub fn bootstrap_method_index_at(&self, index: usize) -> Option<u16> {
        let off = *self.offsets.get(index)? as usize;
        self.bootstrap_methods
            .get(off + BSMAttributeEntry::BSMI_OFFSET)
            .copied()
    }

    /// Returns the argument count of entry `i`.
    #[inline]
    pub fn argument_count_at(&self, index: usize) -> Option<u16> {
        let off = *self.offsets.get(index)? as usize;
        self.bootstrap_methods
            .get(off + BSMAttributeEntry::ARGC_OFFSET)
            .copied()
    }

    /// Returns the argument slice of entry `i`.
    pub fn arguments_at(&self, index: usize) -> Option<&[u16]> {
        let off = *self.offsets.get(index)? as usize;
        let argc = *self
            .bootstrap_methods
            .get(off + BSMAttributeEntry::ARGC_OFFSET)? as usize;
        let start = off + BSMAttributeEntry::ARGV_OFFSET;
        self.bootstrap_methods.get(start..start + argc)
    }

    /// Materializes entry `i` as a `BSMAttributeEntry`.
    pub fn entry(&self, index: usize) -> Option<BSMAttributeEntry> {
        let bsmi = self.bootstrap_method_index_at(index)?;
        let args = self.arguments_at(index)?.to_vec();
        Some(BSMAttributeEntry::new(bsmi, args))
    }

    /// Appends all entries from `other` into `self`.
    pub fn append(&mut self, other: &Self) {
        let base_off = self.bootstrap_methods.len() as u32;
        self.offsets
            .extend(other.offsets.iter().map(|&o| o + base_off));
        self.bootstrap_methods
            .extend_from_slice(&other.bootstrap_methods);
    }

    pub fn clear(&mut self) {
        self.offsets.clear();
        self.bootstrap_methods.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bsm_entries_pack_and_append() {
        let mut a = BSMAttributeEntries::new();
        let i0 = a.push_entry(12, &[1, 2, 3]);
        let i1 = a.push_entry(25, &[]);
        assert_eq!(i0, 0);
        assert_eq!(i1, 1);
        assert_eq!(a.entry(0), Some(BSMAttributeEntry::new(12, vec![1, 2, 3])));
        assert_eq!(a.entry(1), Some(BSMAttributeEntry::new(25, vec![])));
        assert_eq!(
            a.array_length(),
            BSMAttributeEntry::u2s_required(3) + BSMAttributeEntry::u2s_required(0)
        );

        let mut b = BSMAttributeEntries::new();
        b.push_entry(99, &[7]);
        a.append(&b);
        assert_eq!(a.number_of_entries(), 3);
        assert_eq!(a.entry(2), Some(BSMAttributeEntry::new(99, vec![7])));
    }
}
