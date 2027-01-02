// Written by mir2rs. Don't edit it.
#![allow(clippy::all, dead_code, non_camel_case_types, non_snake_case, non_upper_case_globals, unsafe_op_in_unsafe_fn)]
#![allow(mismatched_lifetime_syntaxes, unreachable_code, unused_assignments, unused_braces, unused_comparisons, unused_imports, unused_labels, unused_mut, unused_parens, unused_unsafe, unused_variables)]
#![warn(clippy::incompatible_msrv)]
#![allow(rustdoc::all)]

use crate::mir::{self, *};
use crate::rt;

/// `demos_follower::new`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn new(max: Option<usize>, max_paths: usize) -> Scheduler {
    let (a0, a1,) = (max, max_paths,);
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Scheduler(core::cell::UnsafeCell::new(mir::f0_new(match a0 { None => T0_Option::v0(), Some(it) => T0_Option::v1(it) }, a1)), core::marker::PhantomData) }
}

/// `demos_follower::step`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn step(s: &mut Scheduler, path: usize, event: Event) -> Effects {
    let (a0, a1, a2,) = (s, path, event,);
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Effects__from_mir(mir::f1_step(core::ptr::from_mut(a0).cast::<u8>(), a1, Event__into_mir(a2))) }
}

/// `demos_follower::admit`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn admit(s: &mut Scheduler) -> Option<Admission> {
    let (a0,) = (s,);
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T24_Option = mir::f2_admit(core::ptr::from_mut(a0).cast::<u8>()); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Admission__from_mir(rt::field::<_, T25_Admission>(&it, 1, const { rt::pick_layout(4, 8, 8) }))) } } }
}

/// `demos_follower::evict_if_full`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn evict_if_full(s: &mut Scheduler) -> Option<Eviction> {
    let (a0,) = (s,);
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T24_Option = mir::f3_evict_if_full(core::ptr::from_mut(a0).cast::<u8>()); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Eviction__from_mir(rt::field::<_, T25_Admission>(&it, 1, const { rt::pick_layout(4, 8, 8) }))) } } }
}

/// `demos_follower::drain`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn drain(s: &mut Scheduler) -> Option<Departing> {
    let (a0,) = (s,);
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T28_Option = mir::f4_drain(core::ptr::from_mut(a0).cast::<u8>()); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Departing__from_mir(rt::field::<_, T29_Departing>(&it, 1, 0))) } } }
}

/// `demos_follower::overflowed`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn overflowed(s: &Scheduler) -> bool {
    let (a0,) = (s,);
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f5_overflowed(core::ptr::from_ref(a0).cast_mut().cast::<u8>()) }
}

/// `demos_follower::needs_rescan`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn needs_rescan(s: &Scheduler) -> bool {
    let (a0,) = (s,);
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f6_needs_rescan(core::ptr::from_ref(a0).cast_mut().cast::<u8>()) }
}

/// `demos_follower::clear_overflow`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn clear_overflow(s: &mut Scheduler) -> () {
    let (a0,) = (s,);
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f7_clear_overflow(core::ptr::from_mut(a0).cast::<u8>()) }
}

/// `demos_follower::mark_overflow`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn mark_overflow(s: &mut Scheduler) -> () {
    let (a0,) = (s,);
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f8_mark_overflow(core::ptr::from_mut(a0).cast::<u8>()) }
}

/// `demos_follower::reject_if_full`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn reject_if_full(s: &mut Scheduler) -> bool {
    let (a0,) = (s,);
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f9_reject_if_full(core::ptr::from_mut(a0).cast::<u8>()) }
}

/// `demos_follower::tracked`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn tracked(s: &Scheduler) -> usize {
    let (a0,) = (s,);
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f10_tracked(core::ptr::from_ref(a0).cast_mut().cast::<u8>()) }
}

/// `demos_follower::waiting`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn waiting(s: &Scheduler) -> usize {
    let (a0,) = (s,);
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f11_waiting(core::ptr::from_ref(a0).cast_mut().cast::<u8>()) }
}

/// `demos_follower::finished`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn finished(s: &Scheduler) -> usize {
    let (a0,) = (s,);
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f12_finished(core::ptr::from_ref(a0).cast_mut().cast::<u8>()) }
}

