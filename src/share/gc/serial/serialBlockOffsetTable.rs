/* Port of OpenJDK 25 HotSpot gc/serial/serialBlockOffsetTable */
#[derive(Clone, Debug, Default)]
pub struct SerialBlockOffsetTable { pub offsets: Vec<u8> }
