/*
 * Port of OpenJDK 25 HotSpot FieldStreams (share/oops/fieldStreams.hpp, fieldStreams.inline.hpp)
 *
 * Iterators over fields declared in an `InstanceKlass`:
 * - `JavaFieldStream`: regular Java fields (non-injected)
 * - `InternalFieldStream`: VM-injected fields (`FieldFlags::FF_INJECTED`)
 * - `AllFieldStream`: all fields (both Java and injected)
 * - `HierarchicalFieldStream`: fields across the class, its superclasses, and interfaces
 */

use super::fieldInfo::{FieldFlags, FieldInfo};
use super::instanceKlass::InstanceKlass;
use std::collections::HashSet;
use std::sync::Arc;

/// Filter selecting which fields a `FieldStreamBase` visits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldStreamFilter {
    JavaOnly,
    InternalOnly,
    All,
}

/// Base field iterator (`FieldStreamBase` in HotSpot 25).
#[derive(Clone, Debug)]
pub struct FieldStreamBase<'a> {
    fields: Vec<&'a FieldInfo<'a>>,
    index: usize,
}

impl<'a> FieldStreamBase<'a> {
    pub fn from_klass(klass: &'a InstanceKlass<'a>, filter: FieldStreamFilter) -> Self {
        let fields = klass
            .instance_field_infos
            .iter()
            .chain(klass.static_field_infos.iter())
            .filter(|fi| match filter {
                FieldStreamFilter::JavaOnly => !fi.field_flags.is_injected(),
                FieldStreamFilter::InternalOnly => fi.field_flags.is_injected(),
                FieldStreamFilter::All => true,
            })
            .collect();
        Self { fields, index: 0 }
    }

    pub fn from_slice(fields: &'a [FieldInfo<'a>], filter: FieldStreamFilter) -> Self {
        let filtered = fields
            .iter()
            .filter(|fi| match filter {
                FieldStreamFilter::JavaOnly => !fi.field_flags.is_injected(),
                FieldStreamFilter::InternalOnly => fi.field_flags.is_injected(),
                FieldStreamFilter::All => true,
            })
            .collect();
        Self {
            fields: filtered,
            index: 0,
        }
    }

    #[inline]
    pub fn done(&self) -> bool {
        self.index >= self.fields.len()
    }

    #[inline]
    pub fn next_field(&mut self) {
        if !self.done() {
            self.index += 1;
        }
    }

    #[inline]
    pub fn index(&self) -> usize {
        self.index
    }

    #[inline]
    pub fn num_total_fields(&self) -> usize {
        self.fields.len()
    }

    #[inline]
    pub fn current(&self) -> Option<&'a FieldInfo<'a>> {
        self.fields.get(self.index).copied()
    }

    #[inline]
    pub fn access_flags(&self) -> u16 {
        self.fields[self.index].access_flags
    }

    #[inline]
    pub fn field_flags(&self) -> FieldFlags {
        self.fields[self.index].field_flags
    }

    #[inline]
    pub fn name(&self) -> &'a [u8] {
        self.fields[self.index].name
    }

    #[inline]
    pub fn signature(&self) -> &'a [u8] {
        self.fields[self.index].descriptor
    }

    #[inline]
    pub fn offset(&self) -> u32 {
        self.fields[self.index].offset()
    }

    #[inline]
    pub fn is_contended(&self) -> bool {
        self.fields[self.index].field_flags.is_contended()
    }

    /// Searches remaining/all fields for a matching `(name, signature)`.
    /// If found, positions the stream at that field and returns `true`.
    pub fn lookup(&mut self, name: &[u8], signature: &[u8]) -> bool {
        for (i, fi) in self.fields.iter().enumerate() {
            if fi.name == name && fi.descriptor == signature {
                self.index = i;
                return true;
            }
        }
        self.index = self.fields.len();
        false
    }
}

impl<'a> Iterator for FieldStreamBase<'a> {
    type Item = &'a FieldInfo<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        let item = self.current()?;
        self.index += 1;
        Some(item)
    }
}

/// Iterates over regular (non-injected) Java fields (`JavaFieldStream`).
#[derive(Clone, Debug)]
pub struct JavaFieldStream<'a>(pub FieldStreamBase<'a>);

impl<'a> JavaFieldStream<'a> {
    pub fn new(klass: &'a InstanceKlass<'a>) -> Self {
        Self(FieldStreamBase::from_klass(klass, FieldStreamFilter::JavaOnly))
    }

    pub fn from_slice(fields: &'a [FieldInfo<'a>]) -> Self {
        Self(FieldStreamBase::from_slice(fields, FieldStreamFilter::JavaOnly))
    }

    pub fn lookup(&mut self, name: &[u8], signature: &[u8]) -> bool {
        self.0.lookup(name, signature)
    }
}

impl<'a> Iterator for JavaFieldStream<'a> {
    type Item = &'a FieldInfo<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        self.0.next()
    }
}

