/*
 * Port of OpenJDK 25 HotSpot vmClassMacros
 * (share/classfile/vmClassMacros.hpp)
 */

use super::vmClassID::VmClassID;

/// Mapping from `VmClassID` to internal JVM class name (`VM_CLASSES_DO`).
pub fn vm_class_name(id: VmClassID) -> &'static str {
    match id {
        VmClassID::Object => "java/lang/Object",
        VmClassID::String => "java/lang/String",
        VmClassID::Class => "java/lang/Class",
        VmClassID::Cloneable => "java/lang/Cloneable",
        VmClassID::ClassLoader => "java/lang/ClassLoader",
        VmClassID::Serializable => "java/io/Serializable",
        VmClassID::System => "java/lang/System",
        VmClassID::Throwable => "java/lang/Throwable",
        VmClassID::Error => "java/lang/Error",
        VmClassID::ThreadDeath => "java/lang/ThreadDeath",
        VmClassID::Exception => "java/lang/Exception",
        VmClassID::RuntimeException => "java/lang/RuntimeException",
        VmClassID::NullPointerException => "java/lang/NullPointerException",
        VmClassID::ArrayIndexOutOfBoundsException => "java/lang/ArrayIndexOutOfBoundsException",
        VmClassID::ClassCastException => "java/lang/ClassCastException",
        VmClassID::OutOfMemoryError => "java/lang/OutOfMemoryError",
        VmClassID::StackOverflowError => "java/lang/StackOverflowError",
        VmClassID::Thread => "java/lang/Thread",
        VmClassID::ThreadGroup => "java/lang/ThreadGroup",
        VmClassID::VirtualThread => "java/lang/VirtualThread",
        VmClassID::Reference => "java/lang/ref/Reference",
        VmClassID::SoftReference => "java/lang/ref/SoftReference",
        VmClassID::WeakReference => "java/lang/ref/WeakReference",
        VmClassID::FinalReference => "java/lang/ref/FinalReference",
        VmClassID::PhantomReference => "java/lang/ref/PhantomReference",
        VmClassID::MethodHandle => "java/lang/invoke/MethodHandle",
        VmClassID::MethodType => "java/lang/invoke/MethodType",
        VmClassID::CallSite => "java/lang/invoke/CallSite",
        VmClassID::VarHandle => "java/lang/invoke/VarHandle",
        VmClassID::Continuation => "jdk/internal/vm/Continuation",
        VmClassID::StackChunk => "jdk/internal/vm/StackChunk",
        VmClassID::Limit => "",
    }
}
