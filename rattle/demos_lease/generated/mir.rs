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

/// `demos_lease::LeaseCommand`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T4_LeaseCommand(rt::Blob<{ 1 }, { 1 }, false>);
const _: () = { rt::check_layout::<T4_LeaseCommand>(1, 1); };

impl T4_LeaseCommand {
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

impl rt::Enum for T4_LeaseCommand {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 0 => 0, 1 => 1, 2 => 2, 3 => 3, _ => rt::unreachable() }
    }
}

/// `demos_lease::Parked`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T3_Parked {
    pub f1: bool,
    pub f0: T4_LeaseCommand,
}
const _: () = { rt::check_layout::<T3_Parked>(2, 1); assert!(core::mem::offset_of!(T3_Parked, f1) == 0); assert!(core::mem::offset_of!(T3_Parked, f0) == 1); };

/// `demos_lease::Holder`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T2_Holder {
    pub a1: [rt::Aligned16<()>; 0],
    pub f1: u128,
    pub a2: [rt::Aligned16<()>; 0],
    pub f2: u128,
    pub f0: T3_Parked,
    pub f3: bool,
}
const _: () = { rt::check_layout::<T2_Holder>(48, 16); assert!(core::mem::offset_of!(T2_Holder, f1) == 0); assert!(core::mem::offset_of!(T2_Holder, f2) == 16); assert!(core::mem::offset_of!(T2_Holder, f0) == 32); assert!(core::mem::offset_of!(T2_Holder, f3) == 34); };

/// `core::option::Option<demos_lease::Holder>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T1_Option(rt::Blob<{ 16 }, { 3 }, false>);
const _: () = { rt::check_layout::<T1_Option>(48, 16); };

impl T1_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 34, 1, 2, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T2_Holder) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T1_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 34, 1, is_aligned) { 2 => 0, _ => 1 }
    }
}

/// `demos_lease::ExclusiveLease`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T0_ExclusiveLease {
    pub a0: [rt::Aligned16<()>; 0],
    pub f0: u128,
    pub a1: [rt::Aligned16<()>; 0],
    pub f1: u128,
    pub f2: T1_Option,
}
const _: () = { rt::check_layout::<T0_ExclusiveLease>(80, 16); assert!(core::mem::offset_of!(T0_ExclusiveLease, f0) == 0); assert!(core::mem::offset_of!(T0_ExclusiveLease, f1) == 16); assert!(core::mem::offset_of!(T0_ExclusiveLease, f2) == 32); };

/// `core::option::Option<demos_lease::Parked>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T6_Option(rt::TwoBytes);
const _: () = { rt::check_layout::<T6_Option>(2, 1); };

impl T6_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 2, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T3_Parked) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T6_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 2 => 0, _ => 1 }
    }
}

/// `demos_lease::Expiry`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T5_Expiry {
    pub f0: bool,
    pub f1: T6_Option,
}
const _: () = { rt::check_layout::<T5_Expiry>(3, 1); assert!(core::mem::offset_of!(T5_Expiry, f0) == 0); assert!(core::mem::offset_of!(T5_Expiry, f1) == 1); };

/// `demos_lease::MotionUpdate`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T8_MotionUpdate(rt::Blob<{ 1 }, { 1 }, false>);
const _: () = { rt::check_layout::<T8_MotionUpdate>(1, 1); };

impl T8_MotionUpdate {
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

impl rt::Enum for T8_MotionUpdate {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 0 => 0, 1 => 1, 2 => 2, _ => rt::unreachable() }
    }
}

/// `demos_lease::AcceptResult`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T7_AcceptResult {
    pub f1: T5_Expiry,
    pub f2: bool,
    pub f0: T8_MotionUpdate,
}
const _: () = { rt::check_layout::<T7_AcceptResult>(5, 1); assert!(core::mem::offset_of!(T7_AcceptResult, f1) == 0); assert!(core::mem::offset_of!(T7_AcceptResult, f2) == 3); assert!(core::mem::offset_of!(T7_AcceptResult, f0) == 4); };

/// `core::slice::RefSlice<u8>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T9_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T9_RefSlice>(const { rt::pick(8, 16) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T9_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T9_RefSlice, f1) == const { rt::pick(4, 8) }); };

/// `core::slice::iter::Iter<u8>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T10_Iter {
    pub f0: T9_RefSlice,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T10_Iter>(const { rt::pick(12, 24) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T10_Iter, f0) == 0); assert!(core::mem::offset_of!(T10_Iter, f1) == const { rt::pick(8, 16) }); };

/// `core::option::Option<non_null>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T11_Option(rt::Blob<{ const { rt::pick(4, 8) } }, { 1 }, true>);
const _: () = { rt::check_layout::<T11_Option>(const { rt::pick(4, 8) }, const { rt::pick(4, 8) }); };

