/*
 * Port of OpenJDK 25 HotSpot LambdaFormInvokers
 * (share/cds/lambdaFormInvokers.hpp / lambdaFormInvokers.cpp)
 */

/// Records `[LF_RESOLVE]` / `[SPECIES_RESOLVE]` lines for CDS/AOT holder regeneration (`LambdaFormInvokers`).
#[derive(Clone, Debug, Default)]
pub struct LambdaFormInvokers {
    lines: Vec<String>,
}

impl LambdaFormInvokers {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn append(&mut self, line: impl Into<String>) {
        let s = line.into();
        if !self.lines.contains(&s) {
            self.lines.push(s);
        }
    }

    pub fn lines(&self) -> &[String] {
        &self.lines
    }
}
