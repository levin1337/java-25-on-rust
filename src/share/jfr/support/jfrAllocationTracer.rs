/* Port of OpenJDK 25 HotSpot jfr/support/jfrAllocationTracer */
pub struct JfrAllocationTracer;
impl JfrAllocationTracer {
    pub fn on_tlab_alloc(_klass_name: &str, _alloc_size: usize, _tlab_size: usize) {}
    pub fn on_outside_tlab_alloc(_klass_name: &str, _alloc_size: usize) {}
}