impl T11_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { size_of::<usize>() == 4 } { rt::put_tag(start, 0, 4, 0, true); } else { rt::put_tag(start, 0, 8, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: *mut u8) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T11_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, _ => 1 } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, _ => 1 } }
    }
}

/// `demos_lease::new`
pub unsafe fn f0_new(mut _0: u128, mut _1: u128) -> T0_ExclusiveLease {
    let mut _2: T0_ExclusiveLease;
    let mut _3: T1_Option;
    _3 = T1_Option::v0();
    _2 = T0_ExclusiveLease { a0: [], f0: _0, a1: [], f1: _1, f2: _3 };
    return _2;
}

/// `demos_lease::pilot`
pub unsafe fn f1_pilot(mut _0: T0_ExclusiveLease) -> bool {
    let mut _1: *mut u8;
    let mut _2: bool;
    let mut _3: *mut u8;
    {
        let mut storage = core::mem::MaybeUninit::<T0_ExclusiveLease>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T0_ExclusiveLease>().write(_0);
        _3 = _1.wrapping_add(32);
        _2 = f7_is_some(_3);
        return _2;
    }
    rt::unreachable()
}

/// `demos_lease::estopped`
pub unsafe fn f2_estopped(mut _0: T0_ExclusiveLease) -> bool {
    let mut _1: *mut u8;
    let mut _2: bool;
    let mut _3: *mut u8;
    let mut _4: T2_Holder;
    let mut _8: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T0_ExclusiveLease>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T0_ExclusiveLease>().write(_0);
        _8 = <T1_Option as rt::Enum>::variant(_1.wrapping_add(32), true);
        match _8 as u32 {
            1 => {
                {
                    let mut storage = core::mem::MaybeUninit::<T2_Holder>::uninit();
                    _3 = (&raw mut storage).cast::<u8>();
                    _4 = _1.wrapping_add(32).cast::<T2_Holder>().read();
                    _3.cast::<T2_Holder>().write(_4);
                    _8 = <T4_LeaseCommand as rt::Enum>::variant(_3.wrapping_add(33), true);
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
pub unsafe fn f3_expire(mut _0: *mut u8, mut _1: u128) -> T5_Expiry {
    let mut _2: T5_Expiry;
    let mut _3: T2_Holder;
    let mut _4: bool;
    let mut _5: u128;
    let mut _6: u128;
    let mut _7: bool;
    let mut _8: u128;
    let mut _9: u128;
    let mut _10: T6_Option;
    let mut _11: T1_Option;
    let mut _12: bool;
    let mut _13: bool;
    let mut _14: T3_Parked;
    let mut _15: T5_Expiry;
    let mut _16: T6_Option;
    let mut _20: u32;
    'b0: {
        'b1: {
            _20 = <T1_Option as rt::Enum>::variant(_0.wrapping_add(32), true);
            match _20 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _3 = _0.wrapping_add(32).cast::<T2_Holder>().read();
            _5 = _3.f2;
            _6 = _0.wrapping_add(16).cast::<u128>().read();
            _4 = f8_due(_1, _5, _6);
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
                        _8 = _3.f1;
                        _9 = _0.cast::<u128>().read();
                        _7 = f8_due(_1, _8, _9);
                        if _7 {
                        } else {
                            break 'b3;
                        }
                    }
                    _11 = T1_Option::v0();
                    _0.wrapping_add(32).cast::<T1_Option>().write(_11);
                    'b6: {
                        'b7: {
                            if _4 {
                            } else {
                                break 'b7;
                            }
                            _13 = _3.f3;
                            _12 = !_13;
                            if _12 {
                            } else {
                                break 'b7;
                            }
                            _14 = _3.f0;
                            _10 = T6_Option::v1(_14);
                            break 'b6;
                        }
                        _10 = T6_Option::v0();
                    }
                    _15 = T5_Expiry { f0: true, f1: _10 };
                    return _15;
                }
            }
            break 'b0;
        }
    }
    _16 = T6_Option::v0();
    _2 = T5_Expiry { f0: false, f1: _16 };
    return _2;
}

