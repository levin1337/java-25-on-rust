/* Port of OpenJDK 25 HotSpot jfr/recorder/stringpool/jfrStringPoolBuffer */
#[derive(Clone, Debug, Default)]
pub struct JfrStringPoolBuffer { pub data: Vec<u8> }
