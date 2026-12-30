/* Port of OpenJDK 25 HotSpot opto/idealKit (share/opto/idealKit.{hpp,cpp}) */
/// Structured if/else/loop Ideal IR builder (`IdealKit`).
#[derive(Clone, Debug, Default)]
pub struct IdealKit {
    pub depth: usize,
}
