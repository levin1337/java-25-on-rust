/*
 * Port of OpenJDK 25 HotSpot AutoSaveRestore / AutoModifyRestore
 * (share/utilities/autoRestore.hpp)
 */

/// RAII save-and-restore guard (`AutoSaveRestore<T>`).
pub struct AutoSaveRestore<'a, T: Copy> {
    loc: &'a mut T,
    saved: T,
}

impl<'a, T: Copy> AutoSaveRestore<'a, T> {
    pub fn new(loc: &'a mut T) -> Self {
        let saved = *loc;
        Self { loc, saved }
    }

    pub fn modify(loc: &'a mut T, new_val: T) -> Self {
        let saved = *loc;
        *loc = new_val;
        Self { loc, saved }
    }
}

impl<'a, T: Copy> Drop for AutoSaveRestore<'a, T> {
    fn drop(&mut self) {
        *self.loc = self.saved;
    }
}
