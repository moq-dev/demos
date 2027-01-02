// Written by mir2rs. Don't edit it.
#![allow(clippy::all, dead_code, non_camel_case_types, non_snake_case, non_upper_case_globals, unsafe_op_in_unsafe_fn)]
#![allow(mismatched_lifetime_syntaxes, unreachable_code, unused_assignments, unused_braces, unused_comparisons, unused_imports, unused_labels, unused_mut, unused_parens, unused_unsafe, unused_variables)]
#![warn(clippy::incompatible_msrv)]
#![allow(rustdoc::all)]

use crate::mir::{self, *};
use crate::rt;

impl Track {
/// `boy_core::playback::impl-Track::active`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn active(self) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f0_active(Track__into_mir(self)) }
}
}

impl Track {
/// `boy_core::playback::impl-Track::update`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn update(self, wanted: bool) -> Self {
    let (a0,) = (wanted,);
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Track__from_mir(mir::f1_update(Track__into_mir(self), a0)) }
}
}

/// `boy_core::playback::playing`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn playing(video: Track, audio: Track) -> bool {
    let (a0, a1,) = (video, audio,);
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f2_playing(Track__into_mir(a0), Track__into_mir(a1)) }
}

/// `boy_core::playback::wake`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn wake(ready: bool, another: bool) -> Wake {
    let (a0, a1,) = (ready, another,);
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Wake__from_mir(mir::f3_wake(a0, a1)) }
}

/// `boy_core::playback::skipped`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn skipped(late: u128, period: u128) -> bool {
    let (a0, a1,) = (late, period,);
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f4_skipped(a0, a1) }
}

/// `boy_core::playback::reanchor`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn reanchor(audio: Track, skipped: bool) -> bool {
    let (a0, a1,) = (audio, skipped,);
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f5_reanchor(Track__into_mir(a0), a1) }
}

/// `boy_core::status::tick`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn tick(last: Option<u64>, group: Option<u64>, raw: u64) -> Option<u64> {
    let (a0, a1, a2,) = (last, group, raw,);
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T2_Option = mir::f6_tick(match a0 { None => T2_Option::v0(), Some(it) => T2_Option::v1(it) }, match a1 { None => T2_Option::v0(), Some(it) => T2_Option::v1(it) }, a2); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(rt::field::<_, u64>(&it, 1, const { rt::pick_layout(4, 8, 8) })) } } }
}

/// `boy_core::input::max_command`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn max_command() -> usize {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f7_max_command() }
}

/// `boy_core::input::accepts`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn accepts(id: &str) -> bool {
    let (a0,) = (id,);
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f8_accepts(T3_RefStr { f0: T4_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut() } }) }
}

/// `boy_core::input::echo`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn echo(seq: Option<u32>, sent_ms: Option<u64>) -> Option<Echo> {
    let (a0, a1,) = (seq, sent_ms,);
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T6_Option = mir::f9_echo(match a0 { None => T5_Option::v0(), Some(it) => T5_Option::v1(it) }, match a1 { None => T2_Option::v0(), Some(it) => T2_Option::v1(it) }); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Echo__from_mir(rt::field::<_, T7_Echo>(&it, 1, const { rt::pick_layout(4, 8, 8) }))) } } }
}

/// `boy_core::input::stages`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn stages(raw: Vec<(String, f64)>) -> Stages {
    let (a0,) = (raw,);
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Stages__from_mir(mir::f10_stages({ let (block, capacity, len) = rt::vec_parts::<T11_generated_5515cc7a453fbe40>(a0.into_iter().map(|it| { let mut all = it; T11_generated_5515cc7a453fbe40 { f0: T12_String { f0: { let (block, capacity, len) = rt::vec_parts::<u8>(all.0.into_bytes()); T8_Vec { f0: T9_Header { f0: block as *mut u8, f1: capacity, f2: len }, f1: T10_Global {} } } }, f1: all.1 } }).collect::<Vec<_>>()); T8_Vec { f0: T9_Header { f0: block as *mut u8, f1: capacity, f2: len }, f1: T10_Global {} } })) }
}

