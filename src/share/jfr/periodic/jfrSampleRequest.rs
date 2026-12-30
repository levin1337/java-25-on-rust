/* Port of OpenJDK 25 HotSpot jfr/periodic/jfrSampleRequest */
#[derive(Clone, Copy, Debug, Default)]
pub struct JfrSampleRequest {
    pub sample_pc: usize,
    pub sample_sp: usize,
    pub sample_fp: usize,
    pub sample_bcp: usize,
}
