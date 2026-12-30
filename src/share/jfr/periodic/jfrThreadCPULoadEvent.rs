/* Port of OpenJDK 25 HotSpot jfr/periodic/jfrThreadCPULoadEvent */
#[derive(Clone, Copy, Debug, Default)]
pub struct JfrThreadCPULoadEvent {
    pub thread_id: u64,
    pub user_load: f32,
    pub system_load: f32,
}
