/* Port of OpenJDK 25 HotSpot gc/parallel/jvmFlagConstraintsParallel */
pub fn initial_survivor_ratio_constraint(val: usize) -> Result<(), &'static str> {
    if val >= 3 { Ok(()) } else { Err("InitialSurvivorRatio must be >= 3") }
}
