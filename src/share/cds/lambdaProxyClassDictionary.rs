/*
 * Port of OpenJDK 25 HotSpot LambdaProxyClassDictionary
 * (share/cds/lambdaProxyClassDictionary.hpp / lambdaProxyClassDictionary.cpp)
 */

use std::collections::HashMap;

/// Key uniquely identifying an archived Lambda proxy class (`LambdaProxyClassKey`).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct LambdaProxyClassKey {
    pub caller_class: String,
    pub invoked_name: String,
    pub invoked_type: String,
    pub method_type: String,
    pub impl_method: String,
}

/// Port of HotSpot `LambdaProxyClassDictionary`.
#[derive(Clone, Debug, Default)]
pub struct LambdaProxyClassDictionary {
    entries: HashMap<LambdaProxyClassKey, String>,
}

impl LambdaProxyClassDictionary {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, key: LambdaProxyClassKey, proxy_class_name: impl Into<String>) {
        self.entries.insert(key, proxy_class_name.into());
    }

    pub fn find(&self, key: &LambdaProxyClassKey) -> Option<&str> {
        self.entries.get(key).map(|s| s.as_str())
    }
}