/// `demos_lease::left`
pub unsafe fn f4_left(mut _0: *mut u8, mut _1: bool, mut _2: bool) -> bool {
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: bool;
    let mut _6: *mut u8;
    let mut _7: T1_Option;
    let mut _8: *mut u8;
    let mut _9: T2_Holder;
    let mut _10: T1_Option;
    let mut _11: T2_Holder;
    let mut _15: u32;
    _4 = !_2;
    if _4 {
        'b0: {
            'b1: {
                if _1 {
                } else {
                    break 'b1;
                }
                _6 = _0.wrapping_add(32);
                _5 = f7_is_some(_6);
                if _5 {
                } else {
                    break 'b1;
                }
                _7 = T1_Option::v0();
                _0.wrapping_add(32).cast::<T1_Option>().write(_7);
                return true;
            }
        }
        return false;
    }
    if _1 {
        'b2: {
            'b3: {
                {
                    let mut storage = core::mem::MaybeUninit::<T2_Holder>::uninit();
                    _8 = (&raw mut storage).cast::<u8>();
                    _15 = <T1_Option as rt::Enum>::variant(_0.wrapping_add(32), true);
                    match _15 as u32 {
                        1 => {
                        }
                        _ => {
                            break 'b3;
                        }
                    }
                    _9 = _0.wrapping_add(32).cast::<T2_Holder>().read();
                    _8.cast::<T2_Holder>().write(_9);
                    _8.wrapping_add(34).cast::<bool>().write(true);
                    _11 = _8.cast::<T2_Holder>().read();
                    _10 = T1_Option::v1(_11);
                    _0.wrapping_add(32).cast::<T1_Option>().write(_10);
                }
                break 'b2;
            }
        }
    }
    _3 = false;
    return _3;
}

/// `demos_lease::accept`
pub unsafe fn f5_accept(mut _0: *mut u8, mut _1: bool, mut _2: T6_Option, mut _3: T4_LeaseCommand, mut _4: bool, mut _5: u128) -> T7_AcceptResult {
    let mut _6: T7_AcceptResult;
    let mut _7: T5_Expiry;
    let mut _8: T6_Option;
    let mut _9: T1_Option;
    let mut _10: bool;
    let mut _11: *mut u8;
    let mut _12: bool;
    let mut _13: *mut u8;
    let mut _14: T5_Expiry;
    let mut _15: T8_MotionUpdate;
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
    _9 = _0.wrapping_add(32).cast::<T1_Option>().read();
    _13 = _0;
    _10 = f9_apply(_13, _1, _8, _3, _4, _5);
    _14 = _7;
    _15 = f10_update(_9, _1, _3, _4, _10);
    _6 = T7_AcceptResult { f0: _15, f1: _14, f2: _10 };
    return _6;
}

