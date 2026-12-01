// A non-volatile Relaxed load of at most eight bytes works on read-only memory
// only when rustc's target_arch is x86_64 or aarch64. The choice uses
// target_arch, not the LLVM triple: Apple's aarch64 triples begin with arm64,
// and so does Windows ARM64EC, whose target_arch is arm64ec.
//
// This needs the targets' standard libraries, so it is not in testsuite.mysh:
//   verifast -rustc_args "--target aarch64-apple-darwin" -allow_dead_code atomic_relaxed_target.rs
//     0 errors found
//   verifast -rustc_args "--target arm64ec-pc-windows-msvc" -allow_dead_code atomic_relaxed_target.rs
//     error: No matching heap chunks: [_]std::intrinsics::atomic_points_to<u16>(p, 1, _)
#![feature(core_intrinsics)]
#![allow(internal_features)]
use std::intrinsics::{self, AtomicOrdering as AO};

unsafe fn load_read_only(p: *mut u16) -> u16
//@ req [?f]std::intrinsics::atomic_points_to(p, ?perm, ?inv_);
//@ ens [f]std::intrinsics::atomic_points_to(p, perm, inv_) &*& inv_(result) == true;
{
    unsafe { intrinsics::atomic_load::<u16, { AO::Relaxed }, false>(p) }
}

fn main() {}
