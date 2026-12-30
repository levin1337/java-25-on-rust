/*
 * Port of OpenJDK 25 HotSpot opto/phasetype
 * (share/opto/phasetype.hpp)
 */

/// C2 compiler phase identifiers (`CompilerPhaseType`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CompilerPhaseType {
    BeforeStringOpts,
    AfterStringOpts,
    BeforeRemoveUseless,
    AfterParsing,
    IterGvn1,
    AfterInline,
    IncrementalInlineStep,
    BeforeEscapeAnalysis,
    ConnectionGraph,
    MacroEliminate,
    IterGvn2,
    PhaseIdealLoop1,
    PhaseIdealLoop2,
    PhaseIdealLoop3,
    BeforeMacroExpansion,
    AfterMacroExpansion,
    BeforeMatching,
    AfterMatching,
    GlobalCodeMotion,
    InitialLiveness,
    BuildIfgVirtual,
    BuildIfgPhysical,
    ChaitinCompact,
    ChaitinCoalesce,
    ChaitinSelect,
    LocalCodeMotion,
    FinalCode,
}
