// Written by mir2rs. Don't edit it.
#![allow(clippy::all, dead_code, non_camel_case_types, non_snake_case, non_upper_case_globals, unsafe_op_in_unsafe_fn)]
#![allow(mismatched_lifetime_syntaxes, unreachable_code, unused_assignments, unused_braces, unused_comparisons, unused_imports, unused_labels, unused_mut, unused_parens, unused_unsafe, unused_variables)]
#![warn(clippy::incompatible_msrv)]
#![allow(clippy::undocumented_unsafe_blocks)]

use crate::{rt, simd};
use simd::BUILD as SET;

#[cfg(not(any(target_pointer_width = "32", target_pointer_width = "64")))]
compile_error!("mir2rs requires 32-bit or 64-bit pointers");
#[cfg(all(target_arch = "x86", not(target_feature = "sse2")))]
compile_error!("mir2rs requires SSE2 on 32-bit x86 to avoid x87 double rounding");

const _: () = {
    let align = align_of::<u64>();
    assert!(matches!((size_of::<usize>(), align), (4, 4 | 8) | (8, 8)), "unsupported mir2rs target layout");
    rt::check_layout::<u64>(8, align);
    rt::check_layout::<f64>(8, align);
};

/// `demos_lease::Time`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T0_Time {
    pub f0: u64,
    pub f1: u16,
}
const _: () = { rt::check_layout::<T0_Time>(const { rt::pick_layout(12, 16, 16) }, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T0_Time, f0) == 0); assert!(core::mem::offset_of!(T0_Time, f1) == 8); };

/// `demos_lease::LeaseCommand`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T5_LeaseCommand(rt::Blob<{ 1 }, { 1 }, false>);
const _: () = { rt::check_layout::<T5_LeaseCommand>(1, 1); };

impl T5_LeaseCommand {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 0, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 1, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v2() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 2, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v3() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 3, true);
        it
    }

}

impl rt::Enum for T5_LeaseCommand {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 0 => 0, 1 => 1, 2 => 2, 3 => 3, _ => rt::unreachable() }
    }
}

/// `demos_lease::Parked`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T4_Parked {
    pub f1: bool,
    pub f0: T5_LeaseCommand,
}
const _: () = { rt::check_layout::<T4_Parked>(2, 1); assert!(core::mem::offset_of!(T4_Parked, f1) == 0); assert!(core::mem::offset_of!(T4_Parked, f0) == 1); };

/// `demos_lease::Holder`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T3_Holder {
    pub f1: T0_Time,
    pub f2: T0_Time,
    pub f0: T4_Parked,
    pub f3: bool,
}
const _: () = { rt::check_layout::<T3_Holder>(const { rt::pick_layout(28, 40, 40) }, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T3_Holder, f1) == 0); assert!(core::mem::offset_of!(T3_Holder, f2) == const { rt::pick_layout(12, 16, 16) }); assert!(core::mem::offset_of!(T3_Holder, f0) == const { rt::pick_layout(24, 32, 32) }); assert!(core::mem::offset_of!(T3_Holder, f3) == const { rt::pick_layout(26, 34, 34) }); };

/// `core::option::Option<demos_lease::Holder>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T2_Option(rt::Blob<{ const { rt::pick_layout(4, 8, 8) } }, { const { rt::pick_layout(7, 5, 5) } }, false>);
const _: () = { rt::check_layout::<T2_Option>(const { rt::pick_layout(28, 40, 40) }, const { rt::pick_layout(4, 8, 8) }); };

impl T2_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { align_of::<u64>() == 4 } { rt::put_tag(start, 26, 1, 2, true); } else { rt::put_tag(start, 34, 1, 2, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T3_Holder) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T2_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { align_of::<u64>() == 4 } { match rt::tag(start, 26, 1, is_aligned) { 2 => 0, _ => 1 } } else { match rt::tag(start, 34, 1, is_aligned) { 2 => 0, _ => 1 } }
    }
}

/// `demos_lease::ExclusiveLease`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T1_ExclusiveLease {
    pub f0: T0_Time,
    pub f1: T0_Time,
    pub f2: T2_Option,
}
const _: () = { rt::check_layout::<T1_ExclusiveLease>(const { rt::pick_layout(52, 72, 72) }, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T1_ExclusiveLease, f0) == 0); assert!(core::mem::offset_of!(T1_ExclusiveLease, f1) == const { rt::pick_layout(12, 16, 16) }); assert!(core::mem::offset_of!(T1_ExclusiveLease, f2) == const { rt::pick_layout(24, 32, 32) }); };