/// `demos_lease::cases::lease_cases`
pub unsafe fn f6_lease_cases(mut _0: T9_RefSlice) -> u64 {
    let mut _1: u64;
    let mut _2: *mut u8;
    let mut _3: T6_Option;
    let mut _4: u128;
    let mut _5: u64;
    let mut _6: T0_ExclusiveLease;
    let mut _7: T10_Iter;
    let mut _8: *mut u8;
    let mut _9: T11_Option;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: u8;
    let mut _13: u8;
    let mut _14: u128;
    let mut _15: u128;
    let mut _16: u128;
    let mut _17: u8;
    let mut _18: bool;
    let mut _19: bool;
    let mut _20: bool;
    let mut _21: T4_LeaseCommand;
    let mut _22: *mut u8;
    let mut _23: u8;
    let mut _24: u8;
    let mut _25: u8;
    let mut _26: *mut u8;
    let mut _27: T7_AcceptResult;
    let mut _28: bool;
    let mut _29: T3_Parked;
    let mut _30: T6_Option;
    let mut _31: bool;
    let mut _32: bool;
    let mut _33: T6_Option;
    let mut _34: u64;
    let mut _35: u64;
    let mut _36: u64;
    let mut _37: bool;
    let mut _38: u64;
    let mut _39: u64;
    let mut _40: u64;
    let mut _41: bool;
    let mut _42: u64;
    let mut _43: u64;
    let mut _44: u64;
    let mut _45: T8_MotionUpdate;
    let mut _46: u64;
    let mut _47: u64;
    let mut _48: T6_Option;
    let mut _49: bool;
    let mut _50: *mut u8;
    let mut _51: *mut u8;
    let mut _52: T5_Expiry;
    let mut _53: T3_Parked;
    let mut _54: T6_Option;
    let mut _55: u64;
    let mut _56: u64;
    let mut _57: u64;
    let mut _58: bool;
    let mut _59: u64;
    let mut _60: u64;
    let mut _61: T6_Option;
    let mut _62: bool;
    let mut _63: bool;
    let mut _64: bool;
    let mut _65: u8;
    let mut _66: u8;
    let mut _67: bool;
    let mut _68: *mut u8;
    let mut _69: T6_Option;
    let mut _70: u64;
    let mut _71: u64;
    let mut _72: bool;
    let mut _73: u128;
    let mut _74: u128;
    let mut _75: u8;
    let mut _76: u8;
    let mut _77: u8;
    let mut _78: u8;
    let mut _79: T0_ExclusiveLease;
    let mut _80: T6_Option;
    let mut _81: u64;
    let mut _82: u64;
    let mut _83: u64;
    let mut _84: u64;
    let mut _85: T4_LeaseCommand;
    let mut _86: bool;
    let mut _87: T7_AcceptResult;
    let mut _88: u8;
    let mut _89: u8;
    let mut _90: *mut u8;
    let mut _91: u64;
    let mut _92: u64;
    let mut _93: u64;
    let mut _94: bool;
    let mut _95: u64;
    let mut _96: u64;
    let mut _97: u64;
    let mut _98: T8_MotionUpdate;
    let mut _99: u64;
    let mut _100: u64;
    let mut _101: u64;
    let mut _102: bool;
    let mut _103: T0_ExclusiveLease;
    let mut _104: u64;
    let mut _105: u64;
    let mut _106: u64;
    let mut _107: bool;
    let mut _108: T0_ExclusiveLease;
    let mut _109: *mut u8;
    let mut _112: u32;
    let mut _113: ();
    {
        let mut storage = core::mem::MaybeUninit::<T0_ExclusiveLease>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _6 = f0_new(1000000000u128, 30000000000u128);
        _2.cast::<T0_ExclusiveLease>().write(_6);
        _3 = T6_Option::v0();
        _4 = 0u128;
        _5 = 14695981039346656037u64;
        _7 = f11_into_iter(_0);
        'b0: {
            'b1: {
                {
                    let mut storage = core::mem::MaybeUninit::<T10_Iter>::uninit();
                    _8 = (&raw mut storage).cast::<u8>();
                    _8.cast::<T10_Iter>().write(_7);
                    'b2: {
                        'l3: loop {
                            _10 = _8;
                            _9 = f12_next(_10);
                            _112 = rt::Enum::variant_of(&_9);
                            match _112 as u32 {
                                1 => {
                                    _11 = rt::field::<_, *mut u8>(&_9, 1, 0);
                                    _12 = _11.read();
                                    _15 = _4;
                                    _17 = rt::Int::shr(_12, 5i32 as u64);
                                    _16 = f13_step_ns(_17);
                                    _14 = f14_saturating_add(_15, _16);
                                    _4 = _14;
                                    _13 = _12 & 31u8;
                                    _18 = _13 < 16u8;
                                    if _18 {
                                        {
                                            let mut storage = core::mem::MaybeUninit::<T7_AcceptResult>::uninit();
                                            _22 = (&raw mut storage).cast::<u8>();
                                            _23 = _13 & 1u8;
                                            _19 = _23 != 0u8;
                                            _24 = _13 & 2u8;
                                            _20 = _24 != 0u8;
                                            _25 = rt::Int::shr(_13, 2i32 as u64);
                                            _21 = f15_command_from(_25);
                                            _26 = _2;
                                            _27 = f5_accept(_26, _19, _3, _21, _20, _4);
                                            _22.cast::<T7_AcceptResult>().write(_27);
                                            _28 = _22.cast::<bool>().read();
                                            if _28 {
                                                'b4: {
                                                    'b5: {
                                                        _112 = <T6_Option as rt::Enum>::variant(_22.wrapping_add(1), true);
                                                        match _112 as u32 {
                                                            1 => {
                                                            }
                                                            _ => {
                                                                break 'b5;
                                                            }
                                                        }
                                                        _29 = _22.wrapping_add(1).cast::<T3_Parked>().read();
                                                        _30 = T6_Option::v1(_29);
                                                        _3 = _30;
                                                        break 'b4;
                                                    }
                                                }
                                            }
                                            'b6: {
                                                'b7: {
                                                    _31 = _22.wrapping_add(3).cast::<bool>().read();
                                                    if _31 {
                                                    } else {
                                                        break 'b7;
                                                    }
                                                    _32 = !_19;
                                                    if _32 {
                                                    } else {
                                                        break 'b7;
                                                    }
                                                    _33 = T6_Option::v0();
                                                    _3 = _33;
                                                    break 'b6;
                                                }
                                            }
                                            _35 = _5;
                                            _37 = _22.wrapping_add(3).cast::<bool>().read();
                                            if _37 {
                                                _36 = 1u64;
                                            } else {
                                                _36 = 0u64;
                                            }
                                            _34 = f16_fold(_35, _36);
                                            _5 = _34;
                                            _39 = _5;
                                            _41 = _22.cast::<bool>().read();
                                            if _41 {
                                                _40 = 1u64;
                                            } else {
                                                _40 = 0u64;
                                            }
                                            _38 = f16_fold(_39, _40);
                                            _5 = _38;
                                            _43 = _5;
                                            _45 = _22.wrapping_add(4).cast::<T8_MotionUpdate>().read();
                                            _44 = f17_motion_tag(_45);
                                            _42 = f16_fold(_43, _44);
                                            _5 = _42;
                                            _47 = _5;
                                            _48 = _22.wrapping_add(1).cast::<T6_Option>().read();
                                            _46 = f18_fold_parked(_47, _48);
                                            _5 = _46;
                                        }
                                    } else {
                                        _49 = _13 < 20u8;
                                        if _49 {
                                            {
                                                let mut storage = core::mem::MaybeUninit::<T5_Expiry>::uninit();
                                                _50 = (&raw mut storage).cast::<u8>();
                                                _51 = _2;
                                                _52 = f3_expire(_51, _4);
                                                _50.cast::<T5_Expiry>().write(_52);
                                                'b8: {
                                                    'b9: {
                                                        _112 = <T6_Option as rt::Enum>::variant(_50.wrapping_add(1), true);
                                                        match _112 as u32 {
                                                            1 => {
                                                            }
                                                            _ => {
                                                                break 'b9;
                                                            }
                                                        }
                                                        _53 = _50.wrapping_add(1).cast::<T3_Parked>().read();
                                                        _54 = T6_Option::v1(_53);
                                                        _3 = _54;
                                                        break 'b8;
                                                    }
                                                }
                                                _56 = _5;
                                                _58 = _50.cast::<bool>().read();
                                                if _58 {
                                                    _57 = 1u64;
                                                } else {
                                                    _57 = 0u64;
                                                }
                                                _55 = f16_fold(_56, _57);
                                                _5 = _55;
                                                _60 = _5;
                                                _61 = _50.wrapping_add(1).cast::<T6_Option>().read();
                                                _59 = f18_fold_parked(_60, _61);
                                                _5 = _59;
                                            }
                                        } else {
                                            _62 = _13 < 24u8;
                                            if _62 {
                                                _65 = _13 & 1u8;
                                                _63 = _65 != 0u8;
                                                _66 = _13 & 2u8;
                                                _64 = _66 != 0u8;
                                                _68 = _2;
                                                _67 = f4_left(_68, _63, _64);
                                                if _67 {
                                                    _69 = T6_Option::v0();
                                                    _3 = _69;
                                                    _70 = f16_fold(_5, 101u64);
                                                    _5 = _70;
                                                } else {
                                                    _71 = f16_fold(_5, 100u64);
                                                    _5 = _71;
                                                }
                                            } else {
                                                _72 = _13 < 28u8;
                                                if _72 {
                                                    _75 = _13 & 3u8;
                                                    _73 = f13_step_ns(_75);
                                                    _78 = _13 & 3u8;
                                                    _77 = f19_wrapping_add(_78, 4u8);
                                                    _76 = _77 & 7u8;
                                                    _74 = f13_step_ns(_76);
                                                    _79 = f0_new(_73, _74);
                                                    _2.cast::<T0_ExclusiveLease>().write(_79);
                                                    _80 = T6_Option::v0();
                                                    _3 = _80;
                                                    _4 = 0u128;
                                                    _82 = _5;
                                                    _84 = _13 as u64;
                                                    _83 = f20_wrapping_add(200u64, _84);
                                                    _81 = f16_fold(_82, _83);
                                                    _5 = _81;
                                                } else {
                                                    _88 = _13 & 3u8;
                                                    _85 = f15_command_from(_88);
                                                    _89 = _12 & 32u8;
                                                    _86 = _89 != 0u8;
                                                    _90 = _2;
                                                    _87 = f5_accept(_90, false, _3, _85, _86, _4);
                                                    _92 = _5;
                                                    _94 = _87.f2;
                                                    if _94 {
                                                        _93 = 1u64;
                                                    } else {
                                                        _93 = 0u64;
                                                    }
                                                    _91 = f16_fold(_92, _93);
                                                    _5 = _91;
                                                    _96 = _5;
                                                    _98 = _87.f0;
                                                    _97 = f17_motion_tag(_98);
                                                    _95 = f16_fold(_96, _97);
                                                    _5 = _95;
                                                }
                                            }
                                        }
                                    }
                                    _100 = _5;
                                    _103 = _2.cast::<T0_ExclusiveLease>().read();
                                    _102 = f1_pilot(_103);
                                    if _102 {
                                        _101 = 1u64;
                                    } else {
                                        _101 = 0u64;
                                    }
                                    _99 = f16_fold(_100, _101);
                                    _5 = _99;
                                    _105 = _5;
                                    _108 = _2.cast::<T0_ExclusiveLease>().read();
                                    _107 = f2_estopped(_108);
                                    if _107 {
                                        _106 = 2u64;
                                    } else {
                                        _106 = 0u64;
                                    }
                                    _104 = f16_fold(_105, _106);
                                    _5 = _104;
                                }
                                0 => {
                                    break 'b2;
                                }
                                _ => {
                                    rt::unreachable();
                                }
                            }
                        }
                    }
                    _109 = _8;
                    _113 = f21_drop(_109);
                }
                break 'b0;
            }
        }
        _1 = _5;
    }
    return _1;
}

