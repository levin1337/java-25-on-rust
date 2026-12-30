/* Port of OpenJDK 25 HotSpot opto/generateOptoStub (share/opto/generateOptoStub.cpp) */
pub struct GenerateOptoStub;
impl GenerateOptoStub {
    pub fn stub_name(kind: &str) -> String {
        format!("OptoRuntime::{kind}")
    }
}