/// `core::option::Option<demos_lease::Parked>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T7_Option(rt::TwoBytes);
const _: () = { rt::check_layout::<T7_Option>(2, 1); };

impl T7_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 2, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T4_Parked) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T7_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 2 => 0, _ => 1 }
    }
}

/// `demos_lease::Expiry`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T6_Expiry {
    pub f0: bool,
    pub f1: T7_Option,
}
const _: () = { rt::check_layout::<T6_Expiry>(3, 1); assert!(core::mem::offset_of!(T6_Expiry, f0) == 0); assert!(core::mem::offset_of!(T6_Expiry, f1) == 1); };

/// `demos_lease::MotionUpdate`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T9_MotionUpdate(rt::Blob<{ 1 }, { 1 }, false>);
const _: () = { rt::check_layout::<T9_MotionUpdate>(1, 1); };

impl T9_MotionUpdate {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 0, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 1, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v2() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 2, true);
        it
    }

}

impl rt::Enum for T9_MotionUpdate {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 0 => 0, 1 => 1, 2 => 2, _ => rt::unreachable() }
    }
}

/// `demos_lease::AcceptResult`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T8_AcceptResult {
    pub f1: T6_Expiry,
    pub f2: bool,
    pub f0: T9_MotionUpdate,
}
const _: () = { rt::check_layout::<T8_AcceptResult>(5, 1); assert!(core::mem::offset_of!(T8_AcceptResult, f1) == 0); assert!(core::mem::offset_of!(T8_AcceptResult, f2) == 3); assert!(core::mem::offset_of!(T8_AcceptResult, f0) == 4); };

/// `demos_lease::new`
pub unsafe fn f0_new(mut _0: T0_Time, mut _1: T0_Time) -> T1_ExclusiveLease {
    let mut _2: T1_ExclusiveLease;
    let mut _3: T0_Time;
    let mut _4: T0_Time;
    let mut _5: T2_Option;
    _3 = _0;
    _4 = _1;
    _5 = T2_Option::v0();
    _2 = T1_ExclusiveLease { f0: _3, f1: _4, f2: _5 };
    return _2;
}

/// `demos_lease::pilot`
pub unsafe fn f1_pilot(mut _0: T1_ExclusiveLease) -> bool {
    let mut _1: *mut u8;
    let mut _2: bool;
    let mut _3: *mut u8;
    {
        let mut storage = core::mem::MaybeUninit::<T1_ExclusiveLease>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T1_ExclusiveLease>().write(_0);
        _3 = _1.wrapping_add(const { rt::pick_layout(24, 32, 32) });
        _2 = f7_is_some(_3);
        return _2;
    }
    rt::unreachable()
}

/// `demos_lease::estopped`
pub unsafe fn f2_estopped(mut _0: T1_ExclusiveLease) -> bool {
    let mut _1: *mut u8;
    let mut _2: bool;
    let mut _3: *mut u8;
    let mut _4: T3_Holder;
    let mut _8: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T1_ExclusiveLease>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T1_ExclusiveLease>().write(_0);
        _8 = <T2_Option as rt::Enum>::variant(_1.wrapping_add(const { rt::pick_layout(24, 32, 32) }), true);
        match _8 as u32 {
            1 => {
                {
                    let mut storage = core::mem::MaybeUninit::<T3_Holder>::uninit();
                    _3 = (&raw mut storage).cast::<u8>();
                    _4 = _1.wrapping_add(const { rt::pick_layout(24, 32, 32) }).cast::<T3_Holder>().read();
                    _3.cast::<T3_Holder>().write(_4);
                    _8 = <T5_LeaseCommand as rt::Enum>::variant(_3.wrapping_add(const { rt::pick_layout(25, 33, 33) }), true);
                    match _8 as u32 {
                        1 => {
                            _2 = true;
                        }
                        _ => {
                            _2 = false;
                        }
                    }
                }
            }
            0 => {
                _2 = false;
            }
            _ => {
                rt::unreachable();
            }
        }
        return _2;
    }
    rt::unreachable()
}