/// `core::option::impl-Option-T::is_some<demos_lease::Holder>`
#[inline]
pub unsafe fn f7_is_some(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _5: u32;
    _5 = <T1_Option as rt::Enum>::variant(_0, true);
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
pub unsafe fn f8_due(mut _0: u128, mut _1: u128, mut _2: u128) -> bool {
    let mut _3: bool;
    let mut _4: u128;
    _4 = f22_saturating_sub(_0, _1);
    _3 = _4 >= _2;
    return _3;
}

/// `demos_lease::apply`
pub unsafe fn f9_apply(mut _0: *mut u8, mut _1: bool, mut _2: T6_Option, mut _3: T4_LeaseCommand, mut _4: bool, mut _5: u128) -> bool {
    let mut _6: bool;
    let mut _7: *mut u8;
    let mut _8: T2_Holder;
    let mut _9: bool;
    let mut _10: bool;
    let mut _11: bool;
    let mut _12: T1_Option;
    let mut _13: T2_Holder;
    let mut _14: bool;
    let mut _15: bool;
    let mut _16: T4_LeaseCommand;
    let mut _17: T4_LeaseCommand;
    let mut _18: bool;
    let mut _19: bool;
    let mut _20: T1_Option;
    let mut _21: T2_Holder;
    let mut _22: bool;
    let mut _23: T1_Option;
    let mut _24: T2_Holder;
    let mut _25: T3_Parked;
    let mut _29: u32;
    'b0: {
        'b1: {
            {
                let mut storage = core::mem::MaybeUninit::<T2_Holder>::uninit();
                _7 = (&raw mut storage).cast::<u8>();
                _29 = <T1_Option as rt::Enum>::variant(_0.wrapping_add(32), true);
                match _29 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b1;
                    }
                }
                _8 = _0.wrapping_add(32).cast::<T2_Holder>().read();
                _7.cast::<T2_Holder>().write(_8);
                _9 = !_1;
                if _9 {
                    return false;
                }
                _7.cast::<u128>().write(_5);
                _7.wrapping_add(34).cast::<bool>().write(false);
                'b2: {
                    'b3: {
                        _29 = <T4_LeaseCommand as rt::Enum>::variant(_7.wrapping_add(33), true);
                        match _29 as u32 {
                            1 => {
                                _10 = true;
                            }
                            _ => {
                                _10 = false;
                            }
                        }
                        if _10 {
                        } else {
                            break 'b3;
                        }
                        _29 = rt::Enum::variant_of(&_3);
                        match _29 as u32 {
                            0 => {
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
                        _7.wrapping_add(32).cast::<bool>().write(true);
                        _13 = _7.cast::<T2_Holder>().read();
                        _12 = T1_Option::v1(_13);
                        _0.wrapping_add(32).cast::<T1_Option>().write(_12);
                        return false;
                    }
                }
                _16 = _7.wrapping_add(33).cast::<T4_LeaseCommand>().read();
                _15 = f23_repeats(_16, _3, _4);
                _14 = !_15;
                if _14 {
                    _7.wrapping_add(16).cast::<u128>().write(_5);
                }
                _17 = _3;
                _7.wrapping_add(33).cast::<T4_LeaseCommand>().write(_17);
                _29 = rt::Enum::variant_of(&_3);
                match _29 as u32 {
                    1 => {
                        _19 = true;
                    }
                    _ => {
                        _19 = false;
                    }
                }
                _18 = !_19;
                if _18 {
                    _7.wrapping_add(32).cast::<bool>().write(false);
                }
                _21 = _7.cast::<T2_Holder>().read();
                _20 = T1_Option::v1(_21);
                _0.wrapping_add(32).cast::<T1_Option>().write(_20);
            }
            break 'b0;
        }
        _22 = f24_blocked(_2, _3, _4);
        if _22 {
            return false;
        }
        _25 = T3_Parked { f0: _3, f1: false };
        _24 = T2_Holder { f0: _25, a1: [], f1: _5, a2: [], f2: _5, f3: false };
        _23 = T1_Option::v1(_24);
        _0.wrapping_add(32).cast::<T1_Option>().write(_23);
    }
    _6 = true;
    return _6;
}

