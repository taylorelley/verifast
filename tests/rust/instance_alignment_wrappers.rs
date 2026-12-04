// VeriFast gives UnsafeCell<X> and ManuallyDrop<X> the type of X, and a
// closure the type (). A trait can still give a generic struct a different
// layout for each of these Rust types, so an alignment fact about one instance
// would also be asserted for the others.
use std::cell::UnsafeCell;
use std::mem::ManuallyDrop;

pub trait Pick {
    type Out;
}

impl Pick for u8 {
    type Out = u8;
}

impl Pick for UnsafeCell<u8> {
    type Out = u32;
}

impl Pick for ManuallyDrop<u8> {
    type Out = u64;
}

#[repr(C)]
pub struct Sel<T: Pick> {
    v: T::Out,
}

// The fact for Sel<u8> would also cover Sel<UnsafeCell<u8>> and
// Sel<ManuallyDrop<u8>>, whose alignments are 4 and 8.
pub fn plain(_p: *mut Sel<u8>)
//@ req true;
//@ ens true;
{
    //@ assert std::mem::align_of::<Sel<u8> >() == 1; //~should_fail
}

pub fn cell(_p: *mut Sel<UnsafeCell<u8>>)
//@ req true;
//@ ens true;
{
    //@ assert std::mem::align_of::<Sel<u8> >() == 4; //~should_fail
}

pub fn manual(_p: *mut Sel<ManuallyDrop<u8>>)
//@ req true;
//@ ens true;
{
    //@ assert std::mem::align_of::<Sel<u8> >() == 8; //~should_fail
}

// With all three instances in one signature, the facts would contradict each
// other.
pub fn all(_p: *mut Sel<u8>, _q: *mut Sel<UnsafeCell<u8>>, _r: *mut Sel<ManuallyDrop<u8>>)
//@ req true;
//@ ens true;
{
    //@ assert false; //~should_fail
}

// A wrapper inside a pointer argument is not visible to VeriFast either.
impl Pick for *mut u8 {
    type Out = u8;
}

impl Pick for *mut UnsafeCell<u8> {
    type Out = u64;
}

pub fn pointer(_p: *mut Sel<*mut u8>)
//@ req true;
//@ ens true;
{
    //@ assert std::mem::align_of::<Sel<*mut u8> >() == 1; //~should_fail
}

// A struct whose layout does not depend on a trait keeps its facts: the
// wrappers are repr(transparent).
#[repr(C)]
pub struct Plain<T> {
    v: T,
}

pub fn structural(_p: *mut Plain<u16>)
//@ req true;
//@ ens true;
{
    //@ assert std::mem::align_of::<Plain<u16> >() == 2;
}

// A closure that captures a u64 has the type () in VeriFast, but Plain of it is
// 8-aligned.
pub fn unit(_p: *mut Plain<()>)
//@ req true;
//@ ens true;
{
    //@ assert std::mem::align_of::<Plain<()> >() == 1; //~should_fail
}

fn main() {}
