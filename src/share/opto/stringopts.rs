/* Port of OpenJDK 25 HotSpot opto/stringopts (share/opto/stringopts.{hpp,cpp}) */
/// StringBuilder chain coalescing (`PhaseStringOpts`).
pub struct PhaseStringOpts;
impl PhaseStringOpts {
    pub fn phase_name() -> &'static str { "PhaseStringOpts" }
}
