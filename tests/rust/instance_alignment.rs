// Rustc's alignment for instances of a generic struct that appear in local
// function signatures.
#[repr(C, align(2))]
pub struct Align2<T>(T);

#[repr(C)]
pub struct Wrap<T> {
    x: T,
}

pub fn concrete(_p: *mut Align2<u8>, _q: *mut Wrap<u64>)
//@ req true;
//@ ens true;
{
    //@ assert std::mem::align_of::<Align2<u8> >() == 2;
    //@ assert std::mem::align_of::<Wrap<u64> >() == 8;
}

// The layout of Wrap<*mut T> does not depend on T: Sized.
pub fn generic<T>(_p: *mut Wrap<*mut T>)
//@ req true;
//@ ens true;
{
    //@ assert std::mem::align_of::<Wrap<*mut T> >() == std::mem::size_of::<usize>();
}

pub fn not_exported(_p: *mut Wrap<u32>)
//@ req true;
//@ ens true;
{
    //@ assert std::mem::align_of::<Wrap<u16> >() == 2; //~should_fail
}

// A bound on an associated type can fix the layout of an instance in one
// function. The fact must not be generalized to every type argument.
pub trait Primitive {
    type Storage;
}

#[repr(C)]
pub struct Cell<T: Primitive> {
    v: T::Storage,
}

pub fn narrowed<T: Primitive<Storage = u8>>(_p: *mut Cell<T>)
//@ req true;
//@ ens true;
{
    //@ assert std::mem::align_of::<Cell<T> >() == 1; //~should_fail
}

pub fn widened<T: Primitive<Storage = u64>>(_p: *mut Cell<T>)
//@ req true;
//@ ens true;
{
    //@ assert std::mem::align_of::<Cell<T> >() == 8; //~should_fail
}

// VeriFast gives *const X and *mut X the same type, but a trait can select a
// different layout for each. Neither instance may get a fact.
pub trait Slot {
    type Storage;
}

impl Slot for *const u8 {
    type Storage = u8;
}

impl Slot for *mut u8 {
    type Storage = u64;
}

#[repr(C)]
pub struct Holder<T: Slot> {
    v: T::Storage,
}

pub fn holder_const(_p: *mut Holder<*const u8>)
//@ req true;
//@ ens true;
{
    //@ assert std::mem::align_of::<Holder<*const u8> >() == 8; //~should_fail
}

pub fn holder_mut(_p: *mut Holder<*mut u8>)
//@ req true;
//@ ens true;
{
    //@ assert std::mem::align_of::<Holder<*mut u8> >() == 1; //~should_fail
}

// A trait bound of the function can select the impl that fixes the layout.
// The fact must not be generalized to type arguments outside the bound.
pub trait Marker {}

pub struct Unmarked;

pub trait Pick {
    type Storage;
}

impl<T: Marker> Pick for *mut T {
    type Storage = u64;
}

impl Pick for *mut Unmarked {
    type Storage = u8;
}

#[repr(C)]
pub struct Picked<T: Pick> {
    v: T::Storage,
}

pub fn marked<T: Marker>(_p: *mut Picked<*mut T>)
//@ req true;
//@ ens true;
{
}

pub fn unmarked(_p: *mut Picked<*mut Unmarked>)
//@ req true;
//@ ens true;
{
    //@ assert std::mem::align_of::<Picked<*mut Unmarked> >() == 8; //~should_fail
}

// A trait implemented only for *mut pointers, as AtomicPrimitive is: the
// *const instance does not exist, so the fact for the *mut instance is kept.
pub trait MutOnly {
    type Storage;
}

impl<T> MutOnly for *mut T {
    type Storage = usize;
}

#[repr(C)]
pub struct MutCell<T: MutOnly> {
    v: T::Storage,
}

pub fn mut_only<T>(_p: *mut MutCell<*mut T>)
//@ req true;
//@ ens true;
{
    //@ assert std::mem::align_of::<MutCell<*mut T> >() == std::mem::size_of::<usize>();
}

fn main() {}
