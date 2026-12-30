/*
 * Port of OpenJDK 25 HotSpot AOTConstantPoolResolver
 * (share/cds/aotConstantPoolResolver.hpp / aotConstantPoolResolver.cpp)
 */

/// Pre-resolves constant pool class/field/method/indy entries during AOT assembly (`AOTConstantPoolResolver`).
pub struct AOTConstantPoolResolver;

impl AOTConstantPoolResolver {
    pub fn is_class_resolution_deterministic(is_boot_or_platform_or_app: bool, is_hidden: bool) -> bool {
        is_boot_or_platform_or_app && !is_hidden
    }
}