impl Batch {
/// `boy_core::input::impl-Batch::len`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn len(&self) -> usize {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f11_len(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Batch {
/// `boy_core::input::impl-Batch::is_empty`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn is_empty(&self) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f12_is_empty(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Batch {
/// `boy_core::input::impl-Batch::pop_first`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn pop_first(&mut self) -> Option<(String, Change)> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T17_Option = mir::f13_pop_first(core::ptr::from_mut(self).cast::<u8>()); match rt::Enum::variant_of(&it) { 0 => None, _ => Some({ let all: T18_generated_5515cc7a453fbe40 = rt::field::<_, T18_generated_5515cc7a453fbe40>(&it, 1, 0); (String::from_utf8_unchecked({ let it = all.f0.f0.f0; rt::vec_from::<u8>(it.f0, it.f1, it.f2) }), Change__from_mir(all.f1)) }) } } }
}
}

impl Batch {
/// `boy_core::input::impl-Batch::keys`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn keys(&self) -> Vec<String> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it = mir::f14_keys(core::ptr::from_ref(self).cast_mut().cast::<u8>()).f0; rt::vec_from::<T12_String>(it.f0, it.f1, it.f2).into_iter().map(|it| String::from_utf8_unchecked({ let it = it.f0.f0; rt::vec_from::<u8>(it.f0, it.f1, it.f2) })).collect::<Vec<_>>() } }
}
}

impl Queue {
/// `boy_core::input::impl-Queue::new`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn new() -> Self {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Queue(core::cell::UnsafeCell::new(mir::f15_new()), core::marker::PhantomData) }
}
}

impl Queue {
/// `boy_core::input::impl-Queue::accepting`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn accepting(&self) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f16_accepting(core::ptr::from_ref(self).cast_mut().cast::<u8>()) }
}
}

impl Queue {
/// `boy_core::input::impl-Queue::resume`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn resume(&mut self) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f17_resume(core::ptr::from_mut(self).cast::<u8>()) }
}
}

impl Queue {
/// `boy_core::input::impl-Queue::park`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn park(&mut self) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f18_park(core::ptr::from_mut(self).cast::<u8>()) }
}
}

impl Queue {
/// `boy_core::input::impl-Queue::take`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn take(&mut self) -> Batch {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Batch(core::cell::UnsafeCell::new(mir::f19_take(core::ptr::from_mut(self).cast::<u8>())), core::marker::PhantomData) }
}
}

impl Queue {
/// `boy_core::input::impl-Queue::record`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn record(&mut self, id: String, command: Command) -> () {
    let (a0, a1,) = (id, command,);
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f20_record(core::ptr::from_mut(self).cast::<u8>(), T12_String { f0: { let (block, capacity, len) = rt::vec_parts::<u8>(a0.into_bytes()); T8_Vec { f0: T9_Header { f0: block as *mut u8, f1: capacity, f2: len }, f1: T10_Global {} } } }, Command__into_mir(a1)) }
}
}

/// `boy_core::status::breakdown`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn breakdown(encode: u128, elapsed: u128, stamps: Stages) -> Vec<Component> {
    let (a0, a1, a2,) = (encode, elapsed, stamps,);
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it = mir::f21_breakdown(a0, a1, Stages__into_mir(a2)).f0; rt::vec_from::<Component>(it.f0, it.f1, it.f2) } }
}

impl Stats {
/// `boy_core::stats::impl-Stats::new`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn new(now: u64) -> Self {
    let (a0,) = (now,);
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Stats(mir::f22_new(a0), core::marker::PhantomData) }
}
}

impl Stats {
/// `boy_core::stats::impl-Stats::resume`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn resume(&mut self, now: u64) -> () {
    let (a0,) = (now,);
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f23_resume(core::ptr::from_mut(self).cast::<u8>(), a0) }
}
}

impl Stats {
/// `boy_core::stats::impl-Stats::frame`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn frame(&mut self, now: u64, video: bool, audio: bool) -> () {
    let (a0, a1, a2,) = (now, video, audio,);
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f24_frame(core::ptr::from_mut(self).cast::<u8>(), a0, a1, a2) }
}
}

impl Stats {
/// `boy_core::stats::impl-Stats::report`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn report(self, now: u64) -> Report {
    let (a0,) = (now,);
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Report__from_mir(mir::f25_report(self.0, a0)) }
}
}

/// `boy_core::anarchy::press`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn press(mask: u8, index: u8) -> u8 {
    let (a0, a1,) = (mask, index,);
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f26_press(a0, a1) }
}

/// `boy_core::anarchy::held`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn held(mask: u8, index: u8) -> bool {
    let (a0, a1,) = (mask, index,);
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f27_held(a0, a1) }
}

impl Tally {
/// `boy_core::anarchy::impl-Tally::passed`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn passed(self) -> bool {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f28_passed(Tally__into_mir(self)) }
}
}

