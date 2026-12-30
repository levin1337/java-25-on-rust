/*
 * Port of OpenJDK 25 HotSpot AOTReferenceObjSupport
 * (share/cds/aotReferenceObjSupport.hpp / aotReferenceObjSupport.cpp)
 */

/// Handles `java.lang.ref.Reference` subclasses encountered during AOT heap archiving (`AOTReferenceObjSupport`).
pub struct AOTReferenceObjSupport;

impl AOTReferenceObjSupport {
    pub fn skip_field(class_name: &str, field_name: &str) -> bool {
        class_name == "java/lang/ref/Reference" && matches!(field_name, "discovered" | "next")
    }
}