/// `demos_lease::update`
pub unsafe fn f10_update(mut _0: T1_Option, mut _1: bool, mut _2: T4_LeaseCommand, mut _3: bool, mut _4: bool) -> T8_MotionUpdate {
    let mut _5: *mut u8;
    let mut _6: T8_MotionUpdate;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: bool;
    let mut _10: *mut u8;
    let mut _11: T8_MotionUpdate;
    let mut _12: T8_MotionUpdate;
    let mut _13: *mut u8;
    let mut _14: T2_Holder;
    let mut _15: bool;
    let mut _16: T4_LeaseCommand;
    let mut _17: T8_MotionUpdate;
    let mut _18: bool;
    let mut _22: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T1_Option>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _5.cast::<T1_Option>().write(_0);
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
                    _11 = T8_MotionUpdate::v2();
                    return _11;
                }
            }
            _12 = T8_MotionUpdate::v0();
            return _12;
        }
        'b2: {
            'b3: {
                {
                    let mut storage = core::mem::MaybeUninit::<T2_Holder>::uninit();
                    _13 = (&raw mut storage).cast::<u8>();
                    _22 = <T1_Option as rt::Enum>::variant(_5, true);
                    match _22 as u32 {
                        1 => {
                        }
                        _ => {
                            break 'b3;
                        }
                    }
                    _14 = _5.cast::<T2_Holder>().read();
                    _13.cast::<T2_Holder>().write(_14);
                    _16 = _13.wrapping_add(33).cast::<T4_LeaseCommand>().read();
                    _15 = f23_repeats(_16, _2, _3);
                    if _15 {
                        _17 = T8_MotionUpdate::v0();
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
            _6 = T8_MotionUpdate::v2();
        } else {
            _6 = T8_MotionUpdate::v1();
        }
        return _6;
    }
    rt::unreachable()
}

