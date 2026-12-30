/*
 * Port of OpenJDK 25 HotSpot AOTClassLocation
 * (share/cds/aotClassLocation.hpp / aotClassLocation.cpp)
 */

/// File type of a classpath/module-path entry recorded in an AOT cache (`AOTClassLocation::FileType`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AOTFileType {
    Normal,
    Jar,
    Dir,
    Jrt,
    NotExist,
}

/// Recorded classpath/module-path entry validated at runtime (`AOTClassLocation`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AOTClassLocation {
    pub path: String,
    pub file_type: AOTFileType,
    pub filesize: u64,
    pub timestamp: i64,
    pub from_cpath: bool,
}

impl AOTClassLocation {
    pub fn new(path: impl Into<String>, file_type: AOTFileType, filesize: u64, timestamp: i64) -> Self {
        Self {
            path: path.into(),
            file_type,
            filesize,
            timestamp,
            from_cpath: true,
        }
    }

    pub fn matches(&self, other: &Self) -> bool {
        self.path == other.path
            && self.file_type == other.file_type
            && self.filesize == other.filesize
            && self.timestamp == other.timestamp
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aot_class_location_validation() {
        let a = AOTClassLocation::new("app.jar", AOTFileType::Jar, 4096, 1700000);
        let b = AOTClassLocation::new("app.jar", AOTFileType::Jar, 4096, 1700000);
        let c = AOTClassLocation::new("app.jar", AOTFileType::Jar, 8192, 1700000);
        assert!(a.matches(&b));
        assert!(!a.matches(&c));
    }
}
