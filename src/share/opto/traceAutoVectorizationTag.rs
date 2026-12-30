/* Port of OpenJDK 25 HotSpot opto/traceAutoVectorizationTag */
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TraceAutoVectorizationTag {
    SwInfo,
    SwRejections,
    AlignVector,
    SpeculativeRuntimeChecks,
    All,
}
