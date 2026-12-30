/*
 * Port of OpenJDK 25 HotSpot Deferred<T>
 * (share/utilities/deferred.hpp)
 */

/// Lazy-initialized storage wrapper (`Deferred<T>`).
#[derive(Clone, Debug)]
pub struct Deferred<T>(Option<T>);

impl<T> Default for Deferred<T> {
    fn default() -> Self {
        Self(None)
    }
}

impl<T> Deferred<T> {
    pub const fn new() -> Self {
        Self(None)
    }

    pub fn initialize(&mut self, value: T) -> &mut T {
        self.0.insert(value)
    }

    pub fn get(&self) -> Option<&T> {
        self.0.as_ref()
    }

    pub fn get_mut(&mut self) -> Option<&mut T> {
        self.0.as_mut()
    }
}
