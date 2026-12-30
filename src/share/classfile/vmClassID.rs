/*
 * Port of OpenJDK 25 HotSpot vmClassID
 * (share/classfile/vmClassID.hpp)
 */

/// Well-known bootstrap class IDs (`vmClassID`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum VmClassID {
    Object = 0,
    String,
    Class,
    Cloneable,
    ClassLoader,
    Serializable,
    System,
    Throwable,
    Error,
    ThreadDeath,
    Exception,
    RuntimeException,
    NullPointerException,
    ArrayIndexOutOfBoundsException,
    ClassCastException,
    OutOfMemoryError,
    StackOverflowError,
    Thread,
    ThreadGroup,
    VirtualThread,
    Reference,
    SoftReference,
    WeakReference,
    FinalReference,
    PhantomReference,
    MethodHandle,
    MethodType,
    CallSite,
    VarHandle,
    Continuation,
    StackChunk,
    Limit,
}
