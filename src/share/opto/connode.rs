/* Port of OpenJDK 25 HotSpot opto/connode (ConI/ConL/ConF/ConD/ConP/ConN/CMove) */
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ConNodeValue { Int(i32), Long(i64), Float(f32), Double(f64), Ptr(usize), NarrowOop(u32) }
