/* Port of OpenJDK 25 HotSpot jfr/support/jfrObjectAllocationSample */
pub struct JfrObjectAllocationSample;
impl JfrObjectAllocationSample { pub fn send_event(_klass_id: u64, _weight: usize) {} }