/// `core::slice::iter::impl-IntoIterator-for-a-T::into_iter<u8>`
pub unsafe fn f11_into_iter(mut _0: T9_RefSlice) -> T10_Iter {
    let mut _1: T10_Iter;
    _1 = f25_iter(_0);
    return _1;
}

/// `core::slice::iter::impl-Iterator-for-Iter-a-T::next<u8>`
pub unsafe fn f12_next(mut _0: *mut u8) -> T11_Option {
    let mut _1: T11_Option;
    let mut _2: T9_RefSlice;
    let mut _3: usize;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: T11_Option;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _12: usize;
    let mut _16: *mut u8;
    _2 = _0.cast::<T9_RefSlice>().read();
    _3 = _0.wrapping_add(const { rt::pick(8, 16) }).cast::<usize>().read();
    _5 = _2.f1;
    _4 = _3 >= _5;
    if _4 {
        _6 = T11_Option::v0();
        return _6;
    }
    _7 = rt::Int::add(_3, 1usize);
    _0.wrapping_add(const { rt::pick(8, 16) }).cast::<usize>().write(_7);
    _9 = _3;
    _12 = _2.f1;
    _10 = _2.f0;
    _12 = rt::Int::sub(_12, _9);
    _12 = rt::Int::sub(_12, 1usize);
    _16 = _10.wrapping_add(_9);
    _8 = _16;
    _1 = T11_Option::v1(rt::non_null_field(_8));
    return _1;
}

/// `demos_lease::cases::step_ns`
pub unsafe fn f13_step_ns(mut _0: u8) -> u128 {
    let mut _1: u128;
    let mut _2: u8;
    _2 = _0;
    match _2 as u8 {
        0 => {
            _1 = 0u128;
        }
        1 => {
            _1 = 1u128;
        }
        2 => {
            _1 = 250000000u128;
        }
        3 => {
            _1 = 999999999u128;
        }
        4 => {
            _1 = 1000000000u128;
        }
        5 => {
            _1 = 10000000000u128;
        }
        6 => {
            _1 = 29999999999u128;
        }
        _ => {
            _1 = 30000000000u128;
        }
    }
    return _1;
}

/// `core::num::unsigned::arithmetic::impl-u128::saturating_add`
#[inline]
pub unsafe fn f14_saturating_add(mut _0: u128, mut _1: u128) -> u128 {
    let mut _2: u128;
    let mut _3: bool;
    let mut _4: u128;
    _4 = !_0;
    _3 = _1 > _4;
    if _3 {
        _2 = !0u128;
    } else {
        _2 = rt::Int::add(_0, _1);
    }
    return _2;
}

/// `demos_lease::cases::command_from`
pub unsafe fn f15_command_from(mut _0: u8) -> T4_LeaseCommand {
    let mut _1: T4_LeaseCommand;
    let mut _2: u8;
    let mut _3: u8;
    _2 = rt::Int::rem(_0, 4u8);
    _3 = _2;
    match _3 as u8 {
        0 => {
            _1 = T4_LeaseCommand::v0();
        }
        1 => {
            _1 = T4_LeaseCommand::v1();
        }
        2 => {
            _1 = T4_LeaseCommand::v2();
        }
        _ => {
            _1 = T4_LeaseCommand::v3();
        }
    }
    return _1;
}

/// `demos_lease::cases::fold`
pub unsafe fn f16_fold(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64;
    let mut _3: u64;
    _3 = _0 ^ _1;
    _2 = f26_wrapping_mul(_3, 1099511628211u64);
    return _2;
}

