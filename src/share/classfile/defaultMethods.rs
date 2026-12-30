/*
 * Port of OpenJDK 25 HotSpot DefaultMethods
 * (share/classfile/defaultMethods.hpp / defaultMethods.cpp)
 *
 * JVMS 5.4.3.3/5.4.3.4 maximally-specific superinterface default method resolution
 * and overpass method generation.
 */

/// Resolution outcome for a superinterface default method slot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DefaultMethodResolution {
    SingleDefault { interface_name: String, method_name: String },
    AmbiguousConflict { candidates: Vec<String> },
    AbstractError,
}

/// Port of HotSpot `DefaultMethods`.
pub struct DefaultMethods;

impl DefaultMethods {
    /// Resolve maximally-specific non-abstract candidates per JVMS 5.4.3.3.
    pub fn resolve_candidates(
        method_name: &str,
        maximally_specific_defaults: &[String],
    ) -> DefaultMethodResolution {
        match maximally_specific_defaults.len() {
            0 => DefaultMethodResolution::AbstractError,
            1 => DefaultMethodResolution::SingleDefault {
                interface_name: maximally_specific_defaults[0].clone(),
                method_name: method_name.to_string(),
            },
            _ => DefaultMethodResolution::AmbiguousConflict {
                candidates: maximally_specific_defaults.to_vec(),
            },
        }
    }
}