/// `demos_lease::expire`
pub unsafe fn f3_expire(mut _0: *mut u8, mut _1: T0_Time) -> T6_Expiry {
    let mut _2: T6_Expiry;
    let mut _3: T3_Holder;
    let mut _4: bool;
    let mut _5: T0_Time;
    let mut _6: T0_Time;
    let mut _7: T0_Time;
    let mut _8: bool;
    let mut _9: T0_Time;
    let mut _10: T0_Time;
    let mut _11: T0_Time;
    let mut _12: T7_Option;
    let mut _13: T2_Option;
    let mut _14: bool;
    let mut _15: bool;
    let mut _16: T4_Parked;
    let mut _17: T6_Expiry;
    let mut _18: T7_Option;
    let mut _22: u32;
    'b0: {
        'b1: {
            _22 = <T2_Option as rt::Enum>::variant(_0.wrapping_add(const { rt::pick_layout(24, 32, 32) }), true);
            match _22 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _3 = _0.wrapping_add(const { rt::pick_layout(24, 32, 32) }).cast::<T3_Holder>().read();
            _5 = _1;
            _6 = _3.f2;
            _7 = _0.wrapping_add(const { rt::pick_layout(12, 16, 16) }).cast::<T0_Time>().read();
            _4 = f8_due(_5, _6, _7);
            'b2: {
                'b3: {
                    'b4: {
                        'b5: {
                            if _4 {
                            } else {
                                break 'b5;
                            }
                            break 'b4;
                        }
                        _9 = _1;
                        _10 = _3.f1;
                        _11 = _0.cast::<T0_Time>().read();
                        _8 = f8_due(_9, _10, _11);
                        if _8 {
                        } else {
                            break 'b3;
                        }
                    }
                    _13 = T2_Option::v0();
                    _0.wrapping_add(const { rt::pick_layout(24, 32, 32) }).cast::<T2_Option>().write(_13);
                    'b6: {
                        'b7: {
                            if _4 {
                            } else {
                                break 'b7;
                            }
                            _15 = _3.f3;
                            _14 = !_15;
                            if _14 {
                            } else {
                                break 'b7;
                            }
                            _16 = _3.f0;
                            _12 = T7_Option::v1(_16);
                            break 'b6;
                        }
                        _12 = T7_Option::v0();
                    }
                    _17 = T6_Expiry { f0: true, f1: _12 };
                    return _17;
                }
            }
            break 'b0;
        }
    }
    _18 = T7_Option::v0();
    _2 = T6_Expiry { f0: false, f1: _18 };
    return _2;
}

/// `demos_lease::release`
pub unsafe fn f4_release(mut _0: *mut u8, mut _1: bool) -> bool {
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: *mut u8;
    let mut _5: T2_Option;
    'b0: {
        'b1: {
            if _1 {
            } else {
                break 'b1;
            }
            _4 = _0.wrapping_add(const { rt::pick_layout(24, 32, 32) });
            _3 = f7_is_some(_4);
            if _3 {
            } else {
                break 'b1;
            }
            _5 = T2_Option::v0();
            _0.wrapping_add(const { rt::pick_layout(24, 32, 32) }).cast::<T2_Option>().write(_5);
            return true;
        }
    }
    _2 = false;
    return _2;
}

/// `demos_lease::left`
pub unsafe fn f5_left(mut _0: *mut u8, mut _1: bool, mut _2: bool) -> bool {
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: bool;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: T3_Holder;
    let mut _9: T2_Option;
    let mut _10: T3_Holder;
    let mut _14: u32;
    _4 = !_2;
    if _4 {
        _6 = _0;
        _5 = f4_release(_6, _1);
        return _5;
    }
    if _1 {
        'b0: {
            'b1: {
                {
                    let mut storage = core::mem::MaybeUninit::<T3_Holder>::uninit();
                    _7 = (&raw mut storage).cast::<u8>();
                    _14 = <T2_Option as rt::Enum>::variant(_0.wrapping_add(const { rt::pick_layout(24, 32, 32) }), true);
                    match _14 as u32 {
                        1 => {
                        }
                        _ => {
                            break 'b1;
                        }
                    }
                    _8 = _0.wrapping_add(const { rt::pick_layout(24, 32, 32) }).cast::<T3_Holder>().read();
                    _7.cast::<T3_Holder>().write(_8);
                    _7.wrapping_add(const { rt::pick_layout(26, 34, 34) }).cast::<bool>().write(true);
                    _10 = _7.cast::<T3_Holder>().read();
                    _9 = T2_Option::v1(_10);
                    _0.wrapping_add(const { rt::pick_layout(24, 32, 32) }).cast::<T2_Option>().write(_9);
                }
                break 'b0;
            }
        }
    }
    _3 = false;
    return _3;
}

