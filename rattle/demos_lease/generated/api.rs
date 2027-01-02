// Written by mir2rs. Don't edit it.
#![allow(clippy::all, dead_code, non_camel_case_types, non_snake_case, non_upper_case_globals, unsafe_op_in_unsafe_fn)]
#![allow(mismatched_lifetime_syntaxes, unreachable_code, unused_assignments, unused_braces, unused_comparisons, unused_imports, unused_labels, unused_mut, unused_parens, unused_unsafe, unused_variables)]
#![warn(clippy::incompatible_msrv)]
#![allow(rustdoc::all)]

use crate::mir::{self, *};
use crate::rt;

/// `demos_lease::new`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn new(watchdog: Time, idle: Time) -> ExclusiveLease {
    let (a0, a1,) = (watchdog, idle,);
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { ExclusiveLease(mir::f0_new(Time__into_mir(a0), Time__into_mir(a1)), core::marker::PhantomData) }
}

/// `demos_lease::pilot`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn pilot(lease: ExclusiveLease) -> bool {
    let (a0,) = (lease,);
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f1_pilot(a0.0) }
}

/// `demos_lease::estopped`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn estopped(lease: ExclusiveLease) -> bool {
    let (a0,) = (lease,);
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f2_estopped(a0.0) }
}

/// `demos_lease::expire`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn expire(lease: &mut ExclusiveLease, now: Time) -> Expiry {
    let (a0, a1,) = (lease, now,);
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Expiry__from_mir(mir::f3_expire(core::ptr::from_mut(a0).cast::<u8>(), Time__into_mir(a1))) }
}

/// `demos_lease::release`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn release(lease: &mut ExclusiveLease, owner: bool) -> bool {
    let (a0, a1,) = (lease, owner,);
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f4_release(core::ptr::from_mut(a0).cast::<u8>(), a1) }
}

/// `demos_lease::left`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn left(lease: &mut ExclusiveLease, owner: bool, takeover: bool) -> bool {
    let (a0, a1, a2,) = (lease, owner, takeover,);
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f5_left(core::ptr::from_mut(a0).cast::<u8>(), a1, a2) }
}

/// `demos_lease::accept`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn accept(lease: &mut ExclusiveLease, owner: bool, parked: Option<Parked>, command: LeaseCommand, same: bool, now: Time) -> AcceptResult {
    let (a0, a1, a2, a3, a4, a5,) = (lease, owner, parked, command, same, now,);
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { AcceptResult__from_mir(mir::f6_accept(core::ptr::from_mut(a0).cast::<u8>(), a1, match a2 { None => T7_Option::v0(), Some(it) => T7_Option::v1(Parked__into_mir(it)) }, LeaseCommand__into_mir(a3), a4, Time__into_mir(a5))) }
}

/// `demos_lease::Time`. It has no invariant, so any value will do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct Time {
    pub us: u64,
    pub sub_us: u16,
}

// MIR and Rust use each other's addresses of one.
const _: () = {
    rt::check_layout::<Time>(const { rt::pick_layout(12, 16, 16) }, const { rt::pick_layout(4, 8, 8) });
    assert!(core::mem::offset_of!(Time, us) == 0);
    assert!(core::mem::offset_of!(Time, sub_us) == 8);
};

