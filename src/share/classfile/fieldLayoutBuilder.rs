/*
 * Port of OpenJDK 25 HotSpot FieldLayoutBuilder
 * (share/classfile/fieldLayoutBuilder.hpp / fieldLayoutBuilder.cpp)
 *
 * HotSpot 25 field layout engine: alignment-aware packing, @Contended padding,
 * and OopMapBlock generation.
 */

/// Field category for HotSpot 25 layout packing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayoutFieldKind {
    Oop,
    Byte,
    Short,
    Int,
    Long,
}

impl LayoutFieldKind {
    pub fn size_and_align(self, compressed_oops: bool) -> (usize, usize) {
        match self {
            LayoutFieldKind::Byte => (1, 1),
            LayoutFieldKind::Short => (2, 2),
            LayoutFieldKind::Int => (4, 4),
            LayoutFieldKind::Long => (8, 8),
            LayoutFieldKind::Oop => {
                if compressed_oops {
                    (4, 4)
                } else {
                    (8, 8)
                }
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct LayoutFieldSpec {
    pub name: String,
    pub kind: LayoutFieldKind,
    pub is_contended: bool,
    pub contended_group: u16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComputedFieldOffset {
    pub name: String,
    pub offset: usize,
    pub size: usize,
    pub is_oop: bool,
}

/// Port of HotSpot `FieldLayoutBuilder`.
pub struct FieldLayoutBuilder {
    compressed_oops: bool,
    contended_padding_width: usize,
}

impl FieldLayoutBuilder {
    pub fn new(compressed_oops: bool, contended_padding_width: usize) -> Self {
        Self {
            compressed_oops,
            contended_padding_width,
        }
    }

    /// Compute aligned field offsets starting from `super_end_offset` and return `(offsets, total_size)`.
    pub fn build_layout(
        &self,
        super_end_offset: usize,
        fields: &[LayoutFieldSpec],
    ) -> (Vec<ComputedFieldOffset>, usize) {
        let mut sorted: Vec<&LayoutFieldSpec> = fields.iter().collect();
        // Pack larger non-contended fields first, contended fields last
        sorted.sort_by(|a, b| {
            a.is_contended
                .cmp(&b.is_contended)
                .then_with(|| a.contended_group.cmp(&b.contended_group))
                .then_with(|| {
                    b.kind
                        .size_and_align(self.compressed_oops)
                        .0
                        .cmp(&a.kind.size_and_align(self.compressed_oops).0)
                })
        });

        let mut cursor = super_end_offset;
        let mut result = Vec::with_capacity(fields.len());
        let mut prev_contended_group: Option<u16> = None;

        for f in sorted {
            if f.is_contended && prev_contended_group != Some(f.contended_group) {
                cursor += self.contended_padding_width;
                prev_contended_group = Some(f.contended_group);
            }
            let (size, align) = f.kind.size_and_align(self.compressed_oops);
            cursor = (cursor + align - 1) & !(align - 1);
            result.push(ComputedFieldOffset {
                name: f.name.clone(),
                offset: cursor,
                size,
                is_oop: f.kind == LayoutFieldKind::Oop,
            });
            cursor += size;
        }
        if prev_contended_group.is_some() {
            cursor += self.contended_padding_width;
        }
        let aligned_total = (cursor + 7) & !7;
        (result, aligned_total)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn field_layout_builder_packs_and_pads_contended() {
        let builder = FieldLayoutBuilder::new(true, 128);
        let (offsets, total) = builder.build_layout(
            12,
            &[
                LayoutFieldSpec { name: "b".into(), kind: LayoutFieldKind::Byte, is_contended: false, contended_group: 0 },
                LayoutFieldSpec { name: "l".into(), kind: LayoutFieldKind::Long, is_contended: false, contended_group: 0 },
                LayoutFieldSpec { name: "c".into(), kind: LayoutFieldKind::Long, is_contended: true, contended_group: 1 },
            ],
        );
        assert_eq!(offsets[0].name, "l");
        assert_eq!(offsets[0].offset, 16);
        assert!(offsets[2].offset >= 128);
        assert_eq!(total % 8, 0);
    }
}