/// `demos_lease::accept`
pub unsafe fn f6_accept(mut _0: *mut u8, mut _1: bool, mut _2: T7_Option, mut _3: T5_LeaseCommand, mut _4: bool, mut _5: T0_Time) -> T8_AcceptResult {
    let mut _6: T8_AcceptResult;
    let mut _7: T6_Expiry;
    let mut _8: T7_Option;
    let mut _9: T2_Option;
    let mut _10: bool;
    let mut _11: *mut u8;
    let mut _12: bool;
    let mut _13: *mut u8;
    let mut _14: T6_Expiry;
    let mut _15: T9_MotionUpdate;
    _11 = _0;
    _7 = f3_expire(_11, _5);
    'b0: {
        'b1: {
            if _1 {
            } else {
                break 'b1;
            }
            _12 = _7.f0;
            if _12 {
            } else {
                break 'b1;
            }
            _8 = _7.f1;
            break 'b0;
        }
        _8 = _2;
    }
    _9 = _0.wrapping_add(const { rt::pick_layout(24, 32, 32) }).cast::<T2_Option>().read();
    _13 = _0;
    _10 = f9_apply(_13, _1, _8, _3, _4, _5);
    _14 = _7;
    _15 = f10_update(_9, _1, _3, _4, _10);
    _6 = T8_AcceptResult { f0: _15, f1: _14, f2: _10 };
    return _6;
}

/// `core::option::impl-Option-T::is_some<demos_lease::Holder>`
#[inline]
pub unsafe fn f7_is_some(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _5: u32;
    _5 = <T2_Option as rt::Enum>::variant(_0, true);
    match _5 as u32 {
        1 => {
            _1 = true;
        }
        0 => {
            _1 = false;
        }
        _ => {
            rt::unreachable();
        }
    }
    return _1;
}

/// `demos_lease::due`
pub unsafe fn f8_due(mut _0: T0_Time, mut _1: T0_Time, mut _2: T0_Time) -> bool {
    let mut _3: bool;
    let mut _4: u128;
    let mut _5: u128;
    let mut _6: u128;
    let mut _7: u128;
    _5 = f11_nanos(_0);
    _6 = f11_nanos(_1);
    _4 = f12_saturating_sub(_5, _6);
    _7 = f11_nanos(_2);
    _3 = _4 >= _7;
    return _3;
}

