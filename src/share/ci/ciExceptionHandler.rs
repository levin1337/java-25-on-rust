/*
 * Port of OpenJDK 25 HotSpot ciExceptionHandler
 * (share/ci/ciExceptionHandler.hpp / ciExceptionHandler.cpp)
 */

/// CI view of a bytecode exception table entry (`ciExceptionHandler`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CiExceptionHandler {
    pub start: i32,
    pub limit: i32,
    pub handler_bci: i32,
    pub catch_klass_index: i32,
    pub catch_klass_name: Option<String>,
}

impl CiExceptionHandler {
    pub fn new(start: i32, limit: i32, handler_bci: i32, catch_klass_index: i32) -> Self {
        Self {
            start,
            limit,
            handler_bci,
            catch_klass_index,
            catch_klass_name: None,
        }
    }

    pub fn is_catch_all(&self) -> bool {
        self.catch_klass_index == 0
    }

    pub fn covers(&self, bci: i32) -> bool {
        bci >= self.start && bci < self.limit
    }
}
