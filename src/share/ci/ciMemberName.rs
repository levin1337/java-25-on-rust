/*
 * Port of OpenJDK 25 HotSpot ciMemberName
 * (share/ci/ciMemberName.hpp / ciMemberName.cpp)
 */

/// CI wrapper for `java.lang.invoke.MemberName` (`ciMemberName`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CiMemberName {
    pub ident: u32,
    pub clazz_name: String,
    pub member_name: String,
    pub flags: i32,
}

impl CiMemberName {
    pub fn new(ident: u32, clazz_name: impl Into<String>, member_name: impl Into<String>, flags: i32) -> Self {
        Self {
            ident,
            clazz_name: clazz_name.into(),
            member_name: member_name.into(),
            flags,
        }
    }
}