/// `demos_follower::cases::follower_cases`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn follower_cases(bytes: &[u8]) -> u64 {
    let (a0,) = (bytes,);
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f13_follower_cases(T30_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `demos_follower::Scheduler`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Scheduler(core::cell::UnsafeCell<mir::T1_Scheduler>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Scheduler {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f14_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Scheduler {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Scheduler {}

// Its cell is only so that `&` allows what MIR does. Nothing in its MIR changes through a `&`, so a panic between calls
// leaves it whole.
impl core::panic::RefUnwindSafe for Scheduler {}

/// `demos_follower::Event`. It has no invariant, so any value will do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Event {
    Present,
    Absent,
    TaskEnded,
    WatchChanged(bool),
    Shutdown,
    Rebind,
}

/// # Safety
/// Only MIR may have the result, which owns what this did.
#[inline]
unsafe fn Event__into_mir(it: Event) -> mir::T20_Event {
    match it {
        Event::Present => T20_Event::v0(),
        Event::Absent => T20_Event::v1(),
        Event::TaskEnded => T20_Event::v2(),
        Event::WatchChanged(f0) => T20_Event::v3(f0),
        Event::Shutdown => T20_Event::v4(),
        Event::Rebind => T20_Event::v5(),
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Event__from_mir(it: mir::T20_Event) -> Event {
    match rt::Enum::variant_of(&it) {
        0 => Event::Present,
        1 => Event::Absent,
        2 => Event::TaskEnded,
        3 => Event::WatchChanged(rt::field::<_, bool>(&it, 3, 0)),
        4 => Event::Shutdown,
        5 => Event::Rebind,
        _ => rt::unreachable(),
    }
}

/// `demos_follower::Effects`. It has no invariant, so any value will do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Effects {
    pub action: Action,
    pub forget: bool,
}

/// # Safety
/// Only MIR may have the result, which owns what this did.
#[inline]
unsafe fn Effects__into_mir(it: Effects) -> mir::T21_Effects {
    match it {
        Effects { action: f0, forget: f1 } => T21_Effects { f0: Action__into_mir(f0), f1: f1 },
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Effects__from_mir(it: mir::T21_Effects) -> Effects {
    match 0 {
        0 => Effects { action: Action__from_mir(it.f0), forget: it.f1 },
        _ => rt::unreachable(),
    }
}

/// `demos_follower::Admission`. It has no invariant, so any value will do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct Admission {
    pub path: usize,
    pub ticket: u64,
}

// MIR and Rust use each other's addresses of one.
const _: () = {
    rt::check_layout::<Admission>(const { rt::pick_layout(12, 16, 16) }, const { rt::pick_layout(4, 8, 8) });
    assert!(core::mem::offset_of!(Admission, path) == 0);
    assert!(core::mem::offset_of!(Admission, ticket) == const { rt::pick_layout(4, 8, 8) });
};

/// # Safety
/// Only MIR may have the result, which owns what this did.
#[inline]
unsafe fn Admission__into_mir(it: Admission) -> mir::T25_Admission {
    match it {
        Admission { path: f0, ticket: f1 } => T25_Admission { f0: f0, f1: f1 },
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Admission__from_mir(it: mir::T25_Admission) -> Admission {
    match 0 {
        0 => Admission { path: it.f0, ticket: it.f1 },
        _ => rt::unreachable(),
    }
}

/// `demos_follower::Eviction`. It has no invariant, so any value will do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct Eviction {
    pub path: usize,
    pub ticket: u64,
}

// MIR and Rust use each other's addresses of one.
const _: () = {
    rt::check_layout::<Eviction>(const { rt::pick_layout(12, 16, 16) }, const { rt::pick_layout(4, 8, 8) });
    assert!(core::mem::offset_of!(Eviction, path) == 0);
    assert!(core::mem::offset_of!(Eviction, ticket) == const { rt::pick_layout(4, 8, 8) });
};

/// # Safety
/// Only MIR may have the result, which owns what this did.
#[inline]
unsafe fn Eviction__into_mir(it: Eviction) -> mir::T25_Admission {
    match it {
        Eviction { path: f0, ticket: f1 } => T25_Admission { f0: f0, f1: f1 },
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Eviction__from_mir(it: mir::T25_Admission) -> Eviction {
    match 0 {
        0 => Eviction { path: it.f0, ticket: it.f1 },
        _ => rt::unreachable(),
    }
}

/// `demos_follower::Departing`. It has no invariant, so any value will do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Departing {
    pub path: usize,
    pub action: Action,
}

/// # Safety
/// Only MIR may have the result, which owns what this did.
#[inline]
unsafe fn Departing__into_mir(it: Departing) -> mir::T29_Departing {
    match it {
        Departing { path: f0, action: f1 } => T29_Departing { f0: f0, f1: Action__into_mir(f1) },
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Departing__from_mir(it: mir::T29_Departing) -> Departing {
    match 0 {
        0 => Departing { path: it.f0, action: Action__from_mir(it.f1) },
        _ => rt::unreachable(),
    }
}

/// `demos_follower::Action`. It has no invariant, so any value will do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Action {
    Idle,
    StartRead,
    StartWatch,
    AbortWatch,
    CancelSlot(Reason),
    DrainAll,
}

/// # Safety
/// Only MIR may have the result, which owns what this did.
#[inline]
unsafe fn Action__into_mir(it: Action) -> mir::T22_Action {
    match it {
        Action::Idle => T22_Action::v0(),
        Action::StartRead => T22_Action::v1(),
        Action::StartWatch => T22_Action::v2(),
        Action::AbortWatch => T22_Action::v3(),
        Action::CancelSlot(f0) => T22_Action::v4(Reason__into_mir(f0)),
        Action::DrainAll => T22_Action::v5(),
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Action__from_mir(it: mir::T22_Action) -> Action {
    match rt::Enum::variant_of(&it) {
        0 => Action::Idle,
        1 => Action::StartRead,
        2 => Action::StartWatch,
        3 => Action::AbortWatch,
        4 => Action::CancelSlot(Reason__from_mir(rt::field::<_, T23_Reason>(&it, 4, 0))),
        5 => Action::DrainAll,
        _ => rt::unreachable(),
    }
}

/// `demos_follower::Reason`. It has no invariant, so any value will do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Reason {
    Replaced = 0,
    Disconnected = 1,
}

// MIR and Rust use each other's addresses of one.
const _: () = {
    rt::check_layout::<Reason>(1, 1);
    #[repr(C)]
    struct Reason__v0(u8);
    #[repr(C)]
    struct Reason__v1(u8);
};

/// # Safety
/// Only MIR may have the result, which owns what this did.
#[inline]
unsafe fn Reason__into_mir(it: Reason) -> mir::T23_Reason {
    match it {
        Reason::Replaced => T23_Reason::v0(),
        Reason::Disconnected => T23_Reason::v1(),
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Reason__from_mir(it: mir::T23_Reason) -> Reason {
    match rt::Enum::variant_of(&it) {
        0 => Reason::Replaced,
        1 => Reason::Disconnected,
        _ => rt::unreachable(),
    }
}