/// `demos_lease::apply`
pub unsafe fn f9_apply(mut _0: *mut u8, mut _1: bool, mut _2: T7_Option, mut _3: T5_LeaseCommand, mut _4: bool, mut _5: T0_Time) -> bool {
    let mut _6: bool;
    let mut _7: *mut u8;
    let mut _8: T3_Holder;
    let mut _9: bool;
    let mut _10: T0_Time;
    let mut _11: bool;
    let mut _12: bool;
    let mut _13: T2_Option;
    let mut _14: T3_Holder;
    let mut _15: bool;
    let mut _16: bool;
    let mut _17: T5_LeaseCommand;
    let mut _18: T0_Time;
    let mut _19: T5_LeaseCommand;
    let mut _20: bool;
    let mut _21: bool;
    let mut _22: T2_Option;
    let mut _23: T3_Holder;
    let mut _24: bool;
    let mut _25: T2_Option;
    let mut _26: T3_Holder;
    let mut _27: T4_Parked;
    let mut _31: u32;
    'b0: {
        'b1: {
            {
                let mut storage = core::mem::MaybeUninit::<T3_Holder>::uninit();
                _7 = (&raw mut storage).cast::<u8>();
                _31 = <T2_Option as rt::Enum>::variant(_0.wrapping_add(const { rt::pick_layout(24, 32, 32) }), true);
                match _31 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b1;
                    }
                }
                _8 = _0.wrapping_add(const { rt::pick_layout(24, 32, 32) }).cast::<T3_Holder>().read();
                _7.cast::<T3_Holder>().write(_8);
                _9 = !_1;
                if _9 {
                    return false;
                }
                _10 = _5;
                _7.cast::<T0_Time>().write(_10);
                _7.wrapping_add(const { rt::pick_layout(26, 34, 34) }).cast::<bool>().write(false);
                'b2: {
                    'b3: {
                        _31 = <T5_LeaseCommand as rt::Enum>::variant(_7.wrapping_add(const { rt::pick_layout(25, 33, 33) }), true);
                        match _31 as u32 {
                            1 => {
                                _11 = true;
                            }
                            _ => {
                                _11 = false;
                            }
                        }
                        if _11 {
                        } else {
                            break 'b3;
                        }
                        _31 = rt::Enum::variant_of(&_3);
                        match _31 as u32 {
                            0 => {
                                _12 = true;
                            }
                            _ => {
                                _12 = false;
                            }
                        }
                        if _12 {
                        } else {
                            break 'b3;
                        }
                        _7.wrapping_add(const { rt::pick_layout(24, 32, 32) }).cast::<bool>().write(true);
                        _14 = _7.cast::<T3_Holder>().read();
                        _13 = T2_Option::v1(_14);
                        _0.wrapping_add(const { rt::pick_layout(24, 32, 32) }).cast::<T2_Option>().write(_13);
                        return false;
                    }
                }
                _17 = _7.wrapping_add(const { rt::pick_layout(25, 33, 33) }).cast::<T5_LeaseCommand>().read();
                _16 = f13_repeats(_17, _3, _4);
                _15 = !_16;
                if _15 {
                    _18 = _5;
                    _7.wrapping_add(const { rt::pick_layout(12, 16, 16) }).cast::<T0_Time>().write(_18);
                }
                _19 = _3;
                _7.wrapping_add(const { rt::pick_layout(25, 33, 33) }).cast::<T5_LeaseCommand>().write(_19);
                _31 = rt::Enum::variant_of(&_3);
                match _31 as u32 {
                    1 => {
                        _21 = true;
                    }
                    _ => {
                        _21 = false;
                    }
                }
                _20 = !_21;
                if _20 {
                    _7.wrapping_add(const { rt::pick_layout(24, 32, 32) }).cast::<bool>().write(false);
                }
                _23 = _7.cast::<T3_Holder>().read();
                _22 = T2_Option::v1(_23);
                _0.wrapping_add(const { rt::pick_layout(24, 32, 32) }).cast::<T2_Option>().write(_22);
            }
            break 'b0;
        }
        _24 = f14_blocked(_2, _3, _4);
        if _24 {
            return false;
        }
        _27 = T4_Parked { f0: _3, f1: false };
        _26 = T3_Holder { f0: _27, f1: _5, f2: _5, f3: false };
        _25 = T2_Option::v1(_26);
        _0.wrapping_add(const { rt::pick_layout(24, 32, 32) }).cast::<T2_Option>().write(_25);
    }
    _6 = true;
    return _6;
}

/// `demos_lease::update`
pub unsafe fn f10_update(mut _0: T2_Option, mut _1: bool, mut _2: T5_LeaseCommand, mut _3: bool, mut _4: bool) -> T9_MotionUpdate {
    let mut _5: *mut u8;
    let mut _6: T9_MotionUpdate;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: bool;
    let mut _10: *mut u8;
    let mut _11: T9_MotionUpdate;
    let mut _12: T9_MotionUpdate;
    let mut _13: *mut u8;
    let mut _14: T3_Holder;
    let mut _15: bool;
    let mut _16: T5_LeaseCommand;
    let mut _17: T9_MotionUpdate;
    let mut _18: bool;
    let mut _22: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T2_Option>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _5.cast::<T2_Option>().write(_0);
        _7 = !_4;
        if _7 {
            'b0: {
                'b1: {
                    if _1 {
                    } else {
                        break 'b1;
                    }
                    _10 = _5;
                    _8 = f7_is_some(_10);
                    if _8 {
                    } else {
                        break 'b1;
                    }
                    _22 = rt::Enum::variant_of(&_2);
                    match _22 as u32 {
                        0 => {
                            _9 = true;
                        }
                        _ => {
                            _9 = false;
                        }
                    }
                    if _9 {
                    } else {
                        break 'b1;
                    }
                    _11 = T9_MotionUpdate::v2();
                    return _11;
                }
            }
            _12 = T9_MotionUpdate::v0();
            return _12;
        }
        'b2: {
            'b3: {
                {
                    let mut storage = core::mem::MaybeUninit::<T3_Holder>::uninit();
                    _13 = (&raw mut storage).cast::<u8>();
                    _22 = <T2_Option as rt::Enum>::variant(_5, true);
                    match _22 as u32 {
                        1 => {
                        }
                        _ => {
                            break 'b3;
                        }
                    }
                    _14 = _5.cast::<T3_Holder>().read();
                    _13.cast::<T3_Holder>().write(_14);
                    _16 = _13.wrapping_add(const { rt::pick_layout(25, 33, 33) }).cast::<T5_LeaseCommand>().read();
                    _15 = f13_repeats(_16, _2, _3);
                    if _15 {
                        _17 = T9_MotionUpdate::v0();
                        return _17;
                    }
                }
                break 'b2;
            }
        }
        _22 = rt::Enum::variant_of(&_2);
        match _22 as u32 {
            0 => {
                _18 = true;
            }
            _ => {
                _18 = false;
            }
        }
        if _18 {
            _6 = T9_MotionUpdate::v2();
        } else {
            _6 = T9_MotionUpdate::v1();
        }
        return _6;
    }
    rt::unreachable()
}