impl Crowd {
/// `boy_core::anarchy::impl-Crowd::new`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn new(controllers: core::num::NonZero<u8>) -> Self {
    let (a0,) = (controllers,);
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Crowd(core::cell::UnsafeCell::new(mir::f29_new(T42_NonZero { f0: T43_InnerU8 { f0: a0.get() } })), core::marker::PhantomData) }
}
}

impl Crowd {
/// `boy_core::anarchy::impl-Crowd::park`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn park(&mut self) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f30_park(core::ptr::from_mut(self).cast::<u8>()) }
}
}

impl Crowd {
/// `boy_core::anarchy::impl-Crowd::reset`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn reset(&mut self) -> () {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f31_reset(core::ptr::from_mut(self).cast::<u8>()) }
}
}

impl Crowd {
/// `boy_core::anarchy::impl-Crowd::frame`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn frame(&mut self, changes: Batch, now: u64, elapsed: u128, encode: u128) -> Tally {
    let (a0, a1, a2, a3,) = (changes, now, elapsed, encode,);
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { Tally__from_mir(mir::f32_frame(core::ptr::from_mut(self).cast::<u8>(), core::mem::ManuallyDrop::new(a0).0.get().read(), a1, a2, a3)) }
}
}

impl Crowd {
/// `boy_core::anarchy::impl-Crowd::union`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn union(&self, controller: Option<u8>) -> u8 {
    let (a0,) = (controller,);
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f33_union(core::ptr::from_ref(self).cast_mut().cast::<u8>(), match a0 { None => T61_Option::v0(), Some(it) => T61_Option::v1(it) }) }
}
}

impl Crowd {
/// `boy_core::anarchy::impl-Crowd::player`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn player(&self, id: &str) -> Option<Player> {
    let (a0,) = (id,);
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it: T62_Option = mir::f34_player(core::ptr::from_ref(self).cast_mut().cast::<u8>(), T3_RefStr { f0: T4_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut() } }); match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Player__from_mir(rt::field::<_, T63_Player>(&it, 1, 0))) } } }
}
}

impl Crowd {
/// `boy_core::anarchy::impl-Crowd::players`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn players(&self) -> Vec<(String, Player)> {
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { { let it = mir::f35_players(core::ptr::from_ref(self).cast_mut().cast::<u8>()).f0; rt::vec_from::<T66_generated_5515cc7a453fbe40>(it.f0, it.f1, it.f2).into_iter().map(|it| { let all: T66_generated_5515cc7a453fbe40 = it; (String::from_utf8_unchecked({ let it = all.f0.f0.f0; rt::vec_from::<u8>(it.f0, it.f1, it.f2) }), Player__from_mir(all.f1)) }).collect::<Vec<_>>() } }
}
}

/// `boy_core::cases::boy_cases`. Rattle proved that its MIR has no undefined behavior, and that it ends, whatever the arguments.
#[inline]
pub fn boy_cases(bytes: &[u8]) -> u64 {
    let (a0,) = (bytes,);
    // SAFETY: Rattle proved the MIR for all values of these types, and tests check the translation.
    unsafe { mir::f36_boy_cases(T4_RefSlice { f1: a0.len(), f0: a0.as_ptr().cast_mut().cast() }) }
}

/// `boy_core::playback::Track`. It has no invariant, so any value will do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Track {
    Idle = 0,
    Start = 1,
    Playing = 2,
    Stop = 3,
}

// MIR and Rust use each other's addresses of one.
const _: () = {
    rt::check_layout::<Track>(1, 1);
    #[repr(C)]
    struct Track__v0(u8);
    #[repr(C)]
    struct Track__v1(u8);
    #[repr(C)]
    struct Track__v2(u8);
    #[repr(C)]
    struct Track__v3(u8);
};

