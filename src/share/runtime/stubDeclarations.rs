/*
 * Port of OpenJDK 25 HotSpot stubDeclarations (share/runtime/stubDeclarations.hpp)
 *
 * Canonical identifiers and metadata tables for HotSpot runtime stubs, blobs,
 * C1/C2 stubs, and intrinsic routines (`BlobId`, `StubId`, `StubGroup`).
 */

/// High-level stub group classification (`StubGroup`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum StubGroup {
    Initial = 0,
    Continuation = 1,
    Compiler = 2,
    Final = 3,
    Shared = 4,
    C1 = 5,
    Opto = 6,
}

/// Shared runtime blob identifiers (`SHARED_STUBS_DO` in `stubDeclarations.hpp`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u16)]
pub enum SharedStubId {
    Deopt = 0,
    WrongMethod,
    WrongMethodAbstract,
    IcMiss,
    ResolveOptVirtualCall,
    ResolveVirtualCall,
    ResolveStaticCall,
    PollingPageVectorsSafepointHandler,
    PollingPageSafepointHandler,
    PollingPageReturnHandler,
    ThrowAbstractMethodError,
    ThrowIncompatibleClassChangeError,
    ThrowNullPointerExceptionAtCall,
    ThrowStackOverflowError,
    ThrowDelayedStackOverflowError,
    JfrWriteCheckpoint,
    JfrReturnLease,
}

impl SharedStubId {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Deopt => "deopt",
            Self::WrongMethod => "wrong_method",
            Self::WrongMethodAbstract => "wrong_method_abstract",
            Self::IcMiss => "ic_miss",
            Self::ResolveOptVirtualCall => "resolve_opt_virtual_call",
            Self::ResolveVirtualCall => "resolve_virtual_call",
            Self::ResolveStaticCall => "resolve_static_call",
            Self::PollingPageVectorsSafepointHandler => "polling_page_vectors_safepoint_handler",
            Self::PollingPageSafepointHandler => "polling_page_safepoint_handler",
            Self::PollingPageReturnHandler => "polling_page_return_handler",
            Self::ThrowAbstractMethodError => "throw_AbstractMethodError",
            Self::ThrowIncompatibleClassChangeError => "throw_IncompatibleClassChangeError",
            Self::ThrowNullPointerExceptionAtCall => "throw_NullPointerException_at_call",
            Self::ThrowStackOverflowError => "throw_StackOverflowError",
            Self::ThrowDelayedStackOverflowError => "throw_delayed_StackOverflowError",
            Self::JfrWriteCheckpoint => "jfr_write_checkpoint",
            Self::JfrReturnLease => "jfr_return_lease",
        }
    }

    pub const fn is_resolve_stub(self) -> bool {
        matches!(
            self,
            Self::WrongMethod
                | Self::WrongMethodAbstract
                | Self::IcMiss
                | Self::ResolveOptVirtualCall
                | Self::ResolveVirtualCall
                | Self::ResolveStaticCall
        )
    }

    pub const fn is_throw_stub(self) -> bool {
        matches!(
            self,
            Self::ThrowAbstractMethodError
                | Self::ThrowIncompatibleClassChangeError
                | Self::ThrowNullPointerExceptionAtCall
                | Self::ThrowStackOverflowError
                | Self::ThrowDelayedStackOverflowError
        )
    }
}

/// Core `StubRoutines` stub identifiers (`StubId`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u16)]
pub enum StubId {
    CallStub = 0,
    CatchException,
    ForwardException,
    AtomicXchg,
    AtomicXchgLong,
    AtomicCmpxchg,
    AtomicCmpxchgLong,
    Fence,
    VerifyOop,
    ThrowAbstractMethodError,
    ThrowIncompatibleClassChangeError,
    ThrowNullPointerException,
    ThrowArrayIndexOutOfBoundsException,
    CheckcastCopy,
    UnsafeCopy,
    JbyteDisjointArraycopy,
    JbyteArraycopy,
    JshortDisjointArraycopy,
    JshortArraycopy,
    JintDisjointArraycopy,
    JintArraycopy,
    JlongDisjointArraycopy,
    JlongArraycopy,
    OopDisjointArraycopy,
    OopArraycopy,
    UpdateBytesCrc32,
    UpdateBytesCrc32c,
    AescryptEncryptBlock,
    AescryptDecryptBlock,
    Sha256ImplCompress,
    GhashProcessBlocks,
    ContDoYield,
    ContThaw,
    ContReturnBarrier,
}

impl StubId {
    pub const fn name(self) -> &'static str {
        match self {
            Self::CallStub => "call_stub",
            Self::CatchException => "catch_exception",
            Self::ForwardException => "forward_exception",
            Self::AtomicXchg => "atomic_xchg",
            Self::AtomicXchgLong => "atomic_xchg_long",
            Self::AtomicCmpxchg => "atomic_cmpxchg",
            Self::AtomicCmpxchgLong => "atomic_cmpxchg_long",
            Self::Fence => "fence",
            Self::VerifyOop => "verify_oop",
            Self::ThrowAbstractMethodError => "throw_AbstractMethodError",
            Self::ThrowIncompatibleClassChangeError => "throw_IncompatibleClassChangeError",
            Self::ThrowNullPointerException => "throw_NullPointerException",
            Self::ThrowArrayIndexOutOfBoundsException => "throw_ArrayIndexOutOfBoundsException",
            Self::CheckcastCopy => "checkcast_copy",
            Self::UnsafeCopy => "unsafe_copy",
            Self::JbyteDisjointArraycopy => "jbyte_disjoint_arraycopy",
            Self::JbyteArraycopy => "jbyte_arraycopy",
            Self::JshortDisjointArraycopy => "jshort_disjoint_arraycopy",
            Self::JshortArraycopy => "jshort_arraycopy",
            Self::JintDisjointArraycopy => "jint_disjoint_arraycopy",
            Self::JintArraycopy => "jint_arraycopy",
            Self::JlongDisjointArraycopy => "jlong_disjoint_arraycopy",
            Self::JlongArraycopy => "jlong_arraycopy",
            Self::OopDisjointArraycopy => "oop_disjoint_arraycopy",
            Self::OopArraycopy => "oop_arraycopy",
            Self::UpdateBytesCrc32 => "updateBytesCRC32",
            Self::UpdateBytesCrc32c => "updateBytesCRC32C",
            Self::AescryptEncryptBlock => "aescrypt_encryptBlock",
            Self::AescryptDecryptBlock => "aescrypt_decryptBlock",
            Self::Sha256ImplCompress => "sha256_implCompress",
            Self::GhashProcessBlocks => "ghash_processBlocks",
            Self::ContDoYield => "cont_doYield",
            Self::ContThaw => "cont_thaw",
            Self::ContReturnBarrier => "cont_returnBarrier",
        }
    }
}
