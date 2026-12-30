/* Port of OpenJDK 25 HotSpot jfr/utilities/jfrRelation */
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JfrRelation { Equal, Less, Greater }