/// # Safety
/// Only MIR may have the result, which owns what this did.
#[inline]
unsafe fn Track__into_mir(it: Track) -> mir::T0_Track {
    match it {
        Track::Idle => T0_Track::v0(),
        Track::Start => T0_Track::v1(),
        Track::Playing => T0_Track::v2(),
        Track::Stop => T0_Track::v3(),
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Track__from_mir(it: mir::T0_Track) -> Track {
    match rt::Enum::variant_of(&it) {
        0 => Track::Idle,
        1 => Track::Start,
        2 => Track::Playing,
        3 => Track::Stop,
        _ => rt::unreachable(),
    }
}

/// `boy_core::playback::Wake`. It has no invariant, so any value will do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Wake {
    Resume = 0,
    Wait = 1,
    End = 2,
}

// MIR and Rust use each other's addresses of one.
const _: () = {
    rt::check_layout::<Wake>(1, 1);
    #[repr(C)]
    struct Wake__v0(u8);
    #[repr(C)]
    struct Wake__v1(u8);
    #[repr(C)]
    struct Wake__v2(u8);
};

/// # Safety
/// Only MIR may have the result, which owns what this did.
#[inline]
unsafe fn Wake__into_mir(it: Wake) -> mir::T1_Wake {
    match it {
        Wake::Resume => T1_Wake::v0(),
        Wake::Wait => T1_Wake::v1(),
        Wake::End => T1_Wake::v2(),
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Wake__from_mir(it: mir::T1_Wake) -> Wake {
    match rt::Enum::variant_of(&it) {
        0 => Wake::Resume,
        1 => Wake::Wait,
        2 => Wake::End,
        _ => rt::unreachable(),
    }
}

/// `boy_core::input::Echo`. It has no invariant, so any value will do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct Echo {
    pub sent_ms: u64,
    pub seq: u32,
}

// MIR and Rust use each other's addresses of one.
const _: () = {
    rt::check_layout::<Echo>(const { rt::pick_layout(12, 16, 16) }, const { rt::pick_layout(4, 8, 8) });
    assert!(core::mem::offset_of!(Echo, sent_ms) == 0);
    assert!(core::mem::offset_of!(Echo, seq) == 8);
};

/// # Safety
/// Only MIR may have the result, which owns what this did.
#[inline]
unsafe fn Echo__into_mir(it: Echo) -> mir::T7_Echo {
    match it {
        Echo { seq: f0, sent_ms: f1 } => T7_Echo { f0: f0, f1: f1 },
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Echo__from_mir(it: mir::T7_Echo) -> Echo {
    match 0 {
        0 => Echo { seq: it.f0, sent_ms: it.f1 },
        _ => rt::unreachable(),
    }
}

/// `boy_core::input::Stages`. It has no invariant, so any value will do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Stages {
    pub received: Option<u128>,
    pub decoded: Option<u128>,
    pub rendered: Option<u128>,
}

/// # Safety
/// Only MIR may have the result, which owns what this did.
#[inline]
unsafe fn Stages__into_mir(it: Stages) -> mir::T15_Stages {
    match it {
        Stages { received: f0, decoded: f1, rendered: f2 } => T15_Stages { f0: match f0 { None => T16_Option::v0(), Some(it) => T16_Option::v1(it) }, f1: match f1 { None => T16_Option::v0(), Some(it) => T16_Option::v1(it) }, f2: match f2 { None => T16_Option::v0(), Some(it) => T16_Option::v1(it) } },
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Stages__from_mir(it: mir::T15_Stages) -> Stages {
    match 0 {
        0 => Stages { received: { let it: T16_Option = it.f0; match rt::Enum::variant_of(&it) { 0 => None, _ => Some(rt::field::<_, u128>(&it, 1, 16)) } }, decoded: { let it: T16_Option = it.f1; match rt::Enum::variant_of(&it) { 0 => None, _ => Some(rt::field::<_, u128>(&it, 1, 16)) } }, rendered: { let it: T16_Option = it.f2; match rt::Enum::variant_of(&it) { 0 => None, _ => Some(rt::field::<_, u128>(&it, 1, 16)) } } },
        _ => rt::unreachable(),
    }
}

/// `boy_core::input::Batch`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Batch(core::cell::UnsafeCell<mir::T26_Batch>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Batch {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f37_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Batch {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Batch {}

// Its cell is only so that `&` allows what MIR does. Nothing in its MIR changes through a `&`, so a panic between calls
// leaves it whole.
impl core::panic::RefUnwindSafe for Batch {}

/// `boy_core::input::Change`. It has no invariant, so any value will do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Change {
    pub left: bool,
    pub buttons: Option<Buttons>,
    pub reset: bool,
}

/// # Safety
/// Only MIR may have the result, which owns what this did.
#[inline]
unsafe fn Change__into_mir(it: Change) -> mir::T19_Change {
    match it {
        Change { left: f0, buttons: f1, reset: f2 } => T19_Change { f0: f0, f1: match f1 { None => T20_Option::v0(), Some(it) => T20_Option::v1(Buttons__into_mir(it)) }, f2: f2 },
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Change__from_mir(it: mir::T19_Change) -> Change {
    match 0 {
        0 => Change { left: it.f0, buttons: { let it: T20_Option = it.f1; match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Buttons__from_mir(rt::field::<_, T21_Buttons>(&it, 1, 0))) } }, reset: it.f2 },
        _ => rt::unreachable(),
    }
}

/// `boy_core::input::Queue`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Queue(core::cell::UnsafeCell<mir::T24_Queue>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Queue {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f38_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Queue {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Queue {}

// Its cell is only so that `&` allows what MIR does. Nothing in its MIR changes through a `&`, so a panic between calls
// leaves it whole.
impl core::panic::RefUnwindSafe for Queue {}

/// `boy_core::input::Command`. It has no invariant, so any value will do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Command {
    Left,
    Reset,
    Buttons(Buttons),
}

/// # Safety
/// Only MIR may have the result, which owns what this did.
#[inline]
unsafe fn Command__into_mir(it: Command) -> mir::T36_Command {
    match it {
        Command::Left => T36_Command::v0(),
        Command::Reset => T36_Command::v1(),
        Command::Buttons(f0) => T36_Command::v2(Buttons__into_mir(f0)),
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Command__from_mir(it: mir::T36_Command) -> Command {
    match rt::Enum::variant_of(&it) {
        0 => Command::Left,
        1 => Command::Reset,
        2 => Command::Buttons(Buttons__from_mir(rt::field::<_, T21_Buttons>(&it, 2, 0))),
        _ => rt::unreachable(),
    }
}

/// `boy_core::status::Component`. It has no invariant, so any value will do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct Component {
    pub ms: u32,
    pub label: Label,
}

// MIR and Rust use each other's addresses of one.
const _: () = {
    rt::check_layout::<Component>(8, 4);
    assert!(core::mem::offset_of!(Component, ms) == 0);
    assert!(core::mem::offset_of!(Component, label) == 4);
};

/// # Safety
/// Only MIR may have the result, which owns what this did.
#[inline]
unsafe fn Component__into_mir(it: Component) -> mir::T68_Component {
    match it {
        Component { label: f0, ms: f1 } => T68_Component { f0: Label__into_mir(f0), f1: f1 },
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Component__from_mir(it: mir::T68_Component) -> Component {
    match 0 {
        0 => Component { label: Label__from_mir(it.f0), ms: it.f1 },
        _ => rt::unreachable(),
    }
}

/// `boy_core::stats::Stats`. Only translated code makes one, so it has the invariant that Rattle proved.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Stats(mir::T39_Stats, core::marker::PhantomData<(*mut (),)>);

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Stats {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Stats {}

/// `boy_core::stats::Report`. It has no invariant, so any value will do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct Report {
    pub video_secs: u64,
    pub audio_secs: u64,
    pub emulation_secs: u64,
    pub wall_secs: u64,
}

// MIR and Rust use each other's addresses of one.
const _: () = {
    rt::check_layout::<Report>(32, const { rt::pick_layout(4, 8, 8) });
    assert!(core::mem::offset_of!(Report, video_secs) == 0);
    assert!(core::mem::offset_of!(Report, audio_secs) == 8);
    assert!(core::mem::offset_of!(Report, emulation_secs) == 16);
    assert!(core::mem::offset_of!(Report, wall_secs) == 24);
};

/// # Safety
/// Only MIR may have the result, which owns what this did.
#[inline]
unsafe fn Report__into_mir(it: Report) -> mir::T40_Report {
    match it {
        Report { video_secs: f0, audio_secs: f1, emulation_secs: f2, wall_secs: f3 } => T40_Report { f0: f0, f1: f1, f2: f2, f3: f3 },
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Report__from_mir(it: mir::T40_Report) -> Report {
    match 0 {
        0 => Report { video_secs: it.f0, audio_secs: it.f1, emulation_secs: it.f2, wall_secs: it.f3 },
        _ => rt::unreachable(),
    }
}

/// `boy_core::anarchy::Tally`. It has no invariant, so any value will do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct Tally {
    pub votes: u64,
    pub needed: u64,
}

// MIR and Rust use each other's addresses of one.
const _: () = {
    rt::check_layout::<Tally>(16, const { rt::pick_layout(4, 8, 8) });
    assert!(core::mem::offset_of!(Tally, votes) == 0);
    assert!(core::mem::offset_of!(Tally, needed) == 8);
};

/// # Safety
/// Only MIR may have the result, which owns what this did.
#[inline]
unsafe fn Tally__into_mir(it: Tally) -> mir::T41_Tally {
    match it {
        Tally { votes: f0, needed: f1 } => T41_Tally { f0: f0, f1: f1 },
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Tally__from_mir(it: mir::T41_Tally) -> Tally {
    match 0 {
        0 => Tally { votes: it.f0, needed: it.f1 },
        _ => rt::unreachable(),
    }
}

/// `boy_core::anarchy::Crowd`. Only translated code makes one, so it has the invariant that Rattle proved.
#[repr(transparent)]
pub struct Crowd(core::cell::UnsafeCell<mir::T44_Crowd>, core::marker::PhantomData<(*mut (),)>);

impl Drop for Crowd {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: Rattle proved the MIR for each value of the type, and Rust drops one at most once.
        unsafe { mir::f39_drop(self.0.get().cast()) }
    }
}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Send for Crowd {}

// SAFETY: Rattle's compiler found this of the type's fields, or its proof of the type's own impl covers it.
unsafe impl Sync for Crowd {}

// Its cell is only so that `&` allows what MIR does. Nothing in its MIR changes through a `&`, so a panic between calls
// leaves it whole.
impl core::panic::RefUnwindSafe for Crowd {}

/// `boy_core::anarchy::Player`. It has no invariant, so any value will do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Player {
    pub buttons: Buttons,
    pub elapsed: u128,
    pub encode: u128,
}

/// # Safety
/// Only MIR may have the result, which owns what this did.
#[inline]
unsafe fn Player__into_mir(it: Player) -> mir::T63_Player {
    match it {
        Player { buttons: f0, elapsed: f1, encode: f2 } => T63_Player { f0: Buttons__into_mir(f0), a1: [], f1: f1, a2: [], f2: f2 },
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Player__from_mir(it: mir::T63_Player) -> Player {
    match 0 {
        0 => Player { buttons: Buttons__from_mir(it.f0), elapsed: it.f1, encode: it.f2 },
        _ => rt::unreachable(),
    }
}

/// `boy_core::input::Buttons`. It has no invariant, so any value will do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Buttons {
    pub controller: u8,
    pub mask: u8,
    pub timestamps: Stages,
    pub echo: Option<Echo>,
}

/// # Safety
/// Only MIR may have the result, which owns what this did.
#[inline]
unsafe fn Buttons__into_mir(it: Buttons) -> mir::T21_Buttons {
    match it {
        Buttons { controller: f0, mask: f1, timestamps: f2, echo: f3 } => T21_Buttons { f0: f0, f1: f1, f2: Stages__into_mir(f2), f3: match f3 { None => T6_Option::v0(), Some(it) => T6_Option::v1(Echo__into_mir(it)) } },
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Buttons__from_mir(it: mir::T21_Buttons) -> Buttons {
    match 0 {
        0 => Buttons { controller: it.f0, mask: it.f1, timestamps: Stages__from_mir(it.f2), echo: { let it: T6_Option = it.f3; match rt::Enum::variant_of(&it) { 0 => None, _ => Some(Echo__from_mir(rt::field::<_, T7_Echo>(&it, 1, const { rt::pick_layout(4, 8, 8) }))) } } },
        _ => rt::unreachable(),
    }
}

/// `boy_core::status::Label`. It has no invariant, so any value will do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Label {
    Encode = 0,
    Received = 1,
    Decoded = 2,
    Rendered = 3,
    Input = 4,
}

// MIR and Rust use each other's addresses of one.
const _: () = {
    rt::check_layout::<Label>(1, 1);
    #[repr(C)]
    struct Label__v0(u8);
    #[repr(C)]
    struct Label__v1(u8);
    #[repr(C)]
    struct Label__v2(u8);
    #[repr(C)]
    struct Label__v3(u8);
    #[repr(C)]
    struct Label__v4(u8);
};

/// # Safety
/// Only MIR may have the result, which owns what this did.
#[inline]
unsafe fn Label__into_mir(it: Label) -> mir::T67_Label {
    match it {
        Label::Encode => T67_Label::v0(),
        Label::Received => T67_Label::v1(),
        Label::Decoded => T67_Label::v2(),
        Label::Rendered => T67_Label::v3(),
        Label::Input => T67_Label::v4(),
    }
}

/// # Safety
/// The value has to be MIR's, which may not use it again.
#[inline]
unsafe fn Label__from_mir(it: mir::T67_Label) -> Label {
    match rt::Enum::variant_of(&it) {
        0 => Label::Encode,
        1 => Label::Received,
        2 => Label::Decoded,
        3 => Label::Rendered,
        4 => Label::Input,
        _ => rt::unreachable(),
    }
}
