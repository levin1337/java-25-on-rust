/* Port of OpenJDK 25 HotSpot jfr/utilities/jfrBigEndian */
pub struct JfrBigEndian;
impl JfrBigEndian {
    #[inline] pub fn read_u2(b: &[u8]) -> u16 { u16::from_be_bytes([b[0], b[1]]) }
    #[inline] pub fn read_u4(b: &[u8]) -> u32 { u32::from_be_bytes([b[0], b[1], b[2], b[3]]) }
    #[inline] pub fn read_u8(b: &[u8]) -> u64 { u64::from_be_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]) }
}