/// Iterates over VM-injected internal fields (`InternalFieldStream`).
#[derive(Clone, Debug)]
pub struct InternalFieldStream<'a>(pub FieldStreamBase<'a>);

impl<'a> InternalFieldStream<'a> {
    pub fn new(klass: &'a InstanceKlass<'a>) -> Self {
        Self(FieldStreamBase::from_klass(klass, FieldStreamFilter::InternalOnly))
    }

    pub fn from_slice(fields: &'a [FieldInfo<'a>]) -> Self {
        Self(FieldStreamBase::from_slice(fields, FieldStreamFilter::InternalOnly))
    }
}

impl<'a> Iterator for InternalFieldStream<'a> {
    type Item = &'a FieldInfo<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        self.0.next()
    }
}

/// Iterates over all fields (regular + injected) (`AllFieldStream`).
#[derive(Clone, Debug)]
pub struct AllFieldStream<'a>(pub FieldStreamBase<'a>);

impl<'a> AllFieldStream<'a> {
    pub fn new(klass: &'a InstanceKlass<'a>) -> Self {
        Self(FieldStreamBase::from_klass(klass, FieldStreamFilter::All))
    }

    pub fn from_slice(fields: &'a [FieldInfo<'a>]) -> Self {
        Self(FieldStreamBase::from_slice(fields, FieldStreamFilter::All))
    }
}

impl<'a> Iterator for AllFieldStream<'a> {
    type Item = &'a FieldInfo<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        self.0.next()
    }
}

/// Iterates over fields across `klass`, its superclass chain, and transitive interfaces
/// (`HierarchicalFieldStream` in HotSpot 25).
pub struct HierarchicalFieldStream<'a> {
    entries: Vec<(Arc<InstanceKlass<'a>>, FieldInfo<'a>)>,
    index: usize,
}

impl<'a> HierarchicalFieldStream<'a> {
    pub fn new(klass: Arc<InstanceKlass<'a>>, filter: FieldStreamFilter) -> Self {
        let mut entries = Vec::new();
        let mut visited_ifaces: HashSet<&'a [u8]> = HashSet::new();
        let mut iface_queue: Vec<Arc<InstanceKlass<'a>>> = Vec::new();

        let mut cur = Some(klass);
        while let Some(k) = cur {
            for fi in k
                .instance_field_infos
                .iter()
                .chain(k.static_field_infos.iter())
            {
                let keep = match filter {
                    FieldStreamFilter::JavaOnly => !fi.field_flags.is_injected(),
                    FieldStreamFilter::InternalOnly => fi.field_flags.is_injected(),
                    FieldStreamFilter::All => true,
                };
                if keep {
                    entries.push((Arc::clone(&k), fi.clone()));
                }
            }
            iface_queue.extend(k.interfaces.iter().cloned());
            cur = k.super_klass();
        }

        while let Some(iface) = iface_queue.pop() {
            if !visited_ifaces.insert(iface.class.name) {
                continue;
            }
            for fi in iface
                .instance_field_infos
                .iter()
                .chain(iface.static_field_infos.iter())
            {
                let keep = match filter {
                    FieldStreamFilter::JavaOnly => !fi.field_flags.is_injected(),
                    FieldStreamFilter::InternalOnly => fi.field_flags.is_injected(),
                    FieldStreamFilter::All => true,
                };
                if keep {
                    entries.push((Arc::clone(&iface), fi.clone()));
                }
            }
            iface_queue.extend(iface.interfaces.iter().cloned());
        }

        Self { entries, index: 0 }
    }

    #[inline]
    pub fn done(&self) -> bool {
        self.index >= self.entries.len()
    }

    #[inline]
    pub fn current(&self) -> Option<&(Arc<InstanceKlass<'a>>, FieldInfo<'a>)> {
        self.entries.get(self.index)
    }
}

impl<'a> Iterator for HierarchicalFieldStream<'a> {
    type Item = (Arc<InstanceKlass<'a>>, FieldInfo<'a>);

    fn next(&mut self) -> Option<Self::Item> {
        let item = self.entries.get(self.index)?.clone();
        self.index += 1;
        Some(item)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn field_streams_filter_java_and_internal() {
        let mut f_java = FieldInfo::with_offset(0x0001, b"count", b"I", 0, 12);
        f_java.field_flags.set_injected(false);
        let mut f_inj = FieldInfo::with_offset(0x0000, b"vmtarget", b"J", 1, 16);
        f_inj.field_flags.set_injected(true);
        let all = [f_java, f_inj];

        let mut js = JavaFieldStream::from_slice(&all);
        assert!(js.lookup(b"count", b"I"));
        assert_eq!(js.0.offset(), 12);
        assert!(!js.lookup(b"vmtarget", b"J"));

        let is: Vec<_> = InternalFieldStream::from_slice(&all).collect();
        assert_eq!(is.len(), 1);
        assert_eq!(is[0].name, b"vmtarget");

        let alls: Vec<_> = AllFieldStream::from_slice(&all).collect();
        assert_eq!(alls.len(), 2);
    }
}