/// `demos_lease::cases::motion_tag`
pub unsafe fn f17_motion_tag(mut _0: T8_MotionUpdate) -> u64 {
    let mut _1: u64;
    let mut _5: u32;
    _5 = rt::Enum::variant_of(&_0);
    match _5 as u32 {
        0 => {
            _1 = 1u64;
        }
        1 => {
            _1 = 2u64;
        }
        2 => {
            _1 = 3u64;
        }
        _ => {
            rt::unreachable();
        }
    }
    return _1;
}

/// `demos_lease::cases::fold_parked`
pub unsafe fn f18_fold_parked(mut _0: u64, mut _1: T6_Option) -> u64 {
    let mut _2: u64;
    let mut _3: T3_Parked;
    let mut _4: u64;
    let mut _5: u64;
    let mut _6: u64;
    let mut _7: T4_LeaseCommand;
    let mut _8: u64;
    let mut _9: u64;
    let mut _10: bool;
    let mut _14: u32;
    _14 = rt::Enum::variant_of(&_1);
    match _14 as u32 {
        0 => {
            _2 = f16_fold(_0, 0u64);
        }
        1 => {
            _3 = rt::field::<_, T3_Parked>(&_1, 1, 0);
            _5 = _0;
            _7 = _3.f0;
            _6 = f27_command_tag(_7);
            _4 = f16_fold(_5, _6);
            _0 = _4;
            _8 = _0;
            _10 = _3.f1;
            if _10 {
                _9 = 1u64;
            } else {
                _9 = 0u64;
            }
            _2 = f16_fold(_8, _9);
        }
        _ => {
            rt::unreachable();
        }
    }
    return _2;
}

/// `core::num::unsigned::arithmetic::impl-u8::wrapping_add`
#[inline]
pub unsafe fn f19_wrapping_add(mut _0: u8, mut _1: u8) -> u8 {
    let mut _2: u8;
    _2 = _0.wrapping_add(_1);
    return _2;
}

/// `core::num::unsigned::arithmetic::impl-u64::wrapping_add`
#[inline]
pub unsafe fn f20_wrapping_add(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64;
    _2 = _0.wrapping_add(_1);
    return _2;
}

/// `core::slice::iter::Iter::impl-Drop::drop<u8>`
#[inline]
pub unsafe fn f21_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `core::num::unsigned::arithmetic::impl-u128::saturating_sub`
#[inline]
pub unsafe fn f22_saturating_sub(mut _0: u128, mut _1: u128) -> u128 {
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
pub unsafe fn f23_repeats(mut _0: T4_LeaseCommand, mut _1: T4_LeaseCommand, mut _2: bool) -> bool {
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
pub unsafe fn f24_blocked(mut _0: T6_Option, mut _1: T4_LeaseCommand, mut _2: bool) -> bool {
    let mut _3: bool;
    let mut _4: T3_Parked;
    let mut _5: bool;
    let mut _6: bool;
    let mut _7: bool;
    let mut _8: T4_LeaseCommand;
    let mut _12: u32;
    _12 = rt::Enum::variant_of(&_0);
    match _12 as u32 {
        1 => {
            _4 = rt::field::<_, T3_Parked>(&_0, 1, 0);
            'b0: {
                'b1: {
                    'b2: {
                        'b3: {
                            _8 = _4.f0;
                            _5 = f23_repeats(_8, _1, _2);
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

/// `core::slice::iter::impl-RefSlice-a-T::iter<u8>`
pub unsafe fn f25_iter(mut _0: T9_RefSlice) -> T10_Iter {
    let mut _1: T10_Iter;
    let mut _2: T9_RefSlice;
    let mut _3: *mut u8;
    let mut _5: usize;
    _5 = _0.f1;
    _3 = _0.f0;
    _2 = T9_RefSlice { f0: rt::non_null_field(_3), f1: _5 };
    _1 = T10_Iter { f0: _2, f1: 0usize };
    return _1;
}

/// `core::num::unsigned::arithmetic::impl-u64::wrapping_mul`
#[inline]
pub unsafe fn f26_wrapping_mul(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64;
    _2 = _0.wrapping_mul(_1);
    return _2;
}

/// `demos_lease::cases::command_tag`
pub unsafe fn f27_command_tag(mut _0: T4_LeaseCommand) -> u64 {
    let mut _1: u64;
    let mut _5: u32;
    _5 = rt::Enum::variant_of(&_0);
    match _5 as u32 {
        0 => {
            _1 = 1u64;
        }
        1 => {
            _1 = 2u64;
        }
        2 => {
            _1 = 3u64;
        }
        3 => {
            _1 = 4u64;
        }
        _ => {
            rt::unreachable();
        }
    }
    return _1;
}