/// `demos_lease::nanos`
pub unsafe fn f11_nanos(mut _0: T0_Time) -> u128 {
    let mut _1: u128;
    let mut _2: u128;
    let mut _3: u128;
    let mut _4: u128;
    let mut _5: u64;
    let mut _6: u16;
    _5 = _0.f0;
    _3 = _5 as u128;
    _2 = rt::Int::mul(_3, 1000u128);
    _6 = _0.f1;
    _4 = _6 as u128;
    _1 = rt::Int::add(_2, _4);
    return _1;
}

/// `core::num::unsigned::arithmetic::impl-u128::saturating_sub`
#[inline]
pub unsafe fn f12_saturating_sub(mut _0: u128, mut _1: u128) -> u128 {
    let mut _2: u128;
    let mut _3: bool;
    _3 = _0 < _1;
    if _3 {
        _2 = 0u128;
    } else {
        _2 = rt::Int::sub(_0, _1);
    }
    return _2;
}

/// `demos_lease::repeats`
pub unsafe fn f13_repeats(mut _0: T5_LeaseCommand, mut _1: T5_LeaseCommand, mut _2: bool) -> bool {
    let mut _3: bool;
    let mut _4: bool;
    let mut _8: u32;
    _8 = rt::Enum::variant_of(&_0);
    match _8 as u32 {
        0 => {
            'b0: {
                'b1: {
                    _8 = rt::Enum::variant_of(&_1);
                    match _8 as u32 {
                        0 => {
                            _4 = true;
                        }
                        _ => {
                            _4 = false;
                        }
                    }
                    if _4 {
                    } else {
                        break 'b1;
                    }
                    if _2 {
                    } else {
                        break 'b1;
                    }
                    _3 = true;
                    break 'b0;
                }
                _3 = false;
            }
        }
        1 => {
            _8 = rt::Enum::variant_of(&_1);
            match _8 as u32 {
                1 => {
                    _3 = true;
                }
                _ => {
                    _3 = false;
                }
            }
        }
        2 => {
            _8 = rt::Enum::variant_of(&_1);
            match _8 as u32 {
                2 => {
                    _3 = true;
                }
                _ => {
                    _3 = false;
                }
            }
        }
        3 => {
            _8 = rt::Enum::variant_of(&_1);
            match _8 as u32 {
                3 => {
                    _3 = true;
                }
                _ => {
                    _3 = false;
                }
            }
        }
        _ => {
            rt::unreachable();
        }
    }
    return _3;
}

/// `demos_lease::blocked`
pub unsafe fn f14_blocked(mut _0: T7_Option, mut _1: T5_LeaseCommand, mut _2: bool) -> bool {
    let mut _3: bool;
    let mut _4: T4_Parked;
    let mut _5: bool;
    let mut _6: bool;
    let mut _7: bool;
    let mut _8: T5_LeaseCommand;
    let mut _12: u32;
    _12 = rt::Enum::variant_of(&_0);
    match _12 as u32 {
        1 => {
            _4 = rt::field::<_, T4_Parked>(&_0, 1, 0);
            'b0: {
                'b1: {
                    'b2: {
                        'b3: {
                            _8 = _4.f0;
                            _5 = f13_repeats(_8, _1, _2);
                            if _5 {
                            } else {
                                break 'b3;
                            }
                            break 'b2;
                        }
                        _12 = rt::Enum::variant_of(&_1);
                        match _12 as u32 {
                            0 => {
                                _6 = true;
                            }
                            _ => {
                                _6 = false;
                            }
                        }
                        if _6 {
                        } else {
                            break 'b1;
                        }
                        _7 = _4.f1;
                        if _7 {
                        } else {
                            break 'b1;
                        }
                        if _2 {
                        } else {
                            break 'b1;
                        }
                    }
                    _3 = true;
                    break 'b0;
                }
                _3 = false;
            }
        }
        0 => {
            _3 = false;
        }
        _ => {
            rt::unreachable();
        }
    }
    return _3;
}

