/* Port of OpenJDK 25 HotSpot opto/traceMergeStoresTag */
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TraceMergeStoresTag {
    Merge,
    Failure,
    All,
}