/// # Safety
/// Only MIR may have the result, which owns what this did.
#[inline]
unsafe fn Time__into_mir(it: Time) -> mir::T0_Time {
    match it {
        Time { us: f0, sub_us: f1 } => T0_Time { f0: f0, f1: f1 },
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Time__from_mir(it: mir::T0_Time) -> Time {
    match 0 {
        0 => Time { us: it.f0, sub_us: it.f1 },
        _ => rt::unreachable(),
    }
}

/// `demos_lease::ExclusiveLease`. Only translated code makes one, so it has the invariant that Rattle proved.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct ExclusiveLease(mir::T1_ExclusiveLease, core::marker::PhantomData<(*mut (),)>);

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for ExclusiveLease {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for ExclusiveLease {}

/// `demos_lease::Expiry`. It has no invariant, so any value will do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Expiry {
    pub expired: bool,
    pub park: Option<Parked>,
}

/// # Safety
/// Only MIR may have the result, which owns what this did.
#[inline]
unsafe fn Expiry__into_mir(it: Expiry) -> mir::T6_Expiry {
    match it {
        Expiry { expired: f0, park: f1 } => T6_Expiry { f0: f0, f1: match f1 { None => T7_Option::v0(), Some(it) => T7_Option::v1(Parked__into_mir(it)) } },
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Expiry__from_mir(it: mir::T6_Expiry) -> Expiry {
    match 0 {
        0 => Expiry { expired: it.f0, park: { let it: T7_Option = it.f1; match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Parked__from_mir(rt::field::<_, T4_Parked>(&it, 1, 0))) } } },
        _ => rt::unreachable(),
    }
}

/// `demos_lease::Parked`. It has no invariant, so any value will do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct Parked {
    pub ignored: bool,
    pub command: LeaseCommand,
}

// MIR and Rust use each other's addresses of one.
const _: () = {
    rt::check_layout::<Parked>(2, 1);
    assert!(core::mem::offset_of!(Parked, ignored) == 0);
    assert!(core::mem::offset_of!(Parked, command) == 1);
};

/// # Safety
/// Only MIR may have the result, which owns what this did.
#[inline]
unsafe fn Parked__into_mir(it: Parked) -> mir::T4_Parked {
    match it {
        Parked { command: f0, ignored: f1 } => T4_Parked { f0: LeaseCommand__into_mir(f0), f1: f1 },
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Parked__from_mir(it: mir::T4_Parked) -> Parked {
    match 0 {
        0 => Parked { command: LeaseCommand__from_mir(it.f0), ignored: it.f1 },
        _ => rt::unreachable(),
    }
}

/// `demos_lease::LeaseCommand`. It has no invariant, so any value will do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum LeaseCommand {
    Motion = 0,
    Estop = 1,
    ResetEstop = 2,
    Respawn = 3,
}

// MIR and Rust use each other's addresses of one.
const _: () = {
    rt::check_layout::<LeaseCommand>(1, 1);
    #[repr(C)]
    struct LeaseCommand__v0(u8);
    #[repr(C)]
    struct LeaseCommand__v1(u8);
    #[repr(C)]
    struct LeaseCommand__v2(u8);
    #[repr(C)]
    struct LeaseCommand__v3(u8);
};

/// # Safety
/// Only MIR may have the result, which owns what this did.
#[inline]
unsafe fn LeaseCommand__into_mir(it: LeaseCommand) -> mir::T5_LeaseCommand {
    match it {
        LeaseCommand::Motion => T5_LeaseCommand::v0(),
        LeaseCommand::Estop => T5_LeaseCommand::v1(),
        LeaseCommand::ResetEstop => T5_LeaseCommand::v2(),
        LeaseCommand::Respawn => T5_LeaseCommand::v3(),
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn LeaseCommand__from_mir(it: mir::T5_LeaseCommand) -> LeaseCommand {
    match rt::Enum::variant_of(&it) {
        0 => LeaseCommand::Motion,
        1 => LeaseCommand::Estop,
        2 => LeaseCommand::ResetEstop,
        3 => LeaseCommand::Respawn,
        _ => rt::unreachable(),
    }
}

/// `demos_lease::AcceptResult`. It has no invariant, so any value will do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AcceptResult {
    pub motion: MotionUpdate,
    pub expiry: Expiry,
    pub applied: bool,
}

/// # Safety
/// Only MIR may have the result, which owns what this did.
#[inline]
unsafe fn AcceptResult__into_mir(it: AcceptResult) -> mir::T8_AcceptResult {
    match it {
        AcceptResult { motion: f0, expiry: f1, applied: f2 } => T8_AcceptResult { f0: MotionUpdate__into_mir(f0), f1: Expiry__into_mir(f1), f2: f2 },
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn AcceptResult__from_mir(it: mir::T8_AcceptResult) -> AcceptResult {
    match 0 {
        0 => AcceptResult { motion: MotionUpdate__from_mir(it.f0), expiry: Expiry__from_mir(it.f1), applied: it.f2 },
        _ => rt::unreachable(),
    }
}

/// `demos_lease::MotionUpdate`. It has no invariant, so any value will do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum MotionUpdate {
    Keep = 0,
    Clear = 1,
    Store = 2,
}

// MIR and Rust use each other's addresses of one.
const _: () = {
    rt::check_layout::<MotionUpdate>(1, 1);
    #[repr(C)]
    struct MotionUpdate__v0(u8);
    #[repr(C)]
    struct MotionUpdate__v1(u8);
    #[repr(C)]
    struct MotionUpdate__v2(u8);
};

/// # Safety
/// Only MIR may have the result, which owns what this did.
#[inline]
unsafe fn MotionUpdate__into_mir(it: MotionUpdate) -> mir::T9_MotionUpdate {
    match it {
        MotionUpdate::Keep => T9_MotionUpdate::v0(),
        MotionUpdate::Clear => T9_MotionUpdate::v1(),
        MotionUpdate::Store => T9_MotionUpdate::v2(),
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn MotionUpdate__from_mir(it: mir::T9_MotionUpdate) -> MotionUpdate {
    match rt::Enum::variant_of(&it) {
        0 => MotionUpdate::Keep,
        1 => MotionUpdate::Clear,
        2 => MotionUpdate::Store,
        _ => rt::unreachable(),
    }
}
