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

/// `core::option::Option<usize>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T0_Option(rt::Blob<{ const { rt::pick(4, 8) } }, { 2 }, false>);
const _: () = { rt::check_layout::<T0_Option>(const { rt::pick(8, 16) }, const { rt::pick(4, 8) }); };

impl T0_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { size_of::<usize>() == 4 } { rt::put_tag(start, 0, 4, 0, true); } else { rt::put_tag(start, 0, 8, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: usize) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { size_of::<usize>() == 4 } { rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 1, true); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 1, true); }
        it
    }

}

impl rt::Enum for T0_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `std::collections::btree_map::block::Block<usize, demos_follower::Place>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T7_Block {
    pub f0: *mut u8,
}
const _: () = { rt::check_layout::<T7_Block>(const { rt::pick(4, 8) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T7_Block, f0) == 0); };

/// `std::collections::btree_map::row::Row<usize, demos_follower::Place>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T6_Row {
    pub f0: T7_Block,
    pub f1: u16,
    pub f2: u16,
    pub f3: u16,
    pub f4: u16,
}
const _: () = { rt::check_layout::<T6_Row>(const { rt::pick(12, 16) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T6_Row, f0) == 0); assert!(core::mem::offset_of!(T6_Row, f1) == const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T6_Row, f2) == const { rt::pick(6, 10) }); assert!(core::mem::offset_of!(T6_Row, f3) == const { rt::pick(8, 12) }); assert!(core::mem::offset_of!(T6_Row, f4) == const { rt::pick(10, 14) }); };

/// `alloc::vec::Header<std::collections::btree_map::node::Node<usize, demos_follower::Place>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T9_Header {
    pub f0: *mut u8,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T9_Header>(const { rt::pick(12, 24) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T9_Header, f0) == 0); assert!(core::mem::offset_of!(T9_Header, f1) == const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T9_Header, f2) == const { rt::pick(8, 16) }); };

/// `alloc::alloc::Global`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T10_Global {
}
const _: () = { rt::check_layout::<T10_Global>(0, 1); };

/// `alloc::vec::Vec<std::collections::btree_map::node::Node<usize, demos_follower::Place>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T8_Vec {
    pub f0: T9_Header,
    pub f1: T10_Global,
}
const _: () = { rt::check_layout::<T8_Vec>(const { rt::pick(12, 24) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T8_Vec, f0) == 0); assert!(core::mem::offset_of!(T8_Vec, f1) == const { rt::pick(12, 24) }); };

/// `std::collections::btree_map::node::Node<usize, demos_follower::Place>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T5_Node {
    pub f0: T6_Row,
    pub f1: T8_Vec,
}
const _: () = { rt::check_layout::<T5_Node>(const { rt::pick(24, 40) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T5_Node, f0) == 0); assert!(core::mem::offset_of!(T5_Node, f1) == const { rt::pick(12, 16) }); };

/// `std::collections::btree_map::search::Trend`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T11_Trend {
    pub f0: u16,
}
const _: () = { rt::check_layout::<T11_Trend>(2, 2); assert!(core::mem::offset_of!(T11_Trend, f0) == 0); };

/// `std::collections::btree_map::raw::RawMap<usize, demos_follower::Place>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T4_RawMap {
    pub f0: T5_Node,
    pub f1: usize,
    pub f2: T11_Trend,
    pub f3: T11_Trend,
}
const _: () = { rt::check_layout::<T4_RawMap>(const { rt::pick(32, 56) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T4_RawMap, f0) == 0); assert!(core::mem::offset_of!(T4_RawMap, f1) == const { rt::pick(24, 40) }); assert!(core::mem::offset_of!(T4_RawMap, f2) == const { rt::pick(28, 48) }); assert!(core::mem::offset_of!(T4_RawMap, f3) == const { rt::pick(30, 50) }); };

/// `std::collections::btree_map::sorted::Sorted<usize, demos_follower::Place, impl core::cmp::scalars::impl-Ord-for-usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T3_Sorted {
    pub f0: T4_RawMap,
}
const _: () = { rt::check_layout::<T3_Sorted>(const { rt::pick(32, 56) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T3_Sorted, f0) == 0); };

/// `std::collections::btree_map::BTreeMap<usize, demos_follower::Place, impl core::cmp::scalars::impl-Ord-for-usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T2_BTreeMap {
    pub f0: T3_Sorted,
}
const _: () = { rt::check_layout::<T2_BTreeMap>(const { rt::pick(32, 56) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T2_BTreeMap, f0) == 0); };

/// `demos_follower::Scheduler`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T1_Scheduler {
    pub f0: usize,
    pub f1: usize,
    pub f2: usize,
    pub f3: u64,
    pub f4: u64,
    pub f5: bool,
    pub f6: T2_BTreeMap,
    pub f7: T2_BTreeMap,
    pub f8: T2_BTreeMap,
}
const _: () = { rt::check_layout::<T1_Scheduler>(const { rt::pick_layout(128, 136, 216) }, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T1_Scheduler, f0) == 0); assert!(core::mem::offset_of!(T1_Scheduler, f1) == const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T1_Scheduler, f2) == const { rt::pick(8, 16) }); assert!(core::mem::offset_of!(T1_Scheduler, f3) == const { rt::pick_layout(12, 16, 24) }); assert!(core::mem::offset_of!(T1_Scheduler, f4) == const { rt::pick_layout(20, 24, 32) }); assert!(core::mem::offset_of!(T1_Scheduler, f5) == const { rt::pick_layout(28, 32, 40) }); assert!(core::mem::offset_of!(T1_Scheduler, f6) == const { rt::pick_layout(32, 36, 48) }); assert!(core::mem::offset_of!(T1_Scheduler, f7) == const { rt::pick_layout(64, 68, 104) }); assert!(core::mem::offset_of!(T1_Scheduler, f8) == const { rt::pick_layout(96, 100, 160) }); };

/// `demos_follower::Event`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T20_Event(rt::Blob<{ 1 }, { 1 }, false>);
const _: () = { rt::check_layout::<T20_Event>(1, 1); };

impl T20_Event {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 2, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 3, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v2() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 4, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v3(f0: bool) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

    #[inline(always)]
    pub const unsafe fn v4() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 6, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v5() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 7, true);
        it
    }

}

impl rt::Enum for T20_Event {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 2 => 0, 3 => 1, 4 => 2, 6 => 4, 7 => 5, _ => 3 }
    }
}

/// `demos_follower::Reason`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T23_Reason(rt::Blob<{ 1 }, { 1 }, false>);
const _: () = { rt::check_layout::<T23_Reason>(1, 1); };

impl T23_Reason {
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

}

impl rt::Enum for T23_Reason {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `demos_follower::Action`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T22_Action(rt::Blob<{ 1 }, { 1 }, false>);
const _: () = { rt::check_layout::<T22_Action>(1, 1); };

impl T22_Action {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 2, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 3, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v2() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 4, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v3() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 5, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v4(f0: T23_Reason) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

    #[inline(always)]
    pub const unsafe fn v5() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 7, true);
        it
    }

}

impl rt::Enum for T22_Action {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 2 => 0, 3 => 1, 4 => 2, 5 => 3, 7 => 5, _ => 4 }
    }
}

/// `demos_follower::Effects`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T21_Effects {
    pub f1: bool,
    pub f0: T22_Action,
}
const _: () = { rt::check_layout::<T21_Effects>(2, 1); assert!(core::mem::offset_of!(T21_Effects, f1) == 0); assert!(core::mem::offset_of!(T21_Effects, f0) == 1); };

/// `demos_follower::Admission`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T25_Admission {
    pub f0: usize,
    pub f1: u64,
}
const _: () = { rt::check_layout::<T25_Admission>(const { rt::pick_layout(12, 16, 16) }, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T25_Admission, f0) == 0); assert!(core::mem::offset_of!(T25_Admission, f1) == const { rt::pick_layout(4, 8, 8) }); };

/// `core::option::Option<demos_follower::Admission>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T24_Option(rt::Blob<{ const { rt::pick_layout(4, 8, 8) } }, { const { rt::pick_layout(4, 3, 3) } }, false>);
const _: () = { rt::check_layout::<T24_Option>(const { rt::pick_layout(16, 24, 24) }, const { rt::pick_layout(4, 8, 8) }); };

impl T24_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { align_of::<u64>() == 4 } { rt::put_tag(start, 0, 4, 0, true); } else { rt::put_tag(start, 0, 8, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T25_Admission) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { align_of::<u64>() == 4 } { rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 1, true); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 1, true); }
        it
    }

}

impl rt::Enum for T24_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { if const { align_of::<u64>() == 4 } { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, false) { 0 => 0, 1 => 1, _ => rt::unreachable() } } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `demos_follower::Departing`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T29_Departing {
    pub f0: usize,
    pub f1: T22_Action,
}
const _: () = { rt::check_layout::<T29_Departing>(const { rt::pick(8, 16) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T29_Departing, f0) == 0); assert!(core::mem::offset_of!(T29_Departing, f1) == const { rt::pick(4, 8) }); };

/// `core::option::Option<demos_follower::Departing>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T28_Option(rt::Blob<{ const { rt::pick(4, 8) } }, { 2 }, false>);
const _: () = { rt::check_layout::<T28_Option>(const { rt::pick(8, 16) }, const { rt::pick(4, 8) }); };

impl T28_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { size_of::<usize>() == 4 } { rt::put_tag(start, 4, 1, 255, true); } else { rt::put_tag(start, 8, 1, 255, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T29_Departing) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T28_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { match rt::tag(start, 4, 1, is_aligned) { 255 => 0, _ => 1 } } else { match rt::tag(start, 8, 1, is_aligned) { 255 => 0, _ => 1 } }
    }
}

/// `core::slice::RefSlice<u8>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T30_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T30_RefSlice>(const { rt::pick(8, 16) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T30_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T30_RefSlice, f1) == const { rt::pick(4, 8) }); };

/// `demos_follower::Next`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T34_Next(rt::Blob<{ 1 }, { 1 }, false>);
const _: () = { rt::check_layout::<T34_Next>(1, 1); };

impl T34_Next {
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

impl rt::Enum for T34_Next {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 0 => 0, 1 => 1, 2 => 2, 3 => 3, _ => rt::unreachable() }
    }
}

/// `demos_follower::Place`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T33_Place(rt::Blob<{ const { rt::pick_layout(4, 8, 8) } }, { const { rt::pick_layout(3, 2, 2) } }, false>);
const _: () = { rt::check_layout::<T33_Place>(const { rt::pick_layout(12, 16, 16) }, const { rt::pick_layout(4, 8, 8) }); };

impl T33_Place {
    #[inline(always)]
    pub const unsafe fn v0(f0: T34_Next) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 1, f0); rt::put_tag(start, 0, 1, 0, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: u64) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { align_of::<u64>() == 4 } { rt::put(start, 4, f0); rt::put_tag(start, 0, 1, 1, true); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 1, 1, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v2(f0: u64) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { align_of::<u64>() == 4 } { rt::put(start, 4, f0); rt::put_tag(start, 0, 1, 2, true); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 1, 2, true); }
        it
    }

}

impl rt::Enum for T33_Place {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 0 => 0, 1 => 1, 2 => 2, _ => rt::unreachable() }
    }
}

/// `core::option::Option<demos_follower::Place>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T32_Option(rt::Blob<{ const { rt::pick_layout(4, 8, 8) } }, { const { rt::pick_layout(3, 2, 2) } }, false>);
const _: () = { rt::check_layout::<T32_Option>(const { rt::pick_layout(12, 16, 16) }, const { rt::pick_layout(4, 8, 8) }); };

impl T32_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 255, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T33_Place) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T32_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 255 => 0, _ => 1 }
    }
}

/// `demos_follower::Plan`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T31_Plan {
    pub f0: T32_Option,
    pub f2: u64,
    pub f3: u64,
    pub f1: T22_Action,
    pub f4: bool,
}
const _: () = { rt::check_layout::<T31_Plan>(const { rt::pick_layout(32, 40, 40) }, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T31_Plan, f0) == 0); assert!(core::mem::offset_of!(T31_Plan, f2) == const { rt::pick_layout(12, 16, 16) }); assert!(core::mem::offset_of!(T31_Plan, f3) == const { rt::pick_layout(20, 24, 24) }); assert!(core::mem::offset_of!(T31_Plan, f1) == const { rt::pick_layout(28, 32, 32) }); assert!(core::mem::offset_of!(T31_Plan, f4) == const { rt::pick_layout(29, 33, 33) }); };

/// `generated_5515cc7a453fbe40<u64, usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T35_generated_5515cc7a453fbe40 {
    pub f0: u64,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T35_generated_5515cc7a453fbe40>(const { rt::pick_layout(12, 16, 16) }, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T35_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T35_generated_5515cc7a453fbe40, f1) == 8); };

/// `core::option::Option<generated_5515cc7a453fbe40<u64, usize>>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T36_Option(rt::Blob<{ const { rt::pick_layout(4, 8, 8) } }, { const { rt::pick_layout(4, 3, 3) } }, false>);
const _: () = { rt::check_layout::<T36_Option>(const { rt::pick_layout(16, 24, 24) }, const { rt::pick_layout(4, 8, 8) }); };

impl T36_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { align_of::<u64>() == 4 } { rt::put_tag(start, 0, 4, 0, true); } else { rt::put_tag(start, 0, 8, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T35_generated_5515cc7a453fbe40) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { align_of::<u64>() == 4 } { rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 1, true); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 1, true); }
        it
    }

}

impl rt::Enum for T36_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { if const { align_of::<u64>() == 4 } { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, false) { 0 => 0, 1 => 1, _ => rt::unreachable() } } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `generated_5515cc7a453fbe40<non_null, non_null>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T37_generated_5515cc7a453fbe40 {
    pub f0: *mut u8,
    pub f1: *mut u8,
}
const _: () = { rt::check_layout::<T37_generated_5515cc7a453fbe40>(const { rt::pick(8, 16) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T37_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T37_generated_5515cc7a453fbe40, f1) == const { rt::pick(4, 8) }); };

/// `core::option::Option<generated_5515cc7a453fbe40<non_null, non_null>>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T38_Option(rt::Blob<{ const { rt::pick(4, 8) } }, { 2 }, true>);
const _: () = { rt::check_layout::<T38_Option>(const { rt::pick(8, 16) }, const { rt::pick(4, 8) }); };

impl T38_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { size_of::<usize>() == 4 } { rt::put_tag(start, 0, 4, 0, true); } else { rt::put_tag(start, 0, 8, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T37_generated_5515cc7a453fbe40) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T38_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, _ => 1 } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, _ => 1 } }
    }
}

/// `core::slice::iter::Iter<u8>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T39_Iter {
    pub f0: T30_RefSlice,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T39_Iter>(const { rt::pick(12, 24) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T39_Iter, f0) == 0); assert!(core::mem::offset_of!(T39_Iter, f1) == const { rt::pick(8, 16) }); };

/// `core::option::Option<non_null>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T40_Option(rt::Blob<{ const { rt::pick(4, 8) } }, { 1 }, true>);
const _: () = { rt::check_layout::<T40_Option>(const { rt::pick(4, 8) }, const { rt::pick(4, 8) }); };

impl T40_Option {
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

impl rt::Enum for T40_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, _ => 1 } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, _ => 1 } }
    }
}

/// `core::option::Option<u64>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T41_Option(rt::Blob<{ const { rt::pick_layout(4, 8, 8) } }, { const { rt::pick_layout(3, 2, 2) } }, false>);
const _: () = { rt::check_layout::<T41_Option>(const { rt::pick_layout(12, 16, 16) }, const { rt::pick_layout(4, 8, 8) }); };

impl T41_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { align_of::<u64>() == 4 } { rt::put_tag(start, 0, 4, 0, true); } else { rt::put_tag(start, 0, 8, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: u64) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { align_of::<u64>() == 4 } { rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 1, true); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 1, true); }
        it
    }

}

impl rt::Enum for T41_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { if const { align_of::<u64>() == 4 } { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, false) { 0 => 0, 1 => 1, _ => rt::unreachable() } } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `generated_5515cc7a453fbe40<core::option::Option<u64>, core::option::Option<u64>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T42_generated_5515cc7a453fbe40 {
    pub f0: T41_Option,
    pub f1: T41_Option,
}
const _: () = { rt::check_layout::<T42_generated_5515cc7a453fbe40>(const { rt::pick_layout(24, 32, 32) }, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T42_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T42_generated_5515cc7a453fbe40, f1) == const { rt::pick_layout(12, 16, 16) }); };

/// `core::slot::Slot<usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T43_Slot {
    pub f0: rt::Blob<{ const { rt::pick(4, 8) } }, { 1 }, false>,
}
const _: () = { rt::check_layout::<T43_Slot>(const { rt::pick(4, 8) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T43_Slot, f0) == 0); };

/// `core::slot::Slot<demos_follower::Place>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T44_Slot {
    pub f0: rt::Blob<{ const { rt::pick_layout(4, 8, 8) } }, { const { rt::pick_layout(3, 2, 2) } }, false>,
}
const _: () = { rt::check_layout::<T44_Slot>(const { rt::pick_layout(12, 16, 16) }, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T44_Slot, f0) == 0); };

/// `generated_5515cc7a453fbe40<core::slice::RefSlice<core::slot::Slot<usize>>, core::slice::RefSlice<core::slot::Slot<demos_follower::Place>>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T47_generated_5515cc7a453fbe40 {
    pub f0: T30_RefSlice,
    pub f1: T30_RefSlice,
}
const _: () = { rt::check_layout::<T47_generated_5515cc7a453fbe40>(const { rt::pick(16, 32) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T47_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T47_generated_5515cc7a453fbe40, f1) == const { rt::pick(8, 16) }); };

/// `generated_5515cc7a453fbe40<usize, demos_follower::Place>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T50_generated_5515cc7a453fbe40 {
    pub f0: usize,
    pub f1: T33_Place,
}
const _: () = { rt::check_layout::<T50_generated_5515cc7a453fbe40>(const { rt::pick_layout(16, 24, 24) }, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T50_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T50_generated_5515cc7a453fbe40, f1) == const { rt::pick_layout(4, 8, 8) }); };

/// `core::option::Option<generated_5515cc7a453fbe40<usize, demos_follower::Place>>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T51_Option(rt::Blob<{ const { rt::pick_layout(4, 8, 8) } }, { const { rt::pick_layout(4, 3, 3) } }, false>);
const _: () = { rt::check_layout::<T51_Option>(const { rt::pick_layout(16, 24, 24) }, const { rt::pick_layout(4, 8, 8) }); };

impl T51_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { align_of::<u64>() == 4 } { rt::put_tag(start, 4, 1, 255, true); } else { rt::put_tag(start, 8, 1, 255, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T50_generated_5515cc7a453fbe40) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T51_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { align_of::<u64>() == 4 } { match rt::tag(start, 4, 1, is_aligned) { 255 => 0, _ => 1 } } else { match rt::tag(start, 8, 1, is_aligned) { 255 => 0, _ => 1 } }
    }
}

/// `core::slot::Slot<u64>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T52_Slot {
    pub f0: rt::Blob<{ const { rt::pick_layout(4, 8, 8) } }, { const { rt::pick_layout(2, 1, 1) } }, false>,
}
const _: () = { rt::check_layout::<T52_Slot>(8, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T52_Slot, f0) == 0); };

/// `std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T59_Key {
    pub f0: *mut u8,
    pub f1: T10_Global,
}
const _: () = { rt::check_layout::<T59_Key>(const { rt::pick(4, 8) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T59_Key, f0) == 0); assert!(core::mem::offset_of!(T59_Key, f1) == const { rt::pick(4, 8) }); };

/// `core::result::Result<usize, usize>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T60_Result(rt::Blob<{ const { rt::pick(4, 8) } }, { 2 }, false>);
const _: () = { rt::check_layout::<T60_Result>(const { rt::pick(8, 16) }, const { rt::pick(4, 8) }); };

impl T60_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: usize) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { size_of::<usize>() == 4 } { rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 0, true); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: usize) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { size_of::<usize>() == 4 } { rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 1, true); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 1, true); }
        it
    }

}

impl rt::Enum for T60_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `std::collections::btree_map::position::Position`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T61_Position {
    pub f0: u64,
}
const _: () = { rt::check_layout::<T61_Position>(8, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T61_Position, f0) == 0); };

/// `generated_6fd323230fcf4bdc<non_null, core::result::Result<usize, usize>, std::collections::btree_map::position::Position, bool>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T62_generated_6fd323230fcf4bdc {
    pub f0: *mut u8,
    pub f1: T60_Result,
    pub f2: T61_Position,
    pub f3: bool,
}
const _: () = { rt::check_layout::<T62_generated_6fd323230fcf4bdc>(const { rt::pick_layout(24, 32, 40) }, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T62_generated_6fd323230fcf4bdc, f0) == 0); assert!(core::mem::offset_of!(T62_generated_6fd323230fcf4bdc, f1) == const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T62_generated_6fd323230fcf4bdc, f2) == const { rt::pick_layout(12, 16, 24) }); assert!(core::mem::offset_of!(T62_generated_6fd323230fcf4bdc, f3) == const { rt::pick_layout(20, 24, 32) }); };

/// `generated_2ddfb47c19085556<usize, usize, usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T66_generated_2ddfb47c19085556 {
    pub f0: usize,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T66_generated_2ddfb47c19085556>(const { rt::pick(12, 24) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T66_generated_2ddfb47c19085556, f0) == 0); assert!(core::mem::offset_of!(T66_generated_2ddfb47c19085556, f1) == const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T66_generated_2ddfb47c19085556, f2) == const { rt::pick(8, 16) }); };

/// `generated_6fd323230fcf4bdc<u16, u16, u16, u16>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T67_generated_6fd323230fcf4bdc {
    pub f0: u16,
    pub f1: u16,
    pub f2: u16,
    pub f3: u16,
}
const _: () = { rt::check_layout::<T67_generated_6fd323230fcf4bdc>(8, 2); assert!(core::mem::offset_of!(T67_generated_6fd323230fcf4bdc, f0) == 0); assert!(core::mem::offset_of!(T67_generated_6fd323230fcf4bdc, f1) == 2); assert!(core::mem::offset_of!(T67_generated_6fd323230fcf4bdc, f2) == 4); assert!(core::mem::offset_of!(T67_generated_6fd323230fcf4bdc, f3) == 6); };

/// `std::collections::btree_map::position::Path`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T70_Path {
    pub f0: u64,
    pub f1: u32,
}
const _: () = { rt::check_layout::<T70_Path>(const { rt::pick_layout(12, 16, 16) }, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T70_Path, f0) == 0); assert!(core::mem::offset_of!(T70_Path, f1) == 8); };

/// `generated_7f443bcd057b90f4`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T71_generated_7f443bcd057b90f4(rt::Blob<{ 1 }, { 0 }, false>);
const _: () = { rt::check_layout::<T71_generated_7f443bcd057b90f4>(0, 1); };

impl T71_generated_7f443bcd057b90f4 {
}

impl rt::Enum for T71_generated_7f443bcd057b90f4 {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        rt::unreachable()
    }
}

/// `generated_5515cc7a453fbe40<usize, std::collections::btree_map::position::Position>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T73_generated_5515cc7a453fbe40 {
    pub f0: usize,
    pub f1: T61_Position,
}
const _: () = { rt::check_layout::<T73_generated_5515cc7a453fbe40>(const { rt::pick_layout(12, 16, 16) }, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T73_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T73_generated_5515cc7a453fbe40, f1) == const { rt::pick_layout(4, 8, 8) }); };

/// `generated_5515cc7a453fbe40<non_null, std::collections::btree_map::position::Path>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T74_generated_5515cc7a453fbe40 {
    pub f0: *mut u8,
    pub f1: T70_Path,
}
const _: () = { rt::check_layout::<T74_generated_5515cc7a453fbe40>(const { rt::pick_layout(16, 24, 24) }, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T74_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T74_generated_5515cc7a453fbe40, f1) == const { rt::pick_layout(4, 8, 8) }); };

/// `generated_5515cc7a453fbe40<usize, usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T75_generated_5515cc7a453fbe40 {
    pub f0: usize,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T75_generated_5515cc7a453fbe40>(const { rt::pick(8, 16) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T75_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T75_generated_5515cc7a453fbe40, f1) == const { rt::pick(4, 8) }); };

/// `core::result::Result<usize, generated_5515cc7a453fbe40<usize, usize>>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T78_Result(rt::Blob<{ const { rt::pick(4, 8) } }, { 3 }, false>);
const _: () = { rt::check_layout::<T78_Result>(const { rt::pick(12, 24) }, const { rt::pick(4, 8) }); };

impl T78_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: usize) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { size_of::<usize>() == 4 } { rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 0, true); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T75_generated_5515cc7a453fbe40) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { size_of::<usize>() == 4 } { rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 1, true); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 1, true); }
        it
    }

}

impl rt::Enum for T78_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `core::cmp::Ordering`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T79_Ordering(rt::Blob<{ 1 }, { 1 }, false>);
const _: () = { rt::check_layout::<T79_Ordering>(1, 1); };

impl T79_Ordering {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 255, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 0, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v2() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 1, true);
        it
    }

}

impl rt::Enum for T79_Ordering {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 255 => 0, 0 => 1, 1 => 2, _ => rt::unreachable() }
    }
}

/// `generated_5515cc7a453fbe40<generated_5515cc7a453fbe40<usize, demos_follower::Place>, std::collections::btree_map::node::Node<usize, demos_follower::Place>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T81_generated_5515cc7a453fbe40 {
    pub f0: T50_generated_5515cc7a453fbe40,
    pub f1: T5_Node,
}
const _: () = { rt::check_layout::<T81_generated_5515cc7a453fbe40>(const { rt::pick_layout(40, 48, 64) }, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T81_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T81_generated_5515cc7a453fbe40, f1) == const { rt::pick_layout(16, 24, 24) }); };

/// `core::option::Option<generated_5515cc7a453fbe40<generated_5515cc7a453fbe40<usize, demos_follower::Place>, std::collections::btree_map::node::Node<usize, demos_follower::Place>>>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T80_Option(rt::Blob<{ const { rt::pick_layout(4, 8, 8) } }, { const { rt::pick_layout(10, 6, 8) } }, true>);
const _: () = { rt::check_layout::<T80_Option>(const { rt::pick_layout(40, 48, 64) }, const { rt::pick_layout(4, 8, 8) }); };

impl T80_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { align_of::<u64>() == 4 } { rt::put_tag(start, 4, 1, 255, true); } else { rt::put_tag(start, 8, 1, 255, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T81_generated_5515cc7a453fbe40) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T80_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { align_of::<u64>() == 4 } { match rt::tag(start, 4, 1, is_aligned) { 255 => 0, _ => 1 } } else { match rt::tag(start, 8, 1, is_aligned) { 255 => 0, _ => 1 } }
    }
}

/// `core::panicking::Location`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T82_Location(rt::Blob<{ const { rt::pick_layout(4, 8, 8) } }, { const { rt::pick_layout(3, 2, 2) } }, true>);
const _: () = { rt::check_layout::<T82_Location>(const { rt::pick_layout(12, 16, 16) }, const { rt::pick_layout(4, 8, 8) }); };

impl T82_Location {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { size_of::<usize>() == 4 } { rt::put_tag(start, 0, 4, 0, true); } else { rt::put_tag(start, 0, 8, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: *mut u8, f1: u64) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { size_of::<usize>() == 4 } { if const { align_of::<u64>() == 4 } { rt::put(start, 0, f0); rt::put(start, 4, f1); } else { rt::put(start, 4, f0); rt::put(start, 8, f1); rt::put_tag(start, 0, 4, 1, true); } } else { rt::put(start, 0, f0); rt::put(start, 8, f1); }
        it
    }

}

impl rt::Enum for T82_Location {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { if const { align_of::<u64>() == 4 } { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, _ => 1 } } else { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, _ => 1 } }
    }
}

/// `core::option::Option<generated_5515cc7a453fbe40<non_null, std::collections::btree_map::position::Path>>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T83_Option(rt::Blob<{ const { rt::pick_layout(4, 8, 8) } }, { const { rt::pick_layout(4, 3, 3) } }, true>);
const _: () = { rt::check_layout::<T83_Option>(const { rt::pick_layout(16, 24, 24) }, const { rt::pick_layout(4, 8, 8) }); };

impl T83_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { size_of::<usize>() == 4 } { rt::put_tag(start, 0, 4, 0, true); } else { rt::put_tag(start, 0, 8, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T74_generated_5515cc7a453fbe40) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T83_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, _ => 1 } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, _ => 1 } }
    }
}

/// `std::collections::btree_map::room::Spare`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T84_Spare(rt::Blob<{ 1 }, { 1 }, false>);
const _: () = { rt::check_layout::<T84_Spare>(1, 1); };

impl T84_Spare {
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

impl rt::Enum for T84_Spare {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 0 => 0, 1 => 1, 2 => 2, _ => rt::unreachable() }
    }
}

/// `generated_5515cc7a453fbe40<generated_5515cc7a453fbe40<u64, usize>, std::collections::btree_map::node::Node<u64, usize>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T87_generated_5515cc7a453fbe40 {
    pub f0: T35_generated_5515cc7a453fbe40,
    pub f1: T5_Node,
}
const _: () = { rt::check_layout::<T87_generated_5515cc7a453fbe40>(const { rt::pick_layout(36, 40, 56) }, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T87_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T87_generated_5515cc7a453fbe40, f1) == const { rt::pick_layout(12, 16, 16) }); };

/// `core::option::Option<generated_5515cc7a453fbe40<generated_5515cc7a453fbe40<u64, usize>, std::collections::btree_map::node::Node<u64, usize>>>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T86_Option(rt::Blob<{ const { rt::pick_layout(4, 8, 8) } }, { const { rt::pick_layout(9, 5, 7) } }, true>);
const _: () = { rt::check_layout::<T86_Option>(const { rt::pick_layout(36, 40, 56) }, const { rt::pick_layout(4, 8, 8) }); };

impl T86_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { size_of::<usize>() == 4 } { if const { align_of::<u64>() == 4 } { rt::put_tag(start, 12, 4, 0, true); } else { rt::put_tag(start, 16, 4, 0, true); } } else { rt::put_tag(start, 16, 8, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T87_generated_5515cc7a453fbe40) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T86_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { if const { align_of::<u64>() == 4 } { match rt::tag(start, 12, 4, is_aligned) { 0 => 0, _ => 1 } } else { match rt::tag(start, 16, 4, is_aligned) { 0 => 0, _ => 1 } } } else { match rt::tag(start, 16, 8, is_aligned) { 0 => 0, _ => 1 } }
    }
}

/// `alloc::alloc::Ledger`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T88_Ledger {
    pub f0: u8,
}
const _: () = { rt::check_layout::<T88_Ledger>(1, 1); assert!(core::mem::offset_of!(T88_Ledger, f0) == 0); };

/// `core::str::RefStr`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T89_RefStr {
    pub f0: T30_RefSlice,
}
const _: () = { rt::check_layout::<T89_RefStr>(const { rt::pick(8, 16) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T89_RefStr, f0) == 0); };

/// `generated_2ddfb47c19085556<u16, usize, std::collections::btree_map::room::Spare>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T90_generated_2ddfb47c19085556 {
    pub f0: u16,
    pub f1: usize,
    pub f2: T84_Spare,
}
const _: () = { rt::check_layout::<T90_generated_2ddfb47c19085556>(const { rt::pick(12, 24) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T90_generated_2ddfb47c19085556, f0) == 0); assert!(core::mem::offset_of!(T90_generated_2ddfb47c19085556, f1) == const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T90_generated_2ddfb47c19085556, f2) == const { rt::pick(8, 16) }); };

/// `generated_5515cc7a453fbe40<std::collections::btree_map::block::Block<usize, demos_follower::Place>, bool>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T91_generated_5515cc7a453fbe40 {
    pub f0: T7_Block,
    pub f1: bool,
}
const _: () = { rt::check_layout::<T91_generated_5515cc7a453fbe40>(const { rt::pick(8, 16) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T91_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T91_generated_5515cc7a453fbe40, f1) == const { rt::pick(4, 8) }); };

/// `core::panicking::LocationText`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T93_LocationText {
    pub f1: usize,
    pub f0: [u8; 277],
}
const _: () = { rt::check_layout::<T93_LocationText>(const { rt::pick(284, 288) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T93_LocationText, f1) == 0); assert!(core::mem::offset_of!(T93_LocationText, f0) == const { rt::pick(4, 8) }); };

/// `core::result::Result<raw_pointer, core::alloc::allocator::AllocError>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T94_Result(rt::Blob<{ const { rt::pick(4, 8) } }, { 2 }, true>);
const _: () = { rt::check_layout::<T94_Result>(const { rt::pick(8, 16) }, const { rt::pick(4, 8) }); };

impl T94_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: *mut u8) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { size_of::<usize>() == 4 } { rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 0, true); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T10_Global) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { size_of::<usize>() == 4 } { rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 1, true); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 1, true); }
        it
    }

}

impl rt::Enum for T94_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `core::option::Option<core::option::Option<usize>>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T100_Option(rt::Blob<{ const { rt::pick(4, 8) } }, { 2 }, false>);
const _: () = { rt::check_layout::<T100_Option>(const { rt::pick(8, 16) }, const { rt::pick(4, 8) }); };

impl T100_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { size_of::<usize>() == 4 } { rt::put_tag(start, 0, 4, 2, true); } else { rt::put_tag(start, 0, 8, 2, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T0_Option) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T100_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { match rt::tag(start, 0, 4, is_aligned) { 2 => 0, _ => 1 } } else { match rt::tag(start, 0, 8, is_aligned) { 2 => 0, _ => 1 } }
    }
}

/// `generated_5515cc7a453fbe40<[u8; 277], usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T101_generated_5515cc7a453fbe40 {
    pub f0: [u8; 277],
    pub f1: usize,
}
const _: () = { rt::check_layout::<T101_generated_5515cc7a453fbe40>(const { rt::pick(284, 288) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T101_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T101_generated_5515cc7a453fbe40, f1) == 280); };

/// `generated_5515cc7a453fbe40<core::option::Option<usize>, core::option::Option<usize>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T104_generated_5515cc7a453fbe40 {
    pub f0: T0_Option,
    pub f1: T0_Option,
}
const _: () = { rt::check_layout::<T104_generated_5515cc7a453fbe40>(const { rt::pick(16, 32) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T104_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T104_generated_5515cc7a453fbe40, f1) == const { rt::pick(8, 16) }); };

/// `generated_2ddfb47c19085556<[u8; 256], usize, usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T105_generated_2ddfb47c19085556 {
    pub f0: [u8; 256],
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T105_generated_2ddfb47c19085556>(const { rt::pick(264, 272) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T105_generated_2ddfb47c19085556, f0) == 0); assert!(core::mem::offset_of!(T105_generated_2ddfb47c19085556, f1) == 256); assert!(core::mem::offset_of!(T105_generated_2ddfb47c19085556, f2) == const { rt::pick(260, 264) }); };

/// `generated_5515cc7a453fbe40<[u8; 11], usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T106_generated_5515cc7a453fbe40 {
    pub f0: [u8; 11],
    pub f1: usize,
}
const _: () = { rt::check_layout::<T106_generated_5515cc7a453fbe40>(const { rt::pick(16, 24) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T106_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T106_generated_5515cc7a453fbe40, f1) == const { rt::pick(12, 16) }); };

/// `generated_5515cc7a453fbe40<usize, bool>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T107_generated_5515cc7a453fbe40 {
    pub f0: usize,
    pub f1: bool,
}
const _: () = { rt::check_layout::<T107_generated_5515cc7a453fbe40>(const { rt::pick(8, 16) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T107_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T107_generated_5515cc7a453fbe40, f1) == const { rt::pick(4, 8) }); };

/// `generated_5515cc7a453fbe40<u64, u64>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T108_generated_5515cc7a453fbe40 {
    pub f0: u64,
    pub f1: u64,
}
const _: () = { rt::check_layout::<T108_generated_5515cc7a453fbe40>(16, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T108_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T108_generated_5515cc7a453fbe40, f1) == 8); };

/// `core::option::Option<core::option::Option<u64>>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T109_Option(rt::Blob<{ const { rt::pick_layout(4, 8, 8) } }, { const { rt::pick_layout(3, 2, 2) } }, false>);
const _: () = { rt::check_layout::<T109_Option>(const { rt::pick_layout(12, 16, 16) }, const { rt::pick_layout(4, 8, 8) }); };

impl T109_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { align_of::<u64>() == 4 } { rt::put_tag(start, 0, 4, 2, true); } else { rt::put_tag(start, 0, 8, 2, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T41_Option) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T109_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { if const { align_of::<u64>() == 4 } { match rt::tag(start, 0, 4, is_aligned) { 2 => 0, _ => 1 } } else { match rt::tag(start, 0, 8, false) { 2 => 0, _ => 1 } } } else { match rt::tag(start, 0, 8, is_aligned) { 2 => 0, _ => 1 } }
    }
}

/// `demos_follower::new`
pub unsafe fn f0_new(mut _0: T0_Option, mut _1: usize) -> T1_Scheduler {
    let mut _2: T1_Scheduler;
    let mut _3: usize;
    let mut _4: T0_Option;
    let mut _5: T2_BTreeMap;
    let mut _6: T2_BTreeMap;
    let mut _7: T2_BTreeMap;
    _4 = _0;
    _3 = f15_unwrap_or(_4, { const WORD: usize = rt::word(18446744073709551615u64); WORD });
    _5 = f16_new();
    _6 = f16_new();
    _7 = f16_new();
    _2 = T1_Scheduler { f0: _3, f1: _1, f2: 0usize, f3: 0u64, f4: 0u64, f5: false, f6: _5, f7: _6, f8: _7 };
    return _2;
}

/// `demos_follower::step`
pub unsafe fn f1_step(mut _0: *mut u8, mut _1: usize, mut _2: T20_Event) -> T21_Effects {
    let mut _3: T21_Effects;
    let mut _4: T32_Option;
    let mut _5: bool;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: usize;
    let mut _9: *mut u8;
    let mut _10: usize;
    let mut _11: T32_Option;
    let mut _12: u64;
    let mut _13: u64;
    let mut _14: T31_Plan;
    let mut _15: *mut u8;
    let mut _16: ();
    let mut _17: T31_Plan;
    let mut _18: T22_Action;
    let mut _19: bool;
    let mut _20: *mut u8;
    {
        let mut storage = core::mem::MaybeUninit::<T31_Plan>::uninit();
        _6 = (&raw mut storage).cast::<u8>();
        _7 = _0.wrapping_add(const { rt::pick_layout(32, 36, 48) });
        _4 = f18_get(_7, _1);
        _9 = _0.wrapping_add(const { rt::pick_layout(32, 36, 48) });
        _8 = f19_len(_9);
        _10 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
        _5 = _8 == _10;
        _11 = _4;
        _12 = _0.wrapping_add(const { rt::pick_layout(12, 16, 24) }).cast::<u64>().read();
        _13 = _0.wrapping_add(const { rt::pick_layout(20, 24, 32) }).cast::<u64>().read();
        _14 = f20_decide(_11, _12, _13, _5, _2);
        _6.cast::<T31_Plan>().write(_14);
        _15 = _0;
        _17 = _6.cast::<T31_Plan>().read();
        _16 = f21_commit(_15, _1, _4, _17);
        _18 = _6.wrapping_add(const { rt::pick_layout(28, 32, 32) }).cast::<T22_Action>().read();
        _20 = _6;
        _19 = f22_is_none(_20);
        _3 = T21_Effects { f0: _18, f1: _19 };
    }
    return _3;
}

/// `demos_follower::admit`
pub unsafe fn f2_admit(mut _0: *mut u8) -> T24_Option {
    let mut _1: T24_Option;
    let mut _2: u64;
    let mut _3: usize;
    let mut _4: T31_Plan;
    let mut _5: bool;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: T24_Option;
    let mut _9: T35_generated_5515cc7a453fbe40;
    let mut _10: T36_Option;
    let mut _11: *mut u8;
    let mut _12: T35_generated_5515cc7a453fbe40;
    let mut _13: T24_Option;
    let mut _14: T32_Option;
    let mut _15: T33_Place;
    let mut _16: T34_Next;
    let mut _17: T22_Action;
    let mut _18: u64;
    let mut _19: u64;
    let mut _21: *mut u8;
    let mut _22: T32_Option;
    let mut _23: T33_Place;
    let mut _24: T31_Plan;
    let mut _25: ();
    let mut _26: T25_Admission;
    let mut _30: u32;
    _6 = _0.wrapping_add(const { rt::pick(8, 16) }).cast::<usize>().read();
    _7 = _0.cast::<usize>().read();
    _5 = _6 == _7;
    if _5 {
        _8 = T24_Option::v0();
        return _8;
    }
    _11 = _0.wrapping_add(const { rt::pick_layout(64, 68, 104) });
    _10 = f23_front(_11);
    _30 = rt::Enum::variant_of(&_10);
    match _30 as u32 {
        1 => {
            _12 = rt::field::<_, T35_generated_5515cc7a453fbe40>(&_10, 1, const { rt::pick_layout(4, 8, 8) });
            _9 = _12;
        }
        0 => {
            _13 = T24_Option::v0();
            return _13;
        }
        _ => {
            rt::unreachable();
        }
    }
    _2 = _9.f0;
    _3 = _9.f1;
    _16 = T34_Next::v0();
    _15 = T33_Place::v0(_16);
    _14 = T32_Option::v1(_15);
    _17 = T22_Action::v1();
    _18 = _0.wrapping_add(const { rt::pick_layout(12, 16, 24) }).cast::<u64>().read();
    _19 = _0.wrapping_add(const { rt::pick_layout(20, 24, 32) }).cast::<u64>().read();
    _4 = T31_Plan { f0: _14, f1: _17, f2: _18, f3: _19, f4: false };
    _23 = T33_Place::v1(_2);
    _22 = T32_Option::v1(_23);
    _24 = _4;
    _21 = _0;
    _25 = f21_commit(_21, _3, _22, _24);
    _26 = T25_Admission { f0: _3, f1: _2 };
    _1 = T24_Option::v1(_26);
    return _1;
}

/// `demos_follower::evict_if_full`
pub unsafe fn f3_evict_if_full(mut _0: *mut u8) -> T24_Option {
    let mut _1: T24_Option;
    let mut _2: u64;
    let mut _3: usize;
    let mut _4: T31_Plan;
    let mut _5: bool;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: usize;
    let mut _9: T24_Option;
    let mut _10: T35_generated_5515cc7a453fbe40;
    let mut _11: T36_Option;
    let mut _12: *mut u8;
    let mut _13: T35_generated_5515cc7a453fbe40;
    let mut _14: T24_Option;
    let mut _15: T32_Option;
    let mut _16: T22_Action;
    let mut _17: u64;
    let mut _18: u64;
    let mut _20: *mut u8;
    let mut _21: T32_Option;
    let mut _22: T33_Place;
    let mut _23: T31_Plan;
    let mut _24: ();
    let mut _25: T25_Admission;
    let mut _29: u32;
    _7 = _0.wrapping_add(const { rt::pick_layout(32, 36, 48) });
    _6 = f19_len(_7);
    _8 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
    _5 = _6 < _8;
    if _5 {
        _9 = T24_Option::v0();
        return _9;
    }
    _12 = _0.wrapping_add(const { rt::pick_layout(96, 100, 160) });
    _11 = f23_front(_12);
    _29 = rt::Enum::variant_of(&_11);
    match _29 as u32 {
        1 => {
            _13 = rt::field::<_, T35_generated_5515cc7a453fbe40>(&_11, 1, const { rt::pick_layout(4, 8, 8) });
            _10 = _13;
        }
        0 => {
            _14 = T24_Option::v0();
            return _14;
        }
        _ => {
            rt::unreachable();
        }
    }
    _2 = _10.f0;
    _3 = _10.f1;
    _15 = T32_Option::v0();
    _16 = T22_Action::v3();
    _17 = _0.wrapping_add(const { rt::pick_layout(12, 16, 24) }).cast::<u64>().read();
    _18 = _0.wrapping_add(const { rt::pick_layout(20, 24, 32) }).cast::<u64>().read();
    _4 = T31_Plan { f0: _15, f1: _16, f2: _17, f3: _18, f4: false };
    _22 = T33_Place::v2(_2);
    _21 = T32_Option::v1(_22);
    _23 = _4;
    _20 = _0;
    _24 = f21_commit(_20, _3, _21, _23);
    _25 = T25_Admission { f0: _3, f1: _2 };
    _1 = T24_Option::v1(_25);
    return _1;
}

/// `demos_follower::drain`
pub unsafe fn f4_drain(mut _0: *mut u8) -> T28_Option {
    let mut _1: T28_Option;
    let mut _2: usize;
    let mut _3: T21_Effects;
    let mut _4: T37_generated_5515cc7a453fbe40;
    let mut _5: T38_Option;
    let mut _6: *mut u8;
    let mut _7: T37_generated_5515cc7a453fbe40;
    let mut _8: T28_Option;
    let mut _10: *mut u8;
    let mut _11: T20_Event;
    let mut _12: T29_Departing;
    let mut _13: T22_Action;
    let mut _14: *mut u8;
    let mut _17: u32;
    _6 = _0.wrapping_add(const { rt::pick_layout(32, 36, 48) });
    _5 = f24_first_key_value(_6);
    _17 = rt::Enum::variant_of(&_5);
    match _17 as u32 {
        1 => {
            _7 = rt::field::<_, T37_generated_5515cc7a453fbe40>(&_5, 1, 0);
            _4 = _7;
        }
        0 => {
            _8 = T28_Option::v0();
            return _8;
        }
        _ => {
            rt::unreachable();
        }
    }
    _14 = _4.f0;
    _2 = _14.cast::<usize>().read();
    _11 = T20_Event::v4();
    _10 = _0;
    _3 = f1_step(_10, _2, _11);
    _13 = _3.f0;
    _12 = T29_Departing { f0: _2, f1: _13 };
    _1 = T28_Option::v1(_12);
    return _1;
}

/// `demos_follower::overflowed`
pub unsafe fn f5_overflowed(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    _1 = _0.wrapping_add(const { rt::pick_layout(28, 32, 40) }).cast::<bool>().read();
    return _1;
}

/// `demos_follower::needs_rescan`
pub unsafe fn f6_needs_rescan(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: *mut u8;
    'b0: {
        'b1: {
            _2 = _0.wrapping_add(const { rt::pick_layout(28, 32, 40) }).cast::<bool>().read();
            if _2 {
            } else {
                break 'b1;
            }
            'b2: {
                'b3: {
                    _6 = _0.wrapping_add(const { rt::pick_layout(32, 36, 48) });
                    _5 = f19_len(_6);
                    _7 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                    _3 = _5 < _7;
                    if _3 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _9 = _0.wrapping_add(const { rt::pick_layout(96, 100, 160) });
                _8 = f19_len(_9);
                _4 = _8 > 0usize;
                if _4 {
                } else {
                    break 'b1;
                }
            }
            _1 = true;
            break 'b0;
        }
        _1 = false;
    }
    return _1;
}

/// `demos_follower::clear_overflow`
pub unsafe fn f7_clear_overflow(mut _0: *mut u8) -> () {
    _0.wrapping_add(const { rt::pick_layout(28, 32, 40) }).cast::<bool>().write(false);
    return ();
}

/// `demos_follower::mark_overflow`
pub unsafe fn f8_mark_overflow(mut _0: *mut u8) -> () {
    _0.wrapping_add(const { rt::pick_layout(28, 32, 40) }).cast::<bool>().write(true);
    return ();
}

/// `demos_follower::reject_if_full`
pub unsafe fn f9_reject_if_full(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: *mut u8;
    'b0: {
        'b1: {
            _5 = _0.wrapping_add(const { rt::pick_layout(32, 36, 48) });
            _4 = f19_len(_5);
            _6 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
            _2 = _4 == _6;
            if _2 {
            } else {
                break 'b1;
            }
            _8 = _0.wrapping_add(const { rt::pick_layout(96, 100, 160) });
            _7 = f19_len(_8);
            _3 = _7 == 0usize;
            if _3 {
            } else {
                break 'b1;
            }
            _0.wrapping_add(const { rt::pick_layout(28, 32, 40) }).cast::<bool>().write(true);
            return true;
        }
    }
    _1 = false;
    return _1;
}

/// `demos_follower::tracked`
pub unsafe fn f10_tracked(mut _0: *mut u8) -> usize {
    let mut _1: usize;
    let mut _2: *mut u8;
    _2 = _0.wrapping_add(const { rt::pick_layout(32, 36, 48) });
    _1 = f19_len(_2);
    return _1;
}

/// `demos_follower::waiting`
pub unsafe fn f11_waiting(mut _0: *mut u8) -> usize {
    let mut _1: usize;
    let mut _2: *mut u8;
    _2 = _0.wrapping_add(const { rt::pick_layout(64, 68, 104) });
    _1 = f19_len(_2);
    return _1;
}

/// `demos_follower::finished`
pub unsafe fn f12_finished(mut _0: *mut u8) -> usize {
    let mut _1: usize;
    let mut _2: *mut u8;
    _2 = _0.wrapping_add(const { rt::pick_layout(96, 100, 160) });
    _1 = f19_len(_2);
    return _1;
}

/// `demos_follower::cases::follower_cases`
pub unsafe fn f13_follower_cases(mut _0: T30_RefSlice) -> u64 {
    let mut _1: u64;
    let mut _2: *mut u8;
    let mut _3: u64;
    let mut _4: usize;
    let mut _5: T0_Option;
    let mut _6: T1_Scheduler;
    let mut _7: T39_Iter;
    let mut _8: *mut u8;
    let mut _9: T40_Option;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: u8;
    let mut _13: u8;
    let mut _14: usize;
    let mut _15: usize;
    let mut _16: u8;
    let mut _17: usize;
    let mut _18: usize;
    let mut _19: u8;
    let mut _20: u64;
    let mut _21: u64;
    let mut _22: T21_Effects;
    let mut _23: *mut u8;
    let mut _24: T20_Event;
    let mut _25: u64;
    let mut _26: u64;
    let mut _27: T21_Effects;
    let mut _28: *mut u8;
    let mut _29: T20_Event;
    let mut _30: u64;
    let mut _31: u64;
    let mut _32: T21_Effects;
    let mut _33: *mut u8;
    let mut _34: T20_Event;
    let mut _35: u64;
    let mut _36: u64;
    let mut _37: T21_Effects;
    let mut _38: *mut u8;
    let mut _39: T20_Event;
    let mut _40: u64;
    let mut _41: u64;
    let mut _42: T21_Effects;
    let mut _43: *mut u8;
    let mut _44: T20_Event;
    let mut _45: u64;
    let mut _46: u64;
    let mut _47: T21_Effects;
    let mut _48: *mut u8;
    let mut _49: T20_Event;
    let mut _50: u64;
    let mut _51: u64;
    let mut _52: T21_Effects;
    let mut _53: *mut u8;
    let mut _54: T20_Event;
    let mut _55: T24_Option;
    let mut _56: *mut u8;
    let mut _57: u64;
    let mut _58: T25_Admission;
    let mut _59: u64;
    let mut _60: u64;
    let mut _61: u64;
    let mut _62: u64;
    let mut _63: usize;
    let mut _64: u64;
    let mut _65: u64;
    let mut _66: u64;
    let mut _67: T24_Option;
    let mut _68: *mut u8;
    let mut _69: u64;
    let mut _70: T25_Admission;
    let mut _71: u64;
    let mut _72: u64;
    let mut _73: u64;
    let mut _74: u64;
    let mut _75: usize;
    let mut _76: u64;
    let mut _77: u64;
    let mut _78: u64;
    let mut _79: T28_Option;
    let mut _80: *mut u8;
    let mut _81: u64;
    let mut _82: T29_Departing;
    let mut _83: u64;
    let mut _84: u64;
    let mut _85: u64;
    let mut _86: u64;
    let mut _87: usize;
    let mut _88: u64;
    let mut _89: u64;
    let mut _90: u64;
    let mut _91: T22_Action;
    let mut _92: u64;
    let mut _93: u64;
    let mut _94: u64;
    let mut _95: bool;
    let mut _96: *mut u8;
    let mut _97: *mut u8;
    let mut _98: ();
    let mut _99: u64;
    let mut _100: *mut u8;
    let mut _101: ();
    let mut _102: u64;
    let mut _103: T0_Option;
    let mut _104: usize;
    let mut _105: bool;
    let mut _106: usize;
    let mut _107: usize;
    let mut _108: bool;
    let mut _109: T1_Scheduler;
    let mut _110: u64;
    let mut _111: u64;
    let mut _112: u64;
    let mut _113: u64;
    let mut _114: usize;
    let mut _115: usize;
    let mut _116: usize;
    let mut _117: usize;
    let mut _118: bool;
    let mut _119: usize;
    let mut _120: usize;
    let mut _121: usize;
    let mut _122: usize;
    let mut _123: usize;
    let mut _124: u64;
    let mut _125: u64;
    let mut _126: T21_Effects;
    let mut _127: *mut u8;
    let mut _128: T20_Event;
    let mut _129: usize;
    let mut _130: usize;
    let mut _131: usize;
    let mut _132: usize;
    let mut _133: bool;
    let mut _134: usize;
    let mut _135: usize;
    let mut _136: T24_Option;
    let mut _137: *mut u8;
    let mut _138: T25_Admission;
    let mut _139: u64;
    let mut _140: u64;
    let mut _141: u64;
    let mut _142: u64;
    let mut _143: usize;
    let mut _144: u64;
    let mut _145: u64;
    let mut _146: u64;
    let mut _147: T21_Effects;
    let mut _148: *mut u8;
    let mut _149: usize;
    let mut _150: T20_Event;
    let mut _151: usize;
    let mut _152: usize;
    let mut _153: usize;
    let mut _154: usize;
    let mut _155: bool;
    let mut _156: usize;
    let mut _157: usize;
    let mut _158: usize;
    let mut _159: usize;
    let mut _160: usize;
    let mut _161: u64;
    let mut _162: u64;
    let mut _163: T21_Effects;
    let mut _164: *mut u8;
    let mut _165: T20_Event;
    let mut _166: u64;
    let mut _167: u64;
    let mut _168: *mut u8;
    let mut _169: bool;
    let mut _170: usize;
    let mut _171: usize;
    let mut _172: usize;
    let mut _173: usize;
    let mut _174: usize;
    let mut _175: usize;
    let mut _176: bool;
    let mut _177: usize;
    let mut _178: usize;
    let mut _179: T28_Option;
    let mut _180: *mut u8;
    let mut _181: T29_Departing;
    let mut _182: u64;
    let mut _183: u64;
    let mut _184: u64;
    let mut _185: usize;
    let mut _186: u64;
    let mut _187: u64;
    let mut _188: u64;
    let mut _189: T22_Action;
    let mut _190: u64;
    let mut _191: *mut u8;
    let mut _192: *mut u8;
    let mut _195: u32;
    let mut _196: ();
    {
        let mut storage = core::mem::MaybeUninit::<T1_Scheduler>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _5 = T0_Option::v1(3usize);
        _6 = f0_new(_5, 24usize);
        _2.cast::<T1_Scheduler>().write(_6);
        _3 = 14695981039346656037u64;
        _4 = 0usize;
        _7 = f26_into_iter(_0);
        'b0: {
            'b1: {
                {
                    let mut storage = core::mem::MaybeUninit::<T39_Iter>::uninit();
                    _8 = (&raw mut storage).cast::<u8>();
                    _8.cast::<T39_Iter>().write(_7);
                    'b2: {
                        'l3: loop {
                            _10 = _8;
                            _9 = f27_next(_10);
                            _195 = rt::Enum::variant_of(&_9);
                            match _195 as u32 {
                                1 => {
                                    _11 = rt::field::<_, *mut u8>(&_9, 1, 0);
                                    _12 = _11.read();
                                    _13 = _12 & 15u8;
                                    _16 = rt::Int::shr(_12, 4i32 as u64);
                                    _14 = _16 as usize;
                                    _17 = f28_wrapping_add(_14, _4);
                                    _15 = rt::Int::rem(_17, 28usize);
                                    _18 = f28_wrapping_add(_4, 1usize);
                                    _4 = _18;
                                    _19 = _13;
                                    match _19 as u8 {
                                        0 => {
                                            _21 = _3;
                                            _23 = _2;
                                            _24 = T20_Event::v0();
                                            _22 = f1_step(_23, _15, _24);
                                            _20 = f29_fold_fx(_21, _22);
                                            _3 = _20;
                                        }
                                        1 => {
                                            _26 = _3;
                                            _28 = _2;
                                            _29 = T20_Event::v1();
                                            _27 = f1_step(_28, _15, _29);
                                            _25 = f29_fold_fx(_26, _27);
                                            _3 = _25;
                                        }
                                        2 => {
                                            _31 = _3;
                                            _33 = _2;
                                            _34 = T20_Event::v2();
                                            _32 = f1_step(_33, _15, _34);
                                            _30 = f29_fold_fx(_31, _32);
                                            _3 = _30;
                                        }
                                        3 => {
                                            _36 = _3;
                                            _38 = _2;
                                            _39 = T20_Event::v3(true);
                                            _37 = f1_step(_38, _15, _39);
                                            _35 = f29_fold_fx(_36, _37);
                                            _3 = _35;
                                        }
                                        4 => {
                                            _41 = _3;
                                            _43 = _2;
                                            _44 = T20_Event::v3(false);
                                            _42 = f1_step(_43, _15, _44);
                                            _40 = f29_fold_fx(_41, _42);
                                            _3 = _40;
                                        }
                                        5 => {
                                            _46 = _3;
                                            _48 = _2;
                                            _49 = T20_Event::v5();
                                            _47 = f1_step(_48, _15, _49);
                                            _45 = f29_fold_fx(_46, _47);
                                            _3 = _45;
                                        }
                                        6 => {
                                            _51 = _3;
                                            _53 = _2;
                                            _54 = T20_Event::v4();
                                            _52 = f1_step(_53, _15, _54);
                                            _50 = f29_fold_fx(_51, _52);
                                            _3 = _50;
                                        }
                                        7 | 8 => {
                                            _56 = _2;
                                            _55 = f2_admit(_56);
                                            _195 = rt::Enum::variant_of(&_55);
                                            match _195 as u32 {
                                                0 => {
                                                    _57 = f30_fold(_3, 10u64);
                                                    _3 = _57;
                                                }
                                                1 => {
                                                    _58 = rt::field::<_, T25_Admission>(&_55, 1, const { rt::pick_layout(4, 8, 8) });
                                                    _59 = f30_fold(_3, 11u64);
                                                    _3 = _59;
                                                    _61 = _3;
                                                    _63 = _58.f0;
                                                    _62 = _63 as u64;
                                                    _60 = f30_fold(_61, _62);
                                                    _3 = _60;
                                                    _65 = _3;
                                                    _66 = _58.f1;
                                                    _64 = f30_fold(_65, _66);
                                                    _3 = _64;
                                                }
                                                _ => {
                                                    rt::unreachable();
                                                }
                                            }
                                        }
                                        9 => {
                                            _68 = _2;
                                            _67 = f3_evict_if_full(_68);
                                            _195 = rt::Enum::variant_of(&_67);
                                            match _195 as u32 {
                                                0 => {
                                                    _69 = f30_fold(_3, 20u64);
                                                    _3 = _69;
                                                }
                                                1 => {
                                                    _70 = rt::field::<_, T25_Admission>(&_67, 1, const { rt::pick_layout(4, 8, 8) });
                                                    _71 = f30_fold(_3, 21u64);
                                                    _3 = _71;
                                                    _73 = _3;
                                                    _75 = _70.f0;
                                                    _74 = _75 as u64;
                                                    _72 = f30_fold(_73, _74);
                                                    _3 = _72;
                                                    _77 = _3;
                                                    _78 = _70.f1;
                                                    _76 = f30_fold(_77, _78);
                                                    _3 = _76;
                                                }
                                                _ => {
                                                    rt::unreachable();
                                                }
                                            }
                                        }
                                        10 => {
                                            _80 = _2;
                                            _79 = f4_drain(_80);
                                            _195 = rt::Enum::variant_of(&_79);
                                            match _195 as u32 {
                                                0 => {
                                                    _81 = f30_fold(_3, 30u64);
                                                    _3 = _81;
                                                }
                                                1 => {
                                                    _82 = rt::field::<_, T29_Departing>(&_79, 1, 0);
                                                    _83 = f30_fold(_3, 31u64);
                                                    _3 = _83;
                                                    _85 = _3;
                                                    _87 = _82.f0;
                                                    _86 = _87 as u64;
                                                    _84 = f30_fold(_85, _86);
                                                    _3 = _84;
                                                    _89 = _3;
                                                    _91 = _82.f1;
                                                    _90 = f31_action_tag(_91);
                                                    _88 = f30_fold(_89, _90);
                                                    _3 = _88;
                                                }
                                                _ => {
                                                    rt::unreachable();
                                                }
                                            }
                                        }
                                        11 => {
                                            _93 = _3;
                                            _96 = _2;
                                            _95 = f9_reject_if_full(_96);
                                            if _95 {
                                                _94 = 41u64;
                                            } else {
                                                _94 = 40u64;
                                            }
                                            _92 = f30_fold(_93, _94);
                                            _3 = _92;
                                        }
                                        12 => {
                                            _97 = _2;
                                            _98 = f8_mark_overflow(_97);
                                            _99 = f30_fold(_3, 50u64);
                                            _3 = _99;
                                        }
                                        13 => {
                                            _100 = _2;
                                            _101 = f7_clear_overflow(_100);
                                            _102 = f30_fold(_3, 60u64);
                                            _3 = _102;
                                        }
                                        14 => {
                                            _106 = rt::Int::rem(_14, 3usize);
                                            _105 = _106 == 0usize;
                                            if _105 {
                                                _103 = T0_Option::v0();
                                            } else {
                                                _107 = rt::Int::rem(_14, 4usize);
                                                _103 = T0_Option::v1(_107);
                                            }
                                            _108 = _14 == 0usize;
                                            if _108 {
                                                _104 = 0usize;
                                            } else {
                                                _104 = f28_wrapping_add(4usize, _14);
                                            }
                                            _109 = f0_new(_103, _104);
                                            _192 = _2;
                                            _196 = f14_drop(_192);
                                            _2.cast::<T1_Scheduler>().write(_109);
                                            _111 = _3;
                                            _113 = _14 as u64;
                                            _112 = f32_wrapping_add(70u64, _113);
                                            _110 = f30_fold(_111, _112);
                                            _3 = _110;
                                        }
                                        _ => {
                                            _114 = 0usize;
                                            'b4: {
                                                'b5: {
                                                    _115 = _114;
                                                    _116 = 16usize;
                                                    'b6: {
                                                        'b7: {
                                                            _117 = _116;
                                                            'b8: {
                                                                'l9: loop {
                                                                    _118 = _115 < _117;
                                                                    if _118 {
                                                                        _119 = _115;
                                                                        _120 = _115.wrapping_add(1usize);
                                                                        _115 = _120;
                                                                        _123 = f33_wrapping_mul(_119, 3usize);
                                                                        _122 = f28_wrapping_add(_123, _14);
                                                                        _121 = rt::Int::rem(_122, 24usize);
                                                                        _125 = _3;
                                                                        _127 = _2;
                                                                        _128 = T20_Event::v0();
                                                                        _126 = f1_step(_127, _121, _128);
                                                                        _124 = f29_fold_fx(_125, _126);
                                                                        _3 = _124;
                                                                    } else {
                                                                        break 'b8;
                                                                    }
                                                                }
                                                            }
                                                            break 'b6;
                                                        }
                                                    }
                                                    break 'b4;
                                                }
                                            }
                                            _129 = 0usize;
                                            'b10: {
                                                'b11: {
                                                    _130 = _129;
                                                    _131 = 4usize;
                                                    'b12: {
                                                        'b13: {
                                                            _132 = _131;
                                                            'b14: {
                                                                'l15: loop {
                                                                    _133 = _130 < _132;
                                                                    if _133 {
                                                                        _134 = _130;
                                                                        _135 = _130.wrapping_add(1usize);
                                                                        _130 = _135;
                                                                        'b16: {
                                                                            'b17: {
                                                                                _137 = _2;
                                                                                _136 = f2_admit(_137);
                                                                                _195 = rt::Enum::variant_of(&_136);
                                                                                match _195 as u32 {
                                                                                    1 => {
                                                                                    }
                                                                                    _ => {
                                                                                        break 'b17;
                                                                                    }
                                                                                }
                                                                                _138 = rt::field::<_, T25_Admission>(&_136, 1, const { rt::pick_layout(4, 8, 8) });
                                                                                _140 = _3;
                                                                                _143 = _138.f0;
                                                                                _142 = _143 as u64;
                                                                                _144 = _138.f1;
                                                                                _141 = _142 ^ _144;
                                                                                _139 = f30_fold(_140, _141);
                                                                                _3 = _139;
                                                                                _146 = _3;
                                                                                _148 = _2;
                                                                                _149 = _138.f0;
                                                                                _150 = T20_Event::v2();
                                                                                _147 = f1_step(_148, _149, _150);
                                                                                _145 = f29_fold_fx(_146, _147);
                                                                                _3 = _145;
                                                                                break 'b16;
                                                                            }
                                                                        }
                                                                    } else {
                                                                        break 'b14;
                                                                    }
                                                                }
                                                            }
                                                            break 'b12;
                                                        }
                                                    }
                                                    break 'b10;
                                                }
                                            }
                                            _151 = 0usize;
                                            'b18: {
                                                'b19: {
                                                    _152 = _151;
                                                    _153 = 6usize;
                                                    'b20: {
                                                        'b21: {
                                                            _154 = _153;
                                                            'b22: {
                                                                'l23: loop {
                                                                    _155 = _152 < _154;
                                                                    if _155 {
                                                                        _156 = _152;
                                                                        _157 = _152.wrapping_add(1usize);
                                                                        _152 = _157;
                                                                        _160 = f33_wrapping_mul(_156, 2usize);
                                                                        _159 = f28_wrapping_add(_160, _14);
                                                                        _158 = rt::Int::rem(_159, 24usize);
                                                                        _162 = _3;
                                                                        _164 = _2;
                                                                        _165 = T20_Event::v1();
                                                                        _163 = f1_step(_164, _158, _165);
                                                                        _161 = f29_fold_fx(_162, _163);
                                                                        _3 = _161;
                                                                    } else {
                                                                        break 'b22;
                                                                    }
                                                                }
                                                            }
                                                            break 'b20;
                                                        }
                                                    }
                                                    break 'b18;
                                                }
                                            }
                                        }
                                    }
                                    _167 = _3;
                                    _168 = _2;
                                    _166 = f34_fold_state(_167, _168);
                                    _3 = _166;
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
                    _192 = _8;
                    _196 = f35_drop(_192);
                }
                break 'b0;
            }
        }
        _171 = f36_len(_0);
        _170 = rt::Int::rem(_171, 2usize);
        _169 = _170 == 1usize;
        if _169 {
            _172 = 0usize;
            'b24: {
                'b25: {
                    _173 = _172;
                    _174 = 32usize;
                    'b26: {
                        'b27: {
                            _175 = _174;
                            'b28: {
                                'l29: loop {
                                    _176 = _173 < _175;
                                    if _176 {
                                        _177 = _173;
                                        _178 = _173.wrapping_add(1usize);
                                        _173 = _178;
                                        _180 = _2;
                                        _179 = f4_drain(_180);
                                        _195 = rt::Enum::variant_of(&_179);
                                        match _195 as u32 {
                                            0 => {
                                                break 'b28;
                                            }
                                            1 => {
                                                _181 = rt::field::<_, T29_Departing>(&_179, 1, 0);
                                                _183 = _3;
                                                _185 = _181.f0;
                                                _184 = _185 as u64;
                                                _182 = f30_fold(_183, _184);
                                                _3 = _182;
                                                _187 = _3;
                                                _189 = _181.f1;
                                                _188 = f31_action_tag(_189);
                                                _186 = f30_fold(_187, _188);
                                                _3 = _186;
                                            }
                                            _ => {
                                                rt::unreachable();
                                            }
                                        }
                                    } else {
                                        break 'b28;
                                    }
                                }
                            }
                            break 'b26;
                        }
                    }
                    break 'b24;
                }
            }
        }
        _190 = _3;
        _191 = _2;
        _1 = f34_fold_state(_190, _191);
        _192 = _2;
        _196 = f14_drop(_192);
    }
    return _1;
}

/// `demos_follower::Scheduler::impl-Drop::drop`
#[inline]
pub unsafe fn f14_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0.wrapping_add(const { rt::pick_layout(32, 36, 48) });
    _5 = f37_drop(_1);
    _1 = _0.wrapping_add(const { rt::pick_layout(64, 68, 104) });
    _5 = f38_drop(_1);
    _1 = _0.wrapping_add(const { rt::pick_layout(96, 100, 160) });
    _5 = f38_drop(_1);
    return ();
}

/// `core::option::impl-Option-T-2::unwrap_or<usize, impl core::ops::impl-Drop-for-T<usize>>`
#[inline]
pub unsafe fn f15_unwrap_or(mut _0: T0_Option, mut _1: usize) -> usize {
    let mut _2: *mut u8;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: ();
    let mut _6: bool;
    let mut _7: *mut u8;
    let mut _10: u32;
    let mut _11: ();
    {
        let mut storage = core::mem::MaybeUninit::<T0_Option>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _6 = false;
        _2.cast::<T0_Option>().write(_0);
        _6 = true;
        _10 = <T0_Option as rt::Enum>::variant(_2, true);
        match _10 as u32 {
            1 => {
                _6 = false;
                _4 = _2.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                _5 = f39_drop(_1);
                _3 = _4;
            }
            0 => {
                _3 = _1;
            }
            _ => {
                rt::unreachable();
            }
        }
        if _6 {
            _7 = _2;
            _11 = f40_drop(_7);
        }
        _6 = false;
        return _3;
    }
    rt::unreachable()
}

/// `std::collections::btree_map::impl-BTreeMap-K-V::new<usize, demos_follower::Place, impl core::cmp::scalars::impl-Ord-for-usize>`
/// `std::collections::btree_map::impl-BTreeMap-K-V::new<u64, usize, impl core::cmp::scalars::impl-Ord-for-u64>`
#[inline]
pub unsafe fn f16_new() -> T2_BTreeMap {
    let mut _0: T2_BTreeMap;
    let mut _1: T3_Sorted;
    let mut _2: T4_RawMap;
    _2 = f41_new();
    _1 = T3_Sorted { f0: _2 };
    _0 = T2_BTreeMap { f0: _1 };
    return _0;
}

/// `demos_follower::get`
pub unsafe fn f18_get(mut _0: *mut u8, mut _1: usize) -> T32_Option {
    let mut _2: *mut u8;
    let mut _3: T32_Option;
    let mut _4: T40_Option;
    let mut _5: *mut u8;
    {
        let mut storage = core::mem::MaybeUninit::<usize>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<usize>().write(_1);
        _5 = _2;
        _4 = f43_get(_0, _5);
        _3 = f44_copied(_4);
        return _3;
    }
    rt::unreachable()
}

/// `std::collections::btree_map::impl-BTreeMap-K-V::len<usize, demos_follower::Place, impl core::cmp::scalars::impl-Ord-for-usize>`
/// `std::collections::btree_map::impl-BTreeMap-K-V::len<u64, usize, impl core::cmp::scalars::impl-Ord-for-u64>`
#[inline]
pub unsafe fn f19_len(mut _0: *mut u8) -> usize {
    let mut _1: usize;
    let mut _2: *mut u8;
    _2 = _0;
    _1 = f45_len(_2);
    return _1;
}

/// `demos_follower::decide`
pub unsafe fn f20_decide(mut _0: T32_Option, mut _1: u64, mut _2: u64, mut _3: bool, mut _4: T20_Event) -> T31_Plan {
    let mut _5: *mut u8;
    let mut _6: T31_Plan;
    let mut _7: T32_Option;
    let mut _8: T22_Action;
    let mut _9: T34_Next;
    let mut _10: bool;
    let mut _11: T22_Action;
    let mut _12: T23_Reason;
    let mut _13: T32_Option;
    let mut _14: T33_Place;
    let mut _15: T34_Next;
    let mut _16: T31_Plan;
    let mut _17: T32_Option;
    let mut _18: T22_Action;
    let mut _19: T31_Plan;
    let mut _20: T32_Option;
    let mut _21: T22_Action;
    let mut _22: T31_Plan;
    let mut _23: T32_Option;
    let mut _24: T22_Action;
    let mut _25: T32_Option;
    let mut _26: T33_Place;
    let mut _27: T34_Next;
    let mut _28: T31_Plan;
    let mut _29: T32_Option;
    let mut _30: T22_Action;
    let mut _31: T31_Plan;
    let mut _32: T32_Option;
    let mut _33: T22_Action;
    let mut _34: T32_Option;
    let mut _35: T34_Next;
    let mut _36: bool;
    let mut _37: T22_Action;
    let mut _38: T23_Reason;
    let mut _39: bool;
    let mut _40: T32_Option;
    let mut _41: T33_Place;
    let mut _42: T34_Next;
    let mut _43: T22_Action;
    let mut _44: T31_Plan;
    let mut _45: T32_Option;
    let mut _46: T31_Plan;
    let mut _47: T32_Option;
    let mut _48: T22_Action;
    let mut _49: T32_Option;
    let mut _50: T33_Place;
    let mut _51: T34_Next;
    let mut _52: T22_Action;
    let mut _53: bool;
    let mut _54: bool;
    let mut _55: T31_Plan;
    let mut _56: T32_Option;
    let mut _57: T22_Action;
    let mut _58: T32_Option;
    let mut _62: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T32_Option>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _5.cast::<T32_Option>().write(_0);
        _7 = _5.cast::<T32_Option>().read();
        _8 = T22_Action::v0();
        _62 = rt::Enum::variant_of(&_4);
        match _62 as u32 {
            0 => {
                _62 = <T32_Option as rt::Enum>::variant(_5, true);
                match _62 as u32 {
                    1 => {
                        _62 = <T33_Place as rt::Enum>::variant(_5, true);
                        match _62 as u32 {
                            0 => {
                                _9 = _5.wrapping_add(1).cast::<T34_Next>().read();
                                _62 = rt::Enum::variant_of(&_9);
                                match _62 as u32 {
                                    0 => {
                                        _10 = true;
                                    }
                                    _ => {
                                        _10 = false;
                                    }
                                }
                                if _10 {
                                    _12 = T23_Reason::v0();
                                    _11 = T22_Action::v4(_12);
                                    _8 = _11;
                                }
                                _62 = rt::Enum::variant_of(&_9);
                                match _62 as u32 {
                                    1 | 2 => {
                                        _15 = T34_Next::v2();
                                    }
                                    0 | 3 => {
                                        _15 = T34_Next::v3();
                                    }
                                    _ => {
                                        rt::unreachable();
                                    }
                                }
                                _14 = T33_Place::v0(_15);
                                _13 = T32_Option::v1(_14);
                                _7 = _13;
                            }
                            1 => {
                            }
                            2 => {
                                _17 = _5.cast::<T32_Option>().read();
                                _18 = T22_Action::v3();
                                _16 = f46_enqueue(_17, _1, _2, _18);
                                return _16;
                            }
                            _ => {
                                rt::unreachable();
                            }
                        }
                    }
                    0 => {
                        if _3 {
                            _20 = T32_Option::v0();
                            _21 = T22_Action::v0();
                            _19 = T31_Plan { f0: _20, f1: _21, f2: _1, f3: _2, f4: true };
                            return _19;
                        }
                        _23 = T32_Option::v0();
                        _24 = T22_Action::v0();
                        _22 = f46_enqueue(_23, _1, _2, _24);
                        return _22;
                    }
                    _ => {
                        rt::unreachable();
                    }
                }
            }
            5 => {
                'b0: {
                    'b1: {
                        _62 = <T32_Option as rt::Enum>::variant(_5, true);
                        match _62 as u32 {
                            1 => {
                                _62 = <T33_Place as rt::Enum>::variant(_5, true);
                                match _62 as u32 {
                                    0 => {
                                        _62 = <T34_Next as rt::Enum>::variant(_5.wrapping_add(1), true);
                                        match _62 as u32 {
                                            1 => {
                                                _27 = T34_Next::v2();
                                                _26 = T33_Place::v0(_27);
                                                _25 = T32_Option::v1(_26);
                                                _7 = _25;
                                                break 'b0;
                                            }
                                            _ => {
                                                break 'b1;
                                            }
                                        }
                                    }
                                    _ => {
                                        break 'b1;
                                    }
                                }
                            }
                            0 => {
                                if _3 {
                                    _29 = T32_Option::v0();
                                    _30 = T22_Action::v0();
                                    _28 = T31_Plan { f0: _29, f1: _30, f2: _1, f3: _2, f4: true };
                                    return _28;
                                }
                                _32 = T32_Option::v0();
                                _33 = T22_Action::v0();
                                _31 = f46_enqueue(_32, _1, _2, _33);
                                return _31;
                            }
                            _ => {
                                rt::unreachable();
                            }
                        }
                    }
                    break 'b0;
                }
            }
            1 | 4 => {
                _34 = T32_Option::v0();
                _7 = _34;
                'b2: {
                    _62 = <T32_Option as rt::Enum>::variant(_5, true);
                    match _62 as u32 {
                        1 => {
                            _62 = <T33_Place as rt::Enum>::variant(_5, true);
                            match _62 as u32 {
                                0 => {
                                    'b3: {
                                        _35 = _5.wrapping_add(1).cast::<T34_Next>().read();
                                        _62 = rt::Enum::variant_of(&_35);
                                        match _62 as u32 {
                                            0 => {
                                                _36 = true;
                                            }
                                            _ => {
                                                _36 = false;
                                            }
                                        }
                                        if _36 {
                                            _38 = T23_Reason::v1();
                                            _37 = T22_Action::v4(_38);
                                            _8 = _37;
                                        }
                                        _62 = rt::Enum::variant_of(&_4);
                                        match _62 as u32 {
                                            1 => {
                                                _39 = true;
                                            }
                                            _ => {
                                                _39 = false;
                                            }
                                        }
                                        if _39 {
                                            _42 = T34_Next::v1();
                                            _41 = T33_Place::v0(_42);
                                            _40 = T32_Option::v1(_41);
                                            _7 = _40;
                                        }
                                        break 'b2;
                                    }
                                }
                                2 => {
                                    'b4: {
                                        _43 = T22_Action::v3();
                                        _8 = _43;
                                        break 'b2;
                                    }
                                }
                                _ => {
                                }
                            }
                        }
                        _ => {
                        }
                    }
                    'b5: {
                        break 'b2;
                    }
                }
            }
            2 => {
                'b6: {
                    _62 = <T32_Option as rt::Enum>::variant(_5, true);
                    match _62 as u32 {
                        1 => {
                            _62 = <T33_Place as rt::Enum>::variant(_5, true);
                            match _62 as u32 {
                                0 => {
                                    _62 = <T34_Next as rt::Enum>::variant(_5.wrapping_add(1), true);
                                    match _62 as u32 {
                                        0 => {
                                            'b7: {
                                                _44 = f47_finish_watch(_1, _2);
                                                return _44;
                                            }
                                        }
                                        1 => {
                                            'b8: {
                                                _45 = T32_Option::v0();
                                                _7 = _45;
                                                break 'b6;
                                            }
                                        }
                                        2 => {
                                            'b9: {
                                                _47 = T32_Option::v0();
                                                _48 = T22_Action::v0();
                                                _46 = f46_enqueue(_47, _1, _2, _48);
                                                return _46;
                                            }
                                        }
                                        3 => {
                                            'b10: {
                                                _51 = T34_Next::v0();
                                                _50 = T33_Place::v0(_51);
                                                _49 = T32_Option::v1(_50);
                                                _7 = _49;
                                                _52 = T22_Action::v1();
                                                _8 = _52;
                                                break 'b6;
                                            }
                                        }
                                        _ => {
                                        }
                                    }
                                }
                                _ => {
                                }
                            }
                        }
                        _ => {
                        }
                    }
                    'b11: {
                        break 'b6;
                    }
                }
            }
            3 => {
                _53 = rt::field::<_, bool>(&_4, 3, 0);
                'b12: {
                    'b13: {
                        _62 = <T32_Option as rt::Enum>::variant(_5, true);
                        match _62 as u32 {
                            1 => {
                            }
                            _ => {
                                break 'b13;
                            }
                        }
                        _62 = <T33_Place as rt::Enum>::variant(_5, true);
                        match _62 as u32 {
                            2 => {
                            }
                            _ => {
                                break 'b13;
                            }
                        }
                        _54 = true;
                        break 'b12;
                    }
                    'b14: {
                        _54 = false;
                        break 'b12;
                    }
                }
                if _54 {
                    if _53 {
                        _56 = T32_Option::v0();
                        _57 = T22_Action::v0();
                        _55 = f46_enqueue(_56, _1, _2, _57);
                        return _55;
                    }
                    _58 = T32_Option::v0();
                    _7 = _58;
                }
            }
            _ => {
                rt::unreachable();
            }
        }
        _6 = T31_Plan { f0: _7, f1: _8, f2: _1, f3: _2, f4: false };
        return _6;
    }
    rt::unreachable()
}

/// `demos_follower::commit`
pub unsafe fn f21_commit(mut _0: *mut u8, mut _1: usize, mut _2: T32_Option, mut _3: T31_Plan) -> () {
    let mut _4: *mut u8;
    let mut _5: T32_Option;
    let mut _6: ();
    let mut _7: T32_Option;
    let mut _8: *mut u8;
    let mut _9: T41_Option;
    let mut _10: T41_Option;
    let mut _11: ();
    let mut _12: T32_Option;
    let mut _13: *mut u8;
    let mut _14: T41_Option;
    let mut _15: T41_Option;
    let mut _16: ();
    let mut _17: T32_Option;
    let mut _18: usize;
    let mut _19: usize;
    let mut _20: usize;
    let mut _21: usize;
    let mut _22: usize;
    let mut _23: T32_Option;
    let mut _24: u64;
    let mut _25: u64;
    let mut _26: bool;
    let mut _27: bool;
    let mut _28: bool;
    _4 = _0.wrapping_add(const { rt::pick_layout(32, 36, 48) });
    _5 = _2;
    _7 = _3.f0;
    _6 = f48_write(_4, _1, _5, _7);
    _8 = _0.wrapping_add(const { rt::pick_layout(64, 68, 104) });
    _9 = f49_ticket(_2);
    _12 = _3.f0;
    _10 = f49_ticket(_12);
    _11 = f50_reindex(_8, _1, _9, _10);
    _13 = _0.wrapping_add(const { rt::pick_layout(96, 100, 160) });
    _14 = f51_watch_ticket(_2);
    _17 = _3.f0;
    _15 = f51_watch_ticket(_17);
    _16 = f50_reindex(_13, _1, _14, _15);
    _20 = _0.wrapping_add(const { rt::pick(8, 16) }).cast::<usize>().read();
    _21 = f52_active(_2);
    _19 = rt::Int::sub(_20, _21);
    _23 = _3.f0;
    _22 = f52_active(_23);
    _18 = rt::Int::add(_19, _22);
    _0.wrapping_add(const { rt::pick(8, 16) }).cast::<usize>().write(_18);
    _24 = _3.f2;
    _0.wrapping_add(const { rt::pick_layout(12, 16, 24) }).cast::<u64>().write(_24);
    _25 = _3.f3;
    _0.wrapping_add(const { rt::pick_layout(20, 24, 32) }).cast::<u64>().write(_25);
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _27 = _0.wrapping_add(const { rt::pick_layout(28, 32, 40) }).cast::<bool>().read();
                    if _27 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _28 = _3.f4;
                if _28 {
                } else {
                    break 'b1;
                }
            }
            _26 = true;
            break 'b0;
        }
        _26 = false;
    }
    _0.wrapping_add(const { rt::pick_layout(28, 32, 40) }).cast::<bool>().write(_26);
    return ();
}

/// `core::option::impl-Option-T::is_none<demos_follower::Place>`
#[inline]
pub unsafe fn f22_is_none(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _5: u32;
    _5 = <T32_Option as rt::Enum>::variant(_0, true);
    match _5 as u32 {
        1 => {
            _1 = false;
        }
        0 => {
            _1 = true;
        }
        _ => {
            rt::unreachable();
        }
    }
    return _1;
}

/// `demos_follower::front`
pub unsafe fn f23_front(mut _0: *mut u8) -> T36_Option {
    let mut _1: T36_Option;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: T37_generated_5515cc7a453fbe40;
    let mut _5: T38_Option;
    let mut _6: T37_generated_5515cc7a453fbe40;
    let mut _7: T36_Option;
    let mut _8: T35_generated_5515cc7a453fbe40;
    let mut _9: u64;
    let mut _10: usize;
    let mut _14: u32;
    _5 = f53_first_key_value(_0);
    _14 = rt::Enum::variant_of(&_5);
    match _14 as u32 {
        1 => {
            _6 = rt::field::<_, T37_generated_5515cc7a453fbe40>(&_5, 1, 0);
            _4 = _6;
        }
        0 => {
            _7 = T36_Option::v0();
            return _7;
        }
        _ => {
            rt::unreachable();
        }
    }
    _2 = _4.f0;
    _3 = _4.f1;
    _9 = _2.cast::<u64>().read();
    _10 = _3.cast::<usize>().read();
    _8 = T35_generated_5515cc7a453fbe40 { f0: _9, f1: _10 };
    _1 = T36_Option::v1(_8);
    return _1;
}

/// `std::collections::btree_map::impl-BTreeMap-K-V::first_key_value<usize, demos_follower::Place, impl core::cmp::scalars::impl-Ord-for-usize>`
#[inline]
pub unsafe fn f24_first_key_value(mut _0: *mut u8) -> T38_Option {
    let mut _1: T38_Option;
    let mut _2: *mut u8;
    _2 = _0;
    _1 = f54_first_key_value(_2);
    return _1;
}

/// `core::slice::iter::impl-IntoIterator-for-a-T::into_iter<u8>`
pub unsafe fn f26_into_iter(mut _0: T30_RefSlice) -> T39_Iter {
    let mut _1: T39_Iter;
    _1 = f56_iter(_0);
    return _1;
}

/// `core::slice::iter::impl-Iterator-for-Iter-a-T::next<u8>`
pub unsafe fn f27_next(mut _0: *mut u8) -> T40_Option {
    let mut _1: T40_Option;
    let mut _2: T30_RefSlice;
    let mut _3: usize;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: T40_Option;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _12: usize;
    let mut _16: *mut u8;
    _2 = _0.cast::<T30_RefSlice>().read();
    _3 = _0.wrapping_add(const { rt::pick(8, 16) }).cast::<usize>().read();
    _5 = _2.f1;
    _4 = _3 >= _5;
    if _4 {
        _6 = T40_Option::v0();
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
    _1 = T40_Option::v1(rt::non_null_field(_8));
    return _1;
}

/// `core::num::unsigned::arithmetic::impl-usize::wrapping_add`
#[inline]
pub unsafe fn f28_wrapping_add(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize;
    _2 = _0.wrapping_add(_1);
    return _2;
}

/// `demos_follower::cases::fold_fx`
pub unsafe fn f29_fold_fx(mut _0: u64, mut _1: T21_Effects) -> u64 {
    let mut _2: u64;
    let mut _3: u64;
    let mut _4: u64;
    let mut _5: u64;
    let mut _6: T22_Action;
    let mut _7: u64;
    let mut _8: u64;
    let mut _9: bool;
    _4 = _0;
    _6 = _1.f0;
    _5 = f31_action_tag(_6);
    _3 = f30_fold(_4, _5);
    _0 = _3;
    _7 = _0;
    _9 = _1.f1;
    if _9 {
        _8 = 1u64;
    } else {
        _8 = 0u64;
    }
    _2 = f30_fold(_7, _8);
    return _2;
}

/// `demos_follower::cases::fold`
pub unsafe fn f30_fold(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64;
    let mut _3: u64;
    _3 = _0 ^ _1;
    _2 = f57_wrapping_mul(_3, 1099511628211u64);
    return _2;
}

/// `demos_follower::cases::action_tag`
pub unsafe fn f31_action_tag(mut _0: T22_Action) -> u64 {
    let mut _1: *mut u8;
    let mut _2: u64;
    let mut _6: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T22_Action>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T22_Action>().write(_0);
        _6 = <T22_Action as rt::Enum>::variant(_1, true);
        match _6 as u32 {
            0 => {
                _2 = 1u64;
            }
            1 => {
                _2 = 2u64;
            }
            2 => {
                _2 = 3u64;
            }
            3 => {
                _2 = 4u64;
            }
            4 => {
                _6 = <T23_Reason as rt::Enum>::variant(_1, true);
                match _6 as u32 {
                    0 => {
                        _2 = 5u64;
                    }
                    1 => {
                        _2 = 6u64;
                    }
                    _ => {
                        rt::unreachable();
                    }
                }
            }
            5 => {
                _2 = 7u64;
            }
            _ => {
                rt::unreachable();
            }
        }
        return _2;
    }
    rt::unreachable()
}

/// `core::num::unsigned::arithmetic::impl-u64::wrapping_add`
#[inline]
pub unsafe fn f32_wrapping_add(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64;
    _2 = _0.wrapping_add(_1);
    return _2;
}

/// `core::num::unsigned::arithmetic::impl-usize::wrapping_mul`
#[inline]
pub unsafe fn f33_wrapping_mul(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize;
    _2 = _0.wrapping_mul(_1);
    return _2;
}

/// `demos_follower::cases::fold_state`
pub unsafe fn f34_fold_state(mut _0: u64, mut _1: *mut u8) -> u64 {
    let mut _2: u64;
    let mut _3: u64;
    let mut _4: u64;
    let mut _5: u64;
    let mut _6: usize;
    let mut _7: u64;
    let mut _8: u64;
    let mut _9: u64;
    let mut _10: usize;
    let mut _11: u64;
    let mut _12: u64;
    let mut _13: u64;
    let mut _14: usize;
    let mut _15: u64;
    let mut _16: u64;
    let mut _17: u64;
    let mut _18: bool;
    let mut _19: u64;
    let mut _20: u64;
    let mut _21: u64;
    let mut _22: bool;
    _4 = _0;
    _6 = f10_tracked(_1);
    _5 = _6 as u64;
    _3 = f30_fold(_4, _5);
    _0 = _3;
    _8 = _0;
    _10 = f11_waiting(_1);
    _9 = _10 as u64;
    _7 = f30_fold(_8, _9);
    _0 = _7;
    _12 = _0;
    _14 = f12_finished(_1);
    _13 = _14 as u64;
    _11 = f30_fold(_12, _13);
    _0 = _11;
    _16 = _0;
    _18 = f5_overflowed(_1);
    if _18 {
        _17 = 1u64;
    } else {
        _17 = 0u64;
    }
    _15 = f30_fold(_16, _17);
    _0 = _15;
    _20 = _0;
    _22 = f6_needs_rescan(_1);
    if _22 {
        _21 = 2u64;
    } else {
        _21 = 0u64;
    }
    _19 = f30_fold(_20, _21);
    _0 = _19;
    _2 = _0;
    return _2;
}

/// `core::slice::iter::Iter::impl-Drop::drop<u8>`
/// `core::ops::impl-Drop-for-T::drop<usize>`
/// `core::ops::impl-Drop-for-T::drop<u64>`
/// `std::collections::btree_map::block::impl-Drop-for-Block-K-V::drop<usize, demos_follower::Place>`
/// `core::ops::impl-Drop-for-T::drop<alloc::alloc::Global>`
/// `std::collections::btree_map::block::impl-Drop-for-Block-K-V::drop<u64, usize>`
/// `core::slot::impl-Drop-for-Slot-T::drop<usize>`
/// `core::slot::impl-Drop-for-Slot-T::drop<demos_follower::Place>`
/// `core::slot::impl-Drop-for-Slot-T::drop<u64>`
#[inline]
pub unsafe fn f35_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `core::slice::impl-RefSlice-a-T-3::len<u8>`
/// `core::slice::impl-RefSlice-a-T-3::len<std::collections::btree_map::node::Node<usize, demos_follower::Place>>`
/// `core::slice::impl-RefSlice-a-T-3::len<std::collections::btree_map::node::Node<u64, usize>>`
/// `core::slice::impl-RefSlice-a-T-3::len<usize>`
/// `core::slice::impl-RefSlice-a-T-3::len<u64>`
/// `core::slice::impl-RefSlice-a-T-3::len<core::slot::Slot<usize>>`
/// `core::slice::impl-RefSlice-a-T-3::len<core::slot::Slot<u64>>`
/// `core::slice::impl-RefSlice-a-T-3::len<core::slot::Slot<demos_follower::Place>>`
#[inline]
pub unsafe fn f36_len(mut _0: T30_RefSlice) -> usize {
    let mut _1: usize;
    _1 = _0.f1;
    return _1;
}

/// `std::collections::btree_map::impl-Drop-for-BTreeMap-K-V::drop<usize, demos_follower::Place, impl core::ops::impl-Drop-for-T<usize>, impl demos_follower::Place::impl-Drop, impl core::cmp::scalars::impl-Ord-for-usize>`
#[inline]
pub unsafe fn f37_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f58_drop(_1);
    return ();
}

/// `std::collections::btree_map::impl-Drop-for-BTreeMap-K-V::drop<u64, usize, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>, impl core::cmp::scalars::impl-Ord-for-u64>`
#[inline]
pub unsafe fn f38_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f59_drop(_1);
    return ();
}

/// `core::mem::drop<usize, impl core::ops::impl-Drop-for-T<usize>>`
#[inline]
pub unsafe fn f39_drop(mut _0: usize) -> () {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _6: ();
    {
        let mut storage = core::mem::MaybeUninit::<usize>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<usize>().write(_0);
        _2 = _1;
        _6 = f35_drop(_2);
        return ();
    }
    rt::unreachable()
}

/// `core::option::Option::impl-Drop::drop<usize, impl core::ops::impl-Drop-for-T<usize>>`
#[inline]
pub unsafe fn f40_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _4: u32;
    let mut _5: ();
    _4 = <T0_Option as rt::Enum>::variant(_0, true);
    match _4 as u32 {
        0 => {
            return ();
        }
        1 => {
            _1 = _0.wrapping_add(const { rt::pick(4, 8) });
            _5 = f35_drop(_1);
            return ();
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `std::collections::btree_map::raw::impl-RawMap-K-V::new<usize, demos_follower::Place>`
/// `std::collections::btree_map::raw::impl-RawMap-K-V::new<u64, usize>`
pub unsafe fn f41_new() -> T4_RawMap {
    let mut _0: T4_RawMap;
    let mut _1: T5_Node;
    let mut _2: T11_Trend;
    let mut _3: T11_Trend;
    _1 = f61_new();
    _2 = f62_NO_TREND();
    _3 = f62_NO_TREND();
    _0 = T4_RawMap { f0: _1, f1: 0usize, f2: _2, f3: _3 };
    return _0;
}

/// `std::collections::btree_map::impl-BTreeMap-K-V::get<usize, demos_follower::Place, impl core::cmp::scalars::impl-Ord-for-usize, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>>`
#[inline]
pub unsafe fn f43_get(mut _0: *mut u8, mut _1: *mut u8) -> T40_Option {
    let mut _2: T40_Option;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = f64_get(_3, _1);
    return _2;
}

/// `core::option::impl-Option-T-5::copied<demos_follower::Place>`
#[inline]
pub unsafe fn f44_copied(mut _0: T40_Option) -> T32_Option {
    let mut _1: T32_Option;
    let mut _2: *mut u8;
    let mut _3: T33_Place;
    let mut _7: u32;
    _7 = rt::Enum::variant_of(&_0);
    match _7 as u32 {
        1 => {
            _2 = rt::field::<_, *mut u8>(&_0, 1, 0);
            _3 = _2.cast::<T33_Place>().read();
            _1 = T32_Option::v1(_3);
        }
        0 => {
            _1 = T32_Option::v0();
        }
        _ => {
            rt::unreachable();
        }
    }
    return _1;
}

/// `std::collections::btree_map::raw::impl-RawMap-K-V::len<usize, demos_follower::Place>`
/// `std::collections::btree_map::raw::impl-RawMap-K-V::len<u64, usize>`
pub unsafe fn f45_len(mut _0: *mut u8) -> usize {
    let mut _1: usize;
    _1 = _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().read();
    return _1;
}

/// `demos_follower::enqueue`
pub unsafe fn f46_enqueue(mut _0: T32_Option, mut _1: u64, mut _2: u64, mut _3: T22_Action) -> T31_Plan {
    let mut _4: T31_Plan;
    let mut _5: bool;
    let mut _6: T31_Plan;
    let mut _7: T32_Option;
    let mut _8: T22_Action;
    let mut _9: T32_Option;
    let mut _10: T33_Place;
    let mut _11: T22_Action;
    let mut _12: u64;
    _5 = _1 == 18446744073709551615u64;
    if _5 {
        _7 = _0;
        _8 = T22_Action::v5();
        _6 = T31_Plan { f0: _7, f1: _8, f2: _1, f3: _2, f4: false };
        return _6;
    }
    _10 = T33_Place::v1(_1);
    _9 = T32_Option::v1(_10);
    _11 = _3;
    _12 = rt::Int::add(_1, 1u64);
    _4 = T31_Plan { f0: _9, f1: _11, f2: _12, f3: _2, f4: false };
    return _4;
}

/// `demos_follower::finish_watch`
pub unsafe fn f47_finish_watch(mut _0: u64, mut _1: u64) -> T31_Plan {
    let mut _2: T31_Plan;
    let mut _3: bool;
    let mut _4: T31_Plan;
    let mut _5: T32_Option;
    let mut _6: T22_Action;
    let mut _7: T32_Option;
    let mut _8: T33_Place;
    let mut _9: T22_Action;
    let mut _10: u64;
    _3 = _1 == 18446744073709551615u64;
    if _3 {
        _5 = T32_Option::v0();
        _6 = T22_Action::v5();
        _4 = T31_Plan { f0: _5, f1: _6, f2: _0, f3: _1, f4: false };
        return _4;
    }
    _8 = T33_Place::v2(_1);
    _7 = T32_Option::v1(_8);
    _9 = T22_Action::v2();
    _10 = rt::Int::add(_1, 1u64);
    _2 = T31_Plan { f0: _7, f1: _9, f2: _0, f3: _10, f4: false };
    return _2;
}

/// `demos_follower::write`
pub unsafe fn f48_write(mut _0: *mut u8, mut _1: usize, mut _2: T32_Option, mut _3: T32_Option) -> () {
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: T33_Place;
    let mut _7: T32_Option;
    let mut _8: *mut u8;
    let mut _9: usize;
    let mut _10: bool;
    let mut _11: *mut u8;
    let mut _12: T32_Option;
    let mut _14: *mut u8;
    let mut _15: *mut u8;
    let mut _19: u32;
    {
        let mut storage = core::mem::MaybeUninit::<usize>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T32_Option>::uninit();
            _5 = (&raw mut storage).cast::<u8>();
            _4.cast::<usize>().write(_1);
            _5.cast::<T32_Option>().write(_2);
            _19 = rt::Enum::variant_of(&_3);
            match _19 as u32 {
                1 => {
                    _6 = rt::field::<_, T33_Place>(&_3, 1, 0);
                    _8 = _0;
                    _9 = _4.cast::<usize>().read();
                    _7 = f65_insert(_8, _9, _6);
                }
                0 => {
                    _11 = _5;
                    _10 = f66_is_some(_11);
                    if _10 {
                        _15 = _4;
                        _14 = _0;
                        _12 = f67_remove(_14, _15);
                    }
                }
                _ => {
                    rt::unreachable();
                }
            }
            return ();
        }
    }
    rt::unreachable()
}

/// `demos_follower::ticket`
pub unsafe fn f49_ticket(mut _0: T32_Option) -> T41_Option {
    let mut _1: *mut u8;
    let mut _2: T41_Option;
    let mut _3: u64;
    let mut _7: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T32_Option>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T32_Option>().write(_0);
        'b0: {
            'b1: {
                _7 = <T32_Option as rt::Enum>::variant(_1, true);
                match _7 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b1;
                    }
                }
                _7 = <T33_Place as rt::Enum>::variant(_1, true);
                match _7 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b1;
                    }
                }
                _3 = _1.wrapping_add(const { rt::pick_layout(4, 8, 8) }).cast::<u64>().read();
                _2 = T41_Option::v1(_3);
                break 'b0;
            }
            'b2: {
                _2 = T41_Option::v0();
                break 'b0;
            }
        }
        return _2;
    }
    rt::unreachable()
}

/// `demos_follower::reindex`
pub unsafe fn f50_reindex(mut _0: *mut u8, mut _1: usize, mut _2: T41_Option, mut _3: T41_Option) -> () {
    let mut _4: *mut u8;
    let mut _5: T42_generated_5515cc7a453fbe40;
    let mut _6: u64;
    let mut _7: T0_Option;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: u64;
    let mut _11: T0_Option;
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    let mut _18: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T42_generated_5515cc7a453fbe40>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _5 = T42_generated_5515cc7a453fbe40 { f0: _2, f1: _3 };
        _4.cast::<T42_generated_5515cc7a453fbe40>().write(_5);
        'b0: {
            _18 = <T41_Option as rt::Enum>::variant(_4, true);
            match _18 as u32 {
                0 => {
                    'b1: {
                        _18 = <T41_Option as rt::Enum>::variant(_4.wrapping_add(const { rt::pick_layout(12, 16, 16) }), true);
                        match _18 as u32 {
                            1 => {
                            }
                            _ => {
                                break 'b1;
                            }
                        }
                        _6 = _4.wrapping_add(const { rt::pick_layout(16, 24, 24) }).cast::<u64>().read();
                        _8 = _0;
                        _7 = f68_insert(_8, _6, _1);
                        break 'b0;
                    }
                }
                1 => {
                    'b2: {
                        {
                            let mut storage = core::mem::MaybeUninit::<u64>::uninit();
                            _9 = (&raw mut storage).cast::<u8>();
                            _18 = <T41_Option as rt::Enum>::variant(_4.wrapping_add(const { rt::pick_layout(12, 16, 16) }), true);
                            match _18 as u32 {
                                0 => {
                                }
                                _ => {
                                    break 'b2;
                                }
                            }
                            _10 = _4.wrapping_add(const { rt::pick_layout(4, 8, 8) }).cast::<u64>().read();
                            _9.cast::<u64>().write(_10);
                            _14 = _9;
                            _13 = _0;
                            _11 = f69_remove(_13, _14);
                        }
                        break 'b0;
                    }
                }
                _ => {
                }
            }
            'b3: {
                break 'b0;
            }
        }
    }
    return ();
}

/// `demos_follower::watch_ticket`
pub unsafe fn f51_watch_ticket(mut _0: T32_Option) -> T41_Option {
    let mut _1: *mut u8;
    let mut _2: T41_Option;
    let mut _3: u64;
    let mut _7: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T32_Option>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T32_Option>().write(_0);
        'b0: {
            'b1: {
                _7 = <T32_Option as rt::Enum>::variant(_1, true);
                match _7 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b1;
                    }
                }
                _7 = <T33_Place as rt::Enum>::variant(_1, true);
                match _7 as u32 {
                    2 => {
                    }
                    _ => {
                        break 'b1;
                    }
                }
                _3 = _1.wrapping_add(const { rt::pick_layout(4, 8, 8) }).cast::<u64>().read();
                _2 = T41_Option::v1(_3);
                break 'b0;
            }
            'b2: {
                _2 = T41_Option::v0();
                break 'b0;
            }
        }
        return _2;
    }
    rt::unreachable()
}

/// `demos_follower::active`
pub unsafe fn f52_active(mut _0: T32_Option) -> usize {
    let mut _1: *mut u8;
    let mut _2: usize;
    let mut _3: bool;
    let mut _7: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T32_Option>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T32_Option>().write(_0);
        'b0: {
            'b1: {
                _7 = <T32_Option as rt::Enum>::variant(_1, true);
                match _7 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b1;
                    }
                }
                _7 = <T33_Place as rt::Enum>::variant(_1, true);
                match _7 as u32 {
                    0 => {
                    }
                    _ => {
                        break 'b1;
                    }
                }
                _3 = true;
                break 'b0;
            }
            'b2: {
                _3 = false;
                break 'b0;
            }
        }
        if _3 {
            _2 = 1usize;
        } else {
            _2 = 0usize;
        }
        return _2;
    }
    rt::unreachable()
}

/// `std::collections::btree_map::impl-BTreeMap-K-V::first_key_value<u64, usize, impl core::cmp::scalars::impl-Ord-for-u64>`
#[inline]
pub unsafe fn f53_first_key_value(mut _0: *mut u8) -> T38_Option {
    let mut _1: T38_Option;
    let mut _2: *mut u8;
    _2 = _0;
    _1 = f70_first_key_value(_2);
    return _1;
}

/// `std::collections::btree_map::leaves::impl-RawMap-K-V::first_key_value<usize, demos_follower::Place>`
#[inline]
pub unsafe fn f54_first_key_value(mut _0: *mut u8) -> T38_Option {
    let mut _1: T38_Option;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: bool;
    let mut _5: T38_Option;
    let mut _6: T37_generated_5515cc7a453fbe40;
    _3 = _0;
    _2 = f71_end_leaf(_3, true);
    _4 = f72_is_empty(_2);
    if _4 {
        _5 = T38_Option::v0();
        return _5;
    }
    _6 = f73_at(_2, 0usize);
    _1 = T38_Option::v1(_6);
    return _1;
}

/// `core::slice::iter::impl-RefSlice-a-T::iter<u8>`
pub unsafe fn f56_iter(mut _0: T30_RefSlice) -> T39_Iter {
    let mut _1: T39_Iter;
    let mut _2: T30_RefSlice;
    let mut _3: *mut u8;
    let mut _5: usize;
    _5 = _0.f1;
    _3 = _0.f0;
    _2 = T30_RefSlice { f0: rt::non_null_field(_3), f1: _5 };
    _1 = T39_Iter { f0: _2, f1: 0usize };
    return _1;
}

/// `core::num::unsigned::arithmetic::impl-u64::wrapping_mul`
#[inline]
pub unsafe fn f57_wrapping_mul(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64;
    _2 = _0.wrapping_mul(_1);
    return _2;
}

/// `std::collections::btree_map::sorted::impl-Drop-for-Sorted-K-V::drop<usize, demos_follower::Place, impl core::ops::impl-Drop-for-T<usize>, impl demos_follower::Place::impl-Drop, impl core::cmp::scalars::impl-Ord-for-usize>`
#[inline]
pub unsafe fn f58_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f74_drop(_1);
    return ();
}

/// `std::collections::btree_map::sorted::impl-Drop-for-Sorted-K-V::drop<u64, usize, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>, impl core::cmp::scalars::impl-Ord-for-u64>`
#[inline]
pub unsafe fn f59_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f75_drop(_1);
    return ();
}

/// `std::collections::btree_map::node::impl-Node-K-V::new<usize, demos_follower::Place>`
/// `std::collections::btree_map::node::impl-Node-K-V::new<u64, usize>`
pub unsafe fn f61_new() -> T5_Node {
    let mut _0: T5_Node;
    let mut _1: T6_Row;
    let mut _2: T8_Vec;
    _1 = f76_new();
    _2 = f77_new();
    _0 = T5_Node { f0: _1, f1: _2 };
    return _0;
}

/// `std::collections::btree_map::search::NO_TREND`
#[inline]
pub unsafe fn f62_NO_TREND() -> T11_Trend {
    let mut _0: T11_Trend;
    _0 = T11_Trend { f0: 0u16 };
    return _0;
}

/// `std::collections::btree_map::raw::impl-RawMap-K-V-2::get<usize, demos_follower::Place, impl core::cmp::scalars::impl-Ord-for-usize, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>>`
#[inline]
pub unsafe fn f64_get(mut _0: *mut u8, mut _1: *mut u8) -> T40_Option {
    let mut _2: T40_Option;
    let mut _3: T37_generated_5515cc7a453fbe40;
    let mut _4: T38_Option;
    let mut _5: T37_generated_5515cc7a453fbe40;
    let mut _6: T40_Option;
    let mut _7: *mut u8;
    let mut _11: u32;
    _4 = f80_get_key_value(_0, _1);
    _11 = rt::Enum::variant_of(&_4);
    match _11 as u32 {
        1 => {
            _5 = rt::field::<_, T37_generated_5515cc7a453fbe40>(&_4, 1, 0);
            _3 = _5;
        }
        0 => {
            _6 = T40_Option::v0();
            return _6;
        }
        _ => {
            rt::unreachable();
        }
    }
    _7 = _3.f1;
    _2 = T40_Option::v1(rt::non_null_field(_7));
    return _2;
}

/// `std::collections::btree_map::impl-BTreeMap-K-V-2::insert<usize, demos_follower::Place, impl core::cmp::scalars::impl-Ord-for-usize, impl core::ops::impl-Drop-for-T<usize>, impl demos_follower::Place::impl-Drop>`
#[inline]
pub unsafe fn f65_insert(mut _0: *mut u8, mut _1: usize, mut _2: T33_Place) -> T32_Option {
    let mut _3: T32_Option;
    let mut _4: *mut u8;
    _4 = _0;
    _3 = f81_insert(_4, _1, _2);
    return _3;
}

/// `core::option::impl-Option-T::is_some<demos_follower::Place>`
#[inline]
pub unsafe fn f66_is_some(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _5: u32;
    _5 = <T32_Option as rt::Enum>::variant(_0, true);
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

/// `std::collections::btree_map::impl-BTreeMap-K-V-2::remove<usize, demos_follower::Place, impl core::cmp::scalars::impl-Ord-for-usize, impl core::ops::impl-Drop-for-T<usize>, impl demos_follower::Place::impl-Drop, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>>`
#[inline]
pub unsafe fn f67_remove(mut _0: *mut u8, mut _1: *mut u8) -> T32_Option {
    let mut _2: T32_Option;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = f82_remove(_3, _1);
    return _2;
}

/// `std::collections::btree_map::impl-BTreeMap-K-V-2::insert<u64, usize, impl core::cmp::scalars::impl-Ord-for-u64, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>>`
#[inline]
pub unsafe fn f68_insert(mut _0: *mut u8, mut _1: u64, mut _2: usize) -> T0_Option {
    let mut _3: T0_Option;
    let mut _4: *mut u8;
    _4 = _0;
    _3 = f83_insert(_4, _1, _2);
    return _3;
}

/// `std::collections::btree_map::impl-BTreeMap-K-V-2::remove<u64, usize, impl core::cmp::scalars::impl-Ord-for-u64, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>>`
#[inline]
pub unsafe fn f69_remove(mut _0: *mut u8, mut _1: *mut u8) -> T0_Option {
    let mut _2: T0_Option;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = f84_remove(_3, _1);
    return _2;
}

/// `std::collections::btree_map::leaves::impl-RawMap-K-V::first_key_value<u64, usize>`
#[inline]
pub unsafe fn f70_first_key_value(mut _0: *mut u8) -> T38_Option {
    let mut _1: T38_Option;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: bool;
    let mut _5: T38_Option;
    let mut _6: T37_generated_5515cc7a453fbe40;
    _3 = _0;
    _2 = f71_end_leaf(_3, true);
    _4 = f72_is_empty(_2);
    if _4 {
        _5 = T38_Option::v0();
        return _5;
    }
    _6 = f87_at(_2, 0usize);
    _1 = T38_Option::v1(_6);
    return _1;
}

/// `std::collections::btree_map::leaves::end_leaf<usize, demos_follower::Place>`
/// `std::collections::btree_map::leaves::end_leaf<u64, usize>`
#[inline(always)]
pub unsafe fn f71_end_leaf(mut _0: *mut u8, mut _1: bool) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    _3 = _0;
    'b0: {
        'l1: loop {
            _6 = _3.wrapping_add(const { rt::pick(12, 16) });
            _5 = f88_len(_6);
            _4 = _5 > 0usize;
            if _4 {
                _8 = _3;
                _7 = f89_end_index(_8, _1);
                _10 = _3.wrapping_add(const { rt::pick(12, 16) });
                _9 = f90_at(_10, _7);
                _3 = _9;
            } else {
                break 'b0;
            }
        }
    }
    _2 = _3;
    return _2;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::is_empty<usize, demos_follower::Place>`
/// `std::collections::btree_map::row::impl-Row-K-V-2::is_empty<u64, usize>`
#[inline(always)]
pub unsafe fn f72_is_empty(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _2: usize;
    _2 = f91_len(_0);
    _1 = _2 == 0usize;
    return _1;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::at<usize, demos_follower::Place>`
#[inline(always)]
pub unsafe fn f73_at(mut _0: *mut u8, mut _1: usize) -> T37_generated_5515cc7a453fbe40 {
    let mut _2: T37_generated_5515cc7a453fbe40;
    let mut _3: T30_RefSlice;
    let mut _4: T30_RefSlice;
    let mut _5: T47_generated_5515cc7a453fbe40;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: u16;
    let mut _11: u16;
    let mut _12: u16;
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    let mut _15: usize;
    let mut _16: *mut u8;
    let mut _17: *mut u8;
    let mut _18: usize;
    let mut _19: *mut u8;
    let mut _21: usize;
    let mut _25: *mut u8;
    _6 = _0;
    _10 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _7 = _10 as usize;
    _11 = _0.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _8 = _11 as usize;
    _12 = _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _9 = _12 as usize;
    _5 = f92_slots(_6, _7, _8, _9);
    _3 = _5.f0;
    _4 = _5.f1;
    _15 = _1;
    _21 = _3.f1;
    _19 = _3.f0;
    _21 = rt::Int::sub(_21, _15);
    _21 = rt::Int::sub(_21, 1usize);
    _25 = _19.cast::<T43_Slot>().wrapping_add(_15).cast::<u8>();
    _14 = _25;
    _13 = f93_get(_14);
    _18 = _1;
    _21 = _4.f1;
    _19 = _4.f0;
    _21 = rt::Int::sub(_21, _18);
    _21 = rt::Int::sub(_21, 1usize);
    _25 = _19.cast::<T44_Slot>().wrapping_add(_18).cast::<u8>();
    _17 = _25;
    _16 = f93_get(_17);
    _2 = T37_generated_5515cc7a453fbe40 { f0: rt::non_null_field(_13), f1: rt::non_null_field(_16) };
    return _2;
}

/// `std::collections::btree_map::raw::impl-Drop-for-RawMap-K-V::drop<usize, demos_follower::Place, impl core::ops::impl-Drop-for-T<usize>, impl demos_follower::Place::impl-Drop>`
#[inline]
pub unsafe fn f74_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: ();
    let mut _9: *mut u8;
    let mut _13: ();
    _1 = _0;
    'b0: {
        'b1: {
            _5 = _1.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().read();
            _6 = rt::Int::mul(2usize, 15usize);
            _2 = _5 > _6;
            if _2 {
            } else {
                break 'b1;
            }
            'b2: {
                'b3: {
                    _3 = f95_needs_drop();
                    if _3 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _4 = f96_needs_drop();
                if _4 {
                } else {
                    break 'b1;
                }
            }
            _7 = _1;
            _8 = f97_clear(_7);
            _1.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().write(0usize);
            break 'b0;
        }
    }
    _9 = _0;
    _13 = f98_drop(_9);
    return ();
}

/// `std::collections::btree_map::raw::impl-Drop-for-RawMap-K-V::drop<u64, usize, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>>`
#[inline]
pub unsafe fn f75_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: ();
    let mut _9: *mut u8;
    let mut _13: ();
    _1 = _0;
    'b0: {
        'b1: {
            _5 = _1.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().read();
            _6 = rt::Int::mul(2usize, 15usize);
            _2 = _5 > _6;
            if _2 {
            } else {
                break 'b1;
            }
            'b2: {
                'b3: {
                    _3 = f95_needs_drop();
                    if _3 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _4 = f95_needs_drop();
                if _4 {
                } else {
                    break 'b1;
                }
            }
            _7 = _1;
            _8 = f100_clear(_7);
            _1.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().write(0usize);
            break 'b0;
        }
    }
    _9 = _0;
    _13 = f101_drop(_9);
    return ();
}

/// `std::collections::btree_map::row::impl-Row-K-V::new<usize, demos_follower::Place>`
/// `std::collections::btree_map::row::impl-Row-K-V::new<u64, usize>`
#[inline]
pub unsafe fn f76_new() -> T6_Row {
    let mut _0: T6_Row;
    let mut _1: T7_Block;
    _1 = f102_empty();
    _0 = T6_Row { f0: _1, f1: 0u16, f2: 0u16, f3: 0u16, f4: 0u16 };
    return _0;
}

/// `alloc::vec::impl-Vec-T::new<std::collections::btree_map::node::Node<usize, demos_follower::Place>>`
/// `alloc::vec::impl-Vec-T::new<std::collections::btree_map::node::Node<u64, usize>>`
#[inline]
pub unsafe fn f77_new() -> T8_Vec {
    let mut _0: T8_Vec;
    let mut _1: usize;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T9_Header;
    let mut _6: T10_Global;
    _1 = f103_dangling_address();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _3 = _4.with_addr(_1);
    _2 = _3;
    _5 = T9_Header { f0: rt::non_null_field(_2), f1: 0usize, f2: 0usize };
    _6 = T10_Global {  };
    _0 = T8_Vec { f0: _5, f1: _6 };
    return _0;
}

/// `std::collections::btree_map::methods::impl-RawMap-K-V-2::get_key_value<usize, demos_follower::Place, impl core::cmp::scalars::impl-Ord-for-usize, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>>`
#[inline]
pub unsafe fn f80_get_key_value(mut _0: *mut u8, mut _1: *mut u8) -> T38_Option {
    let mut _2: T38_Option;
    let mut _3: T7_Block;
    _3 = T7_Block { f0: rt::non_null_field(_1) };
    _2 = f106_get_by(_0, _3);
    return _2;
}

/// `std::collections::btree_map::raw::impl-RawMap-K-V-3::insert<usize, demos_follower::Place, impl core::cmp::scalars::impl-Ord-for-usize, impl core::ops::impl-Drop-for-T<usize>, impl demos_follower::Place::impl-Drop>`
pub unsafe fn f81_insert(mut _0: *mut u8, mut _1: usize, mut _2: T33_Place) -> T32_Option {
    let mut _3: T32_Option;
    let mut _5: *mut u8;
    let mut _6: usize;
    let mut _7: T33_Place;
    let mut _8: T10_Global;
    _6 = _1;
    _7 = _2;
    _8 = T10_Global {  };
    _5 = _0;
    _3 = f107_insert_by(_5, _6, _7, _8);
    return _3;
}

/// `std::collections::btree_map::raw::impl-RawMap-K-V-3::remove<usize, demos_follower::Place, impl core::cmp::scalars::impl-Ord-for-usize, impl core::ops::impl-Drop-for-T<usize>, impl demos_follower::Place::impl-Drop, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>>`
pub unsafe fn f82_remove(mut _0: *mut u8, mut _1: *mut u8) -> T32_Option {
    let mut _2: T32_Option;
    let mut _3: T33_Place;
    let mut _4: *mut u8;
    let mut _5: T51_Option;
    let mut _6: *mut u8;
    let mut _7: T50_generated_5515cc7a453fbe40;
    let mut _8: T32_Option;
    let mut _9: *mut u8;
    let mut _12: u32;
    let mut _13: ();
    {
        let mut storage = core::mem::MaybeUninit::<T50_generated_5515cc7a453fbe40>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _6 = _0;
        _5 = f108_remove_entry(_6, _1);
        _12 = rt::Enum::variant_of(&_5);
        match _12 as u32 {
            1 => {
                _7 = rt::field::<_, T50_generated_5515cc7a453fbe40>(&_5, 1, 0);
                _4.cast::<T50_generated_5515cc7a453fbe40>().write(_7);
            }
            0 => {
                _8 = T32_Option::v0();
                return _8;
            }
            _ => {
                rt::unreachable();
            }
        }
        _3 = _4.wrapping_add(const { rt::pick_layout(4, 8, 8) }).cast::<T33_Place>().read();
        _9 = _4;
        _13 = f35_drop(_9);
    }
    _2 = T32_Option::v1(_3);
    return _2;
}

/// `std::collections::btree_map::raw::impl-RawMap-K-V-3::insert<u64, usize, impl core::cmp::scalars::impl-Ord-for-u64, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>>`
pub unsafe fn f83_insert(mut _0: *mut u8, mut _1: u64, mut _2: usize) -> T0_Option {
    let mut _3: T0_Option;
    let mut _5: *mut u8;
    let mut _6: u64;
    let mut _7: usize;
    let mut _8: T10_Global;
    _6 = _1;
    _7 = _2;
    _8 = T10_Global {  };
    _5 = _0;
    _3 = f109_insert_by(_5, _6, _7, _8);
    return _3;
}

/// `std::collections::btree_map::raw::impl-RawMap-K-V-3::remove<u64, usize, impl core::cmp::scalars::impl-Ord-for-u64, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>>`
pub unsafe fn f84_remove(mut _0: *mut u8, mut _1: *mut u8) -> T0_Option {
    let mut _2: T0_Option;
    let mut _3: usize;
    let mut _4: *mut u8;
    let mut _5: T36_Option;
    let mut _6: *mut u8;
    let mut _7: T35_generated_5515cc7a453fbe40;
    let mut _8: T0_Option;
    let mut _9: *mut u8;
    let mut _12: u32;
    let mut _13: ();
    {
        let mut storage = core::mem::MaybeUninit::<T35_generated_5515cc7a453fbe40>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _6 = _0;
        _5 = f110_remove_entry(_6, _1);
        _12 = rt::Enum::variant_of(&_5);
        match _12 as u32 {
            1 => {
                _7 = rt::field::<_, T35_generated_5515cc7a453fbe40>(&_5, 1, const { rt::pick_layout(4, 8, 8) });
                _4.cast::<T35_generated_5515cc7a453fbe40>().write(_7);
            }
            0 => {
                _8 = T0_Option::v0();
                return _8;
            }
            _ => {
                rt::unreachable();
            }
        }
        _3 = _4.wrapping_add(8).cast::<usize>().read();
        _9 = _4;
        _13 = f35_drop(_9);
    }
    _2 = T0_Option::v1(_3);
    return _2;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::at<u64, usize>`
#[inline(always)]
pub unsafe fn f87_at(mut _0: *mut u8, mut _1: usize) -> T37_generated_5515cc7a453fbe40 {
    let mut _2: T37_generated_5515cc7a453fbe40;
    let mut _3: T30_RefSlice;
    let mut _4: T30_RefSlice;
    let mut _5: T47_generated_5515cc7a453fbe40;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: u16;
    let mut _11: u16;
    let mut _12: u16;
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    let mut _15: usize;
    let mut _16: *mut u8;
    let mut _17: *mut u8;
    let mut _18: usize;
    let mut _19: *mut u8;
    let mut _21: usize;
    let mut _25: *mut u8;
    _6 = _0;
    _10 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _7 = _10 as usize;
    _11 = _0.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _8 = _11 as usize;
    _12 = _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _9 = _12 as usize;
    _5 = f116_slots(_6, _7, _8, _9);
    _3 = _5.f0;
    _4 = _5.f1;
    _15 = _1;
    _21 = _3.f1;
    _19 = _3.f0;
    _21 = rt::Int::sub(_21, _15);
    _21 = rt::Int::sub(_21, 1usize);
    _25 = _19.cast::<T52_Slot>().wrapping_add(_15).cast::<u8>();
    _14 = _25;
    _13 = f93_get(_14);
    _18 = _1;
    _21 = _4.f1;
    _19 = _4.f0;
    _21 = rt::Int::sub(_21, _18);
    _21 = rt::Int::sub(_21, 1usize);
    _25 = _19.cast::<T43_Slot>().wrapping_add(_18).cast::<u8>();
    _17 = _25;
    _16 = f93_get(_17);
    _2 = T37_generated_5515cc7a453fbe40 { f0: rt::non_null_field(_13), f1: rt::non_null_field(_16) };
    return _2;
}

/// `alloc::vec::impl-Vec-T-A-2::len<std::collections::btree_map::node::Node<usize, demos_follower::Place>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::impl-Vec-T-A-2::len<std::collections::btree_map::node::Node<u64, usize>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f88_len(mut _0: *mut u8) -> usize {
    let mut _1: usize;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = _3;
    _1 = _2.wrapping_add(const { rt::pick(8, 16) }).cast::<usize>().read();
    return _1;
}

/// `std::collections::btree_map::leaves::end_index<usize, demos_follower::Place>`
/// `std::collections::btree_map::leaves::end_index<u64, usize>`
#[inline(always)]
pub unsafe fn f89_end_index(mut _0: *mut u8, mut _1: bool) -> usize {
    let mut _2: usize;
    if _1 {
        _2 = 0usize;
    } else {
        _2 = f91_len(_0);
    }
    return _2;
}

/// `alloc::vec::at<std::collections::btree_map::node::Node<usize, demos_follower::Place>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::at<std::collections::btree_map::node::Node<u64, usize>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::at_mut<std::collections::btree_map::node::Node<usize, demos_follower::Place>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::at_mut<std::collections::btree_map::node::Node<u64, usize>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f90_at(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    _4 = _0;
    _3 = _4;
    _6 = rt::non_null(_3.cast::<*mut u8>().read());
    _5 = f118_slot(_6, _1);
    _2 = _5;
    return _2;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::len<usize, demos_follower::Place>`
/// `std::collections::btree_map::row::impl-Row-K-V-2::len<u64, usize>`
#[inline(always)]
pub unsafe fn f91_len(mut _0: *mut u8) -> usize {
    let mut _1: usize;
    let mut _2: u16;
    _2 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
    _1 = _2 as usize;
    return _1;
}

/// `std::collections::btree_map::block::impl-Block-K-V-2::slots<usize, demos_follower::Place>`
#[inline(always)]
pub unsafe fn f92_slots(mut _0: *mut u8, mut _1: usize, mut _2: usize, mut _3: usize) -> T47_generated_5515cc7a453fbe40 {
    let mut _4: T47_generated_5515cc7a453fbe40;
    let mut _5: *mut u8;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: usize;
    let mut _9: *mut u8;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: *mut u8;
    let mut _14: usize;
    let mut _15: usize;
    let mut _16: usize;
    let mut _17: usize;
    let mut _18: usize;
    let mut _19: usize;
    let mut _20: usize;
    let mut _21: *mut u8;
    let mut _22: usize;
    let mut _23: usize;
    let mut _24: *mut u8;
    let mut _25: T30_RefSlice;
    let mut _26: T30_RefSlice;
    let mut _27: *mut u8;
    let mut _28: T30_RefSlice;
    let mut _29: T30_RefSlice;
    let mut _30: *mut u8;
    let mut _31: *mut u8;
    let mut _33: usize;
    _11 = size_of::<T43_Slot>();
    _12 = size_of::<T44_Slot>();
    _13 = rt::non_null(_0.cast::<*mut u8>().read());
    _5 = _13;
    _14 = align_of::<usize>();
    _15 = align_of::<T33_Place>();
    _6 = f119_alignment(_14, _15);
    _17 = _5.addr();
    _16 = f120_usable(_17, _2, _6);
    _7 = _5.with_addr(_16);
    _18 = size_of::<usize>();
    _19 = size_of::<T33_Place>();
    _20 = align_of::<T33_Place>();
    _8 = f121_distance_by(_3, _1, _2, _18, _19, _20);
    _21 = _7;
    _24 = _7;
    _23 = _24.addr();
    _22 = rt::Int::add(_23, _8);
    _9 = _21.with_addr(_22);
    _10 = rt::Int::sub(_2, _1);
    _27 = _7;
    _26 = f122_from_raw_parts(_27, _10);
    _33 = _26.f1;
    _31 = _26.f0;
    _25 = T30_RefSlice { f0: rt::non_null_field(_31), f1: _33 };
    _30 = _9;
    _29 = f122_from_raw_parts(_30, _10);
    _33 = _29.f1;
    _31 = _29.f0;
    _28 = T30_RefSlice { f0: rt::non_null_field(_31), f1: _33 };
    _4 = T47_generated_5515cc7a453fbe40 { f0: _25, f1: _28 };
    return _4;
}

/// `core::slot::impl-Slot-T::get<usize>`
/// `core::slot::impl-Slot-T::get<demos_follower::Place>`
/// `core::slot::impl-Slot-T::get<u64>`
/// `core::slot::impl-Slot-T::get_mut<demos_follower::Place>`
/// `core::slot::impl-Slot-T::get_mut<usize>`
/// `core::slot::impl-Slot-T::get_mut<u64>`
/// `std::borrow::impl-Borrow-q-T-for-T::borrow<usize>`
/// `std::borrow::impl-Borrow-q-T-for-T::borrow<u64>`
#[inline]
pub unsafe fn f93_get(mut _0: *mut u8) -> *mut u8 {
    let mut _1: *mut u8;
    _1 = _0;
    return _1;
}

/// `core::mem::needs_drop<usize, impl core::ops::impl-Drop-for-T<usize>>`
/// `core::mem::needs_drop<u64, impl core::ops::impl-Drop-for-T<u64>>`
#[inline]
pub unsafe fn f95_needs_drop() -> bool {
    let mut _0: bool;
    let mut _1: bool;
    _1 = f124_drops_nothing();
    _0 = !_1;
    return _0;
}

/// `core::mem::needs_drop<demos_follower::Place, impl demos_follower::Place::impl-Drop>`
#[inline]
pub unsafe fn f96_needs_drop() -> bool {
    let mut _0: bool;
    let mut _1: bool;
    _1 = f125_drops_nothing();
    _0 = !_1;
    return _0;
}

/// `std::collections::btree_map::node::impl-Node-K-V-3::clear<usize, demos_follower::Place, impl core::ops::impl-Drop-for-T<usize>, impl demos_follower::Place::impl-Drop>`
pub unsafe fn f97_clear(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: T30_RefSlice;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: T30_RefSlice;
    let mut _10: usize;
    let mut _11: *mut u8;
    let mut _12: ();
    let mut _13: T51_Option;
    let mut _14: *mut u8;
    let mut _15: *mut u8;
    let mut _16: T50_generated_5515cc7a453fbe40;
    let mut _17: T6_Row;
    let mut _18: *mut u8;
    let mut _19: ();
    let mut _20: *mut u8;
    let mut _22: usize;
    let mut _23: u32;
    let mut _24: ();
    let mut _26: *mut u8;
    _1 = _0;
    _2 = _0.wrapping_add(const { rt::pick(12, 16) });
    _5 = _2;
    _3 = f126_deref_mut(_5);
    _4 = 0usize;
    'b0: {
        'l1: loop {
            _7 = _4;
            _22 = _3.f1;
            _20 = _3.f0;
            _9 = T30_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
            _8 = f36_len(_9);
            _6 = _7 < _8;
            if _6 {
                _10 = _4;
                _22 = _3.f1;
                _20 = _3.f0;
                _22 = rt::Int::sub(_22, _10);
                _22 = rt::Int::sub(_22, 1usize);
                _26 = _20.cast::<T5_Node>().wrapping_add(_10).cast::<u8>();
                _11 = _26;
                _12 = f97_clear(_11);
                'b2: {
                    'b3: {
                        {
                            let mut storage = core::mem::MaybeUninit::<T50_generated_5515cc7a453fbe40>::uninit();
                            _15 = (&raw mut storage).cast::<u8>();
                            _14 = _1;
                            _13 = f128_pop_first(_14);
                            _23 = rt::Enum::variant_of(&_13);
                            match _23 as u32 {
                                1 => {
                                }
                                _ => {
                                    break 'b3;
                                }
                            }
                            _16 = rt::field::<_, T50_generated_5515cc7a453fbe40>(&_13, 1, 0);
                            _15.cast::<T50_generated_5515cc7a453fbe40>().write(_16);
                            _20 = _15;
                            _24 = f129_drop(_20);
                        }
                        break 'b2;
                    }
                }
                _4 = rt::Int::add(_4, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    _17 = f76_new();
    _20 = _1;
    _24 = f130_drop(_20);
    _20.cast::<T6_Row>().write(_17);
    _18 = _2;
    _19 = f131_truncate(_18, 0usize);
    return ();
}

/// `std::collections::btree_map::node::impl-Drop-for-Node-K-V::drop<usize, demos_follower::Place, impl core::ops::impl-Drop-for-T<usize>, impl demos_follower::Place::impl-Drop>`
#[inline(never)]
pub unsafe fn f98_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f130_drop(_1);
    _1 = _0.wrapping_add(const { rt::pick(12, 16) });
    _5 = f132_drop(_1);
    return ();
}

/// `std::collections::btree_map::node::impl-Node-K-V-3::clear<u64, usize, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>>`
pub unsafe fn f100_clear(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: T30_RefSlice;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: T30_RefSlice;
    let mut _10: usize;
    let mut _11: *mut u8;
    let mut _12: ();
    let mut _13: T36_Option;
    let mut _14: *mut u8;
    let mut _15: *mut u8;
    let mut _16: T35_generated_5515cc7a453fbe40;
    let mut _17: T6_Row;
    let mut _18: *mut u8;
    let mut _19: ();
    let mut _20: *mut u8;
    let mut _22: usize;
    let mut _23: u32;
    let mut _24: ();
    let mut _26: *mut u8;
    _1 = _0;
    _2 = _0.wrapping_add(const { rt::pick(12, 16) });
    _5 = _2;
    _3 = f126_deref_mut(_5);
    _4 = 0usize;
    'b0: {
        'l1: loop {
            _7 = _4;
            _22 = _3.f1;
            _20 = _3.f0;
            _9 = T30_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
            _8 = f36_len(_9);
            _6 = _7 < _8;
            if _6 {
                _10 = _4;
                _22 = _3.f1;
                _20 = _3.f0;
                _22 = rt::Int::sub(_22, _10);
                _22 = rt::Int::sub(_22, 1usize);
                _26 = _20.cast::<T5_Node>().wrapping_add(_10).cast::<u8>();
                _11 = _26;
                _12 = f100_clear(_11);
                'b2: {
                    'b3: {
                        {
                            let mut storage = core::mem::MaybeUninit::<T35_generated_5515cc7a453fbe40>::uninit();
                            _15 = (&raw mut storage).cast::<u8>();
                            _14 = _1;
                            _13 = f136_pop_first(_14);
                            _23 = rt::Enum::variant_of(&_13);
                            match _23 as u32 {
                                1 => {
                                }
                                _ => {
                                    break 'b3;
                                }
                            }
                            _16 = rt::field::<_, T35_generated_5515cc7a453fbe40>(&_13, 1, const { rt::pick_layout(4, 8, 8) });
                            _15.cast::<T35_generated_5515cc7a453fbe40>().write(_16);
                            _20 = _15;
                            _24 = f137_drop(_20);
                        }
                        break 'b2;
                    }
                }
                _4 = rt::Int::add(_4, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    _17 = f76_new();
    _20 = _1;
    _24 = f138_drop(_20);
    _20.cast::<T6_Row>().write(_17);
    _18 = _2;
    _19 = f139_truncate(_18, 0usize);
    return ();
}

/// `std::collections::btree_map::node::impl-Drop-for-Node-K-V::drop<u64, usize, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>>`
#[inline(never)]
pub unsafe fn f101_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f138_drop(_1);
    _1 = _0.wrapping_add(const { rt::pick(12, 16) });
    _5 = f140_drop(_1);
    return ();
}

/// `std::collections::btree_map::block::impl-Block-K-V::empty<usize, demos_follower::Place>`
/// `std::collections::btree_map::block::impl-Block-K-V::empty<u64, usize>`
#[inline]
pub unsafe fn f102_empty() -> T7_Block {
    let mut _0: T7_Block;
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    _3 = core::ptr::without_provenance_mut::<u8>(0usize);
    _2 = _3.with_addr(1073741824usize);
    _1 = _2;
    _0 = T7_Block { f0: rt::non_null_field(_1) };
    return _0;
}

/// `alloc::vec::buffer::dangling_address<std::collections::btree_map::node::Node<usize, demos_follower::Place>>`
/// `alloc::vec::buffer::dangling_address<std::collections::btree_map::node::Node<u64, usize>>`
#[inline]
pub unsafe fn f103_dangling_address() -> usize {
    let mut _0: usize;
    let mut _1: usize;
    let mut _2: bool;
    _1 = align_of::<T5_Node>();
    _2 = _1 < 16usize;
    if _2 {
        _0 = 16usize;
    } else {
        _0 = _1;
    }
    return _0;
}

/// `std::collections::btree_map::by_key::impl-RawMap-K-V::get_by<usize, demos_follower::Place, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<usize, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>>>`
#[inline]
pub unsafe fn f106_get_by(mut _0: *mut u8, mut _1: T7_Block) -> T38_Option {
    let mut _2: T38_Option;
    let mut _3: *mut u8;
    let mut _4: usize;
    _3 = _0;
    _4 = _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().read();
    _2 = f141_look_up(_3, _4, _1);
    return _2;
}

/// `std::collections::btree_map::by_key::impl-RawMap-K-V-2::insert_by<usize, demos_follower::Place, impl core::ops::impl-Drop-for-T<usize>, impl demos_follower::Place::impl-Drop, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<usize, impl core::cmp::scalars::impl-Ord-for-usize>>`
#[inline(never)]
pub unsafe fn f107_insert_by(mut _0: *mut u8, mut _1: usize, mut _2: T33_Place, mut _3: T10_Global) -> T32_Option {
    let mut _4: *mut u8;
    let mut _5: T32_Option;
    let mut _6: *mut u8;
    let mut _7: T60_Result;
    let mut _8: T61_Position;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: T62_generated_6fd323230fcf4bdc;
    let mut _12: *mut u8;
    let mut _13: T11_Trend;
    let mut _14: usize;
    let mut _15: T59_Key;
    let mut _16: *mut u8;
    let mut _17: usize;
    let mut _18: T32_Option;
    let mut _19: T33_Place;
    let mut _20: T37_generated_5515cc7a453fbe40;
    let mut _21: *mut u8;
    let mut _22: *mut u8;
    let mut _23: usize;
    let mut _24: *mut u8;
    let mut _25: T11_Trend;
    let mut _26: T11_Trend;
    let mut _27: bool;
    let mut _28: T61_Position;
    let mut _30: *mut u8;
    let mut _31: T61_Position;
    let mut _32: T50_generated_5515cc7a453fbe40;
    let mut _33: usize;
    let mut _34: T32_Option;
    let mut _35: *mut u8;
    let mut _36: ();
    let mut _37: usize;
    let mut _38: usize;
    let mut _39: usize;
    let mut _40: *mut u8;
    let mut _43: u32;
    let mut _44: ();
    {
        let mut storage = core::mem::MaybeUninit::<usize>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _4.cast::<usize>().write(_1);
        _12 = _0;
        _13 = _0.wrapping_add(const { rt::pick(28, 48) }).cast::<T11_Trend>().read();
        _14 = _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().read();
        _16 = _4;
        _15 = T59_Key { f0: rt::non_null_field(_16), f1: _3 };
        _11 = f142_find_mut(_12, _13, _14, _15);
        _6 = _11.f0;
        _7 = _11.f1;
        _8 = _11.f2;
        _43 = rt::Enum::variant_of(&_7);
        match _43 as u32 {
            0 => {
                _17 = rt::field::<_, usize>(&_7, 0, const { rt::pick(4, 8) });
                _21 = _6;
                _20 = f143_at_mut(_21, _17);
                _40 = _20.f1;
                _22 = _40;
                _19 = f144_replace(_22, _2);
                _18 = T32_Option::v1(_19);
                _40 = _4;
                _44 = f35_drop(_40);
                return _18;
            }
            1 => {
                _23 = rt::field::<_, usize>(&_7, 1, const { rt::pick(4, 8) });
                _9 = _23;
            }
            _ => {
                rt::unreachable();
            }
        }
        _24 = _6;
        _10 = f91_len(_24);
        _26 = _0.wrapping_add(const { rt::pick(28, 48) }).cast::<T11_Trend>().read();
        _25 = f145_after(_26, _9, _10);
        _0.wrapping_add(const { rt::pick(28, 48) }).cast::<T11_Trend>().write(_25);
        _27 = _10 >= 63usize;
        if _27 {
            _31 = _8;
            _33 = _4.cast::<usize>().read();
            _32 = T50_generated_5515cc7a453fbe40 { f0: _33, f1: _2 };
            _30 = _0;
            _28 = f146_insert_at(_30, _31, _32);
            _34 = T32_Option::v0();
            return _34;
        }
        _35 = _6;
        _37 = _4.cast::<usize>().read();
        _36 = f147_insert(_35, _9, _37, _2);
        _39 = _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().read();
        _38 = f148_one_more(_39);
        _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().write(_38);
        _5 = T32_Option::v0();
        return _5;
    }
    rt::unreachable()
}

/// `std::collections::btree_map::methods::impl-RawMap-K-V-3::remove_entry<usize, demos_follower::Place, impl core::cmp::scalars::impl-Ord-for-usize, impl core::ops::impl-Drop-for-T<usize>, impl demos_follower::Place::impl-Drop, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>>`
pub unsafe fn f108_remove_entry(mut _0: *mut u8, mut _1: *mut u8) -> T51_Option {
    let mut _2: T51_Option;
    let mut _4: *mut u8;
    let mut _5: T7_Block;
    _5 = T7_Block { f0: rt::non_null_field(_1) };
    _4 = _0;
    _2 = f149_remove_by(_4, _5);
    return _2;
}

/// `std::collections::btree_map::by_key::impl-RawMap-K-V-2::insert_by<u64, usize, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<u64, impl core::cmp::scalars::impl-Ord-for-u64>>`
#[inline(never)]
pub unsafe fn f109_insert_by(mut _0: *mut u8, mut _1: u64, mut _2: usize, mut _3: T10_Global) -> T0_Option {
    let mut _4: *mut u8;
    let mut _5: T0_Option;
    let mut _6: *mut u8;
    let mut _7: T60_Result;
    let mut _8: T61_Position;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: T62_generated_6fd323230fcf4bdc;
    let mut _12: *mut u8;
    let mut _13: T11_Trend;
    let mut _14: usize;
    let mut _15: T59_Key;
    let mut _16: *mut u8;
    let mut _17: usize;
    let mut _18: T0_Option;
    let mut _19: usize;
    let mut _20: T37_generated_5515cc7a453fbe40;
    let mut _21: *mut u8;
    let mut _22: *mut u8;
    let mut _23: usize;
    let mut _24: *mut u8;
    let mut _25: T11_Trend;
    let mut _26: T11_Trend;
    let mut _27: bool;
    let mut _28: T61_Position;
    let mut _30: *mut u8;
    let mut _31: T61_Position;
    let mut _32: T35_generated_5515cc7a453fbe40;
    let mut _33: u64;
    let mut _34: T0_Option;
    let mut _35: *mut u8;
    let mut _36: ();
    let mut _37: u64;
    let mut _38: usize;
    let mut _39: usize;
    let mut _40: *mut u8;
    let mut _43: u32;
    let mut _44: ();
    {
        let mut storage = core::mem::MaybeUninit::<u64>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _4.cast::<u64>().write(_1);
        _12 = _0;
        _13 = _0.wrapping_add(const { rt::pick(28, 48) }).cast::<T11_Trend>().read();
        _14 = _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().read();
        _16 = _4;
        _15 = T59_Key { f0: rt::non_null_field(_16), f1: _3 };
        _11 = f150_find_mut(_12, _13, _14, _15);
        _6 = _11.f0;
        _7 = _11.f1;
        _8 = _11.f2;
        _43 = rt::Enum::variant_of(&_7);
        match _43 as u32 {
            0 => {
                _17 = rt::field::<_, usize>(&_7, 0, const { rt::pick(4, 8) });
                _21 = _6;
                _20 = f151_at_mut(_21, _17);
                _40 = _20.f1;
                _22 = _40;
                _19 = f152_replace(_22, _2);
                _18 = T0_Option::v1(_19);
                _40 = _4;
                _44 = f35_drop(_40);
                return _18;
            }
            1 => {
                _23 = rt::field::<_, usize>(&_7, 1, const { rt::pick(4, 8) });
                _9 = _23;
            }
            _ => {
                rt::unreachable();
            }
        }
        _24 = _6;
        _10 = f91_len(_24);
        _26 = _0.wrapping_add(const { rt::pick(28, 48) }).cast::<T11_Trend>().read();
        _25 = f145_after(_26, _9, _10);
        _0.wrapping_add(const { rt::pick(28, 48) }).cast::<T11_Trend>().write(_25);
        _27 = _10 >= 63usize;
        if _27 {
            _31 = _8;
            _33 = _4.cast::<u64>().read();
            _32 = T35_generated_5515cc7a453fbe40 { f0: _33, f1: _2 };
            _30 = _0;
            _28 = f153_insert_at(_30, _31, _32);
            _34 = T0_Option::v0();
            return _34;
        }
        _35 = _6;
        _37 = _4.cast::<u64>().read();
        _36 = f154_insert(_35, _9, _37, _2);
        _39 = _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().read();
        _38 = f148_one_more(_39);
        _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().write(_38);
        _5 = T0_Option::v0();
        return _5;
    }
    rt::unreachable()
}

/// `std::collections::btree_map::methods::impl-RawMap-K-V-3::remove_entry<u64, usize, impl core::cmp::scalars::impl-Ord-for-u64, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>>`
pub unsafe fn f110_remove_entry(mut _0: *mut u8, mut _1: *mut u8) -> T36_Option {
    let mut _2: T36_Option;
    let mut _4: *mut u8;
    let mut _5: T7_Block;
    _5 = T7_Block { f0: rt::non_null_field(_1) };
    _4 = _0;
    _2 = f155_remove_by(_4, _5);
    return _2;
}

/// `std::collections::btree_map::block::impl-Block-K-V-2::slots<u64, usize>`
#[inline(always)]
pub unsafe fn f116_slots(mut _0: *mut u8, mut _1: usize, mut _2: usize, mut _3: usize) -> T47_generated_5515cc7a453fbe40 {
    let mut _4: T47_generated_5515cc7a453fbe40;
    let mut _5: *mut u8;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: usize;
    let mut _9: *mut u8;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: *mut u8;
    let mut _14: usize;
    let mut _15: usize;
    let mut _16: usize;
    let mut _17: usize;
    let mut _18: usize;
    let mut _19: usize;
    let mut _20: usize;
    let mut _21: *mut u8;
    let mut _22: usize;
    let mut _23: usize;
    let mut _24: *mut u8;
    let mut _25: T30_RefSlice;
    let mut _26: T30_RefSlice;
    let mut _27: *mut u8;
    let mut _28: T30_RefSlice;
    let mut _29: T30_RefSlice;
    let mut _30: *mut u8;
    let mut _31: *mut u8;
    let mut _33: usize;
    _11 = size_of::<T52_Slot>();
    _12 = size_of::<T43_Slot>();
    _13 = rt::non_null(_0.cast::<*mut u8>().read());
    _5 = _13;
    _14 = align_of::<u64>();
    _15 = align_of::<usize>();
    _6 = f119_alignment(_14, _15);
    _17 = _5.addr();
    _16 = f120_usable(_17, _2, _6);
    _7 = _5.with_addr(_16);
    _18 = size_of::<u64>();
    _19 = size_of::<usize>();
    _20 = align_of::<usize>();
    _8 = f121_distance_by(_3, _1, _2, _18, _19, _20);
    _21 = _7;
    _24 = _7;
    _23 = _24.addr();
    _22 = rt::Int::add(_23, _8);
    _9 = _21.with_addr(_22);
    _10 = rt::Int::sub(_2, _1);
    _27 = _7;
    _26 = f122_from_raw_parts(_27, _10);
    _33 = _26.f1;
    _31 = _26.f0;
    _25 = T30_RefSlice { f0: rt::non_null_field(_31), f1: _33 };
    _30 = _9;
    _29 = f122_from_raw_parts(_30, _10);
    _33 = _29.f1;
    _31 = _29.f0;
    _28 = T30_RefSlice { f0: rt::non_null_field(_31), f1: _33 };
    _4 = T47_generated_5515cc7a453fbe40 { f0: _25, f1: _28 };
    return _4;
}

/// `alloc::vec::slot<std::collections::btree_map::node::Node<usize, demos_follower::Place>>`
/// `alloc::vec::slot<std::collections::btree_map::node::Node<u64, usize>>`
#[inline]
pub unsafe fn f118_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T5_Node>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _2 = _3.with_addr(_4);
    return _2;
}

/// `std::collections::btree_map::block::alignment`
#[inline(always)]
pub unsafe fn f119_alignment(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize;
    let mut _3: bool;
    _3 = _0 < _1;
    if _3 {
        _2 = _1;
    } else {
        _2 = _0;
    }
    return _2;
}

/// `std::collections::btree_map::block::usable`
#[inline(always)]
pub unsafe fn f120_usable(mut _0: usize, mut _1: usize, mut _2: usize) -> usize {
    let mut _3: usize;
    let mut _4: bool;
    let mut _5: bool;
    let mut _6: usize;
    let mut _7: usize;
    'b0: {
        'b1: {
            _6 = rt::Int::rem(1073741824usize, _2);
            _4 = _6 != 0usize;
            if _4 {
            } else {
                break 'b1;
            }
            _5 = _1 == 0usize;
            if _5 {
            } else {
                break 'b1;
            }
            _7 = _2;
            return _7;
        }
    }
    _3 = _0;
    return _3;
}

/// `std::collections::btree_map::block::distance_by`
#[inline(always)]
pub unsafe fn f121_distance_by(mut _0: usize, mut _1: usize, mut _2: usize, mut _3: usize, mut _4: usize, mut _5: usize) -> usize {
    let mut _6: usize;
    let mut _7: bool;
    let mut _8: usize;
    _7 = f158_has_shortcut(_3, _4);
    if _7 {
        _8 = _0;
        return _8;
    }
    _6 = f159_distance(_1, _2, _3, _4, _5);
    return _6;
}

/// `core::slice::from_raw_parts<core::slot::Slot<usize>>`
/// `core::slice::from_raw_parts<core::slot::Slot<demos_follower::Place>>`
/// `core::slice::from_raw_parts<core::slot::Slot<u64>>`
#[inline]
pub unsafe fn f122_from_raw_parts(mut _0: *mut u8, mut _1: usize) -> T30_RefSlice {
    let mut _2: T30_RefSlice;
    let mut _3: T30_RefSlice;
    let mut _4: T30_RefSlice;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _8: usize;
    _5 = _0;
    _4 = T30_RefSlice { f0: rt::non_null_field(_5), f1: _1 };
    _8 = _4.f1;
    _6 = _4.f0;
    _3 = T30_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _8 = _3.f1;
    _6 = _3.f0;
    _2 = T30_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    return _2;
}

/// `core::ops::impl-Drop-for-T::drops_nothing<usize>`
/// `core::ops::impl-Drop-for-T::drops_nothing<u64>`
/// `core::slot::impl-Drop-for-Slot-T::drops_nothing<usize>`
/// `core::slot::impl-Drop-for-Slot-T::drops_nothing<demos_follower::Place>`
/// `core::slot::impl-Drop-for-Slot-T::drops_nothing<u64>`
#[inline]
pub unsafe fn f124_drops_nothing() -> bool {
    let mut _0: bool;
    _0 = true;
    return _0;
}

/// `core::ops::Drop::drops_nothing<demos_follower::Place, impl demos_follower::Place::impl-Drop>`
/// `core::ops::Drop::drops_nothing<std::collections::btree_map::node::Node<usize, demos_follower::Place>, impl std::collections::btree_map::node::impl-Drop-for-Node-K-V<usize, demos_follower::Place, impl core::ops::impl-Drop-for-T<usize>, impl demos_follower::Place::impl-Drop>>`
/// `core::ops::Drop::drops_nothing<std::collections::btree_map::node::Node<u64, usize>, impl std::collections::btree_map::node::impl-Drop-for-Node-K-V<u64, usize, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>>>`
#[inline]
pub unsafe fn f125_drops_nothing() -> bool {
    let mut _0: bool;
    _0 = false;
    return _0;
}

/// `alloc::vec::impl-DerefSliceMut-for-Vec-T-A::deref_mut<std::collections::btree_map::node::Node<usize, demos_follower::Place>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::impl-DerefSliceMut-for-Vec-T-A::deref_mut<std::collections::btree_map::node::Node<u64, usize>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f126_deref_mut(mut _0: *mut u8) -> T30_RefSlice {
    let mut _1: T30_RefSlice;
    let mut _2: T30_RefSlice;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T30_RefSlice;
    let mut _6: T30_RefSlice;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _12: usize;
    _4 = _0;
    _3 = _4;
    _8 = rt::non_null(_3.cast::<*mut u8>().read());
    _7 = _8;
    _9 = _3.wrapping_add(const { rt::pick(8, 16) }).cast::<usize>().read();
    _6 = f160_from_raw_parts_mut(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T30_RefSlice { f0: rt::non_null_field(_10), f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T30_RefSlice { f0: rt::non_null_field(_10), f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T30_RefSlice { f0: rt::non_null_field(_10), f1: _12 };
    return _1;
}

/// `std::collections::btree_map::row::impl-Row-K-V::pop_first<usize, demos_follower::Place>`
#[inline]
pub unsafe fn f128_pop_first(mut _0: *mut u8) -> T51_Option {
    let mut _1: T51_Option;
    let mut _2: usize;
    let mut _3: T30_RefSlice;
    let mut _4: T30_RefSlice;
    let mut _5: T50_generated_5515cc7a453fbe40;
    let mut _6: bool;
    let mut _7: u16;
    let mut _8: T51_Option;
    let mut _9: u16;
    let mut _10: T47_generated_5515cc7a453fbe40;
    let mut _12: *mut u8;
    let mut _13: usize;
    let mut _14: usize;
    let mut _15: u16;
    let mut _16: u16;
    let mut _17: usize;
    let mut _18: usize;
    let mut _19: *mut u8;
    let mut _20: T33_Place;
    let mut _21: usize;
    let mut _22: *mut u8;
    let mut _24: *mut u8;
    let mut _25: usize;
    let mut _26: ();
    let mut _27: u16;
    let mut _28: u16;
    let mut _29: u16;
    let mut _30: usize;
    let mut _31: *mut u8;
    let mut _32: usize;
    let mut _33: usize;
    let mut _34: u16;
    let mut _35: u16;
    let mut _36: u16;
    let mut _37: u16;
    let mut _38: *mut u8;
    let mut _40: usize;
    let mut _44: *mut u8;
    _7 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
    _6 = _7 == 0u16;
    if _6 {
        _8 = T51_Option::v0();
        return _8;
    }
    _9 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _2 = _9 as usize;
    _15 = _0.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _13 = _15 as usize;
    _16 = _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _14 = _16 as usize;
    _12 = _0;
    _10 = f161_slots_mut_by(_12, _2, _13, _14);
    _3 = _10.f0;
    _4 = _10.f1;
    _18 = 0usize;
    _40 = _3.f1;
    _38 = _3.f0;
    _40 = rt::Int::sub(_40, _18);
    _40 = rt::Int::sub(_40, 1usize);
    _44 = _38.cast::<T43_Slot>().wrapping_add(_18).cast::<u8>();
    _19 = _44;
    _17 = f162_take(_19);
    _21 = 0usize;
    _40 = _4.f1;
    _38 = _4.f0;
    _40 = rt::Int::sub(_40, _21);
    _40 = rt::Int::sub(_40, 1usize);
    _44 = _38.cast::<T44_Slot>().wrapping_add(_21).cast::<u8>();
    _22 = _44;
    _20 = f163_take(_22);
    _5 = T50_generated_5515cc7a453fbe40 { f0: _17, f1: _20 };
    _25 = rt::Int::add(_2, 1usize);
    _24 = _0;
    _26 = f164_move_start(_24, _2, _25);
    _27 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _28 = rt::Int::add(_27, 1u16);
    _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().write(_28);
    _31 = _0;
    _34 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _32 = _34 as usize;
    _35 = _0.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _33 = _35 as usize;
    _30 = f165_shortcut(_31, _32, _33);
    _29 = rt::exact!(_30, usize, u16);
    _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().write(_29);
    _36 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
    _37 = rt::Int::sub(_36, 1u16);
    _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().write(_37);
    _1 = T51_Option::v1(_5);
    return _1;
}

/// `core::ops::impl-Drop-for-A-B::drop<usize, demos_follower::Place, impl core::ops::impl-Drop-for-T<usize>, impl demos_follower::Place::impl-Drop>`
#[inline]
pub unsafe fn f129_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f35_drop(_1);
    _1 = _0.wrapping_add(const { rt::pick_layout(4, 8, 8) });
    _5 = f166_drop(_1);
    return ();
}

/// `std::collections::btree_map::row::impl-Drop-for-Row-K-V::drop<usize, demos_follower::Place, impl core::ops::impl-Drop-for-T<usize>, impl demos_follower::Place::impl-Drop>`
#[inline]
pub unsafe fn f130_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: usize;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: bool;
    let mut _7: u16;
    let mut _8: T66_generated_2ddfb47c19085556;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: u16;
    let mut _13: u16;
    let mut _14: u16;
    let mut _15: *mut u8;
    let mut _16: T7_Block;
    let mut _17: T7_Block;
    let mut _18: u16;
    let mut _19: u16;
    let mut _20: u16;
    let mut _21: u16;
    let mut _22: T67_generated_6fd323230fcf4bdc;
    let mut _23: bool;
    let mut _24: bool;
    let mut _25: T30_RefSlice;
    let mut _26: T30_RefSlice;
    let mut _27: usize;
    let mut _28: T47_generated_5515cc7a453fbe40;
    let mut _29: *mut u8;
    let mut _30: bool;
    let mut _31: usize;
    let mut _32: *mut u8;
    let mut _33: ();
    let mut _34: usize;
    let mut _35: *mut u8;
    let mut _36: ();
    let mut _37: ();
    let mut _38: T7_Block;
    let mut _39: *mut u8;
    let mut _41: usize;
    let mut _43: ();
    let mut _45: *mut u8;
    _1 = _0;
    {
        let mut storage = core::mem::MaybeUninit::<T7_Block>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _7 = _1.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
        _6 = _7 == 0u16;
        if _6 {
            _39 = _0;
            _43 = f35_drop(_39);
            return ();
        }
        _12 = _1.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
        _9 = _12 as usize;
        _13 = _1.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
        _10 = _13 as usize;
        _14 = _1.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
        _11 = _14 as usize;
        _8 = T66_generated_2ddfb47c19085556 { f0: _9, f1: _10, f2: _11 };
        _2 = _8.f0;
        _3 = _8.f1;
        _4 = _8.f2;
        _15 = _1;
        _16 = f102_empty();
        _17 = f168_replace(_15, _16);
        _5.cast::<T7_Block>().write(_17);
        _22 = T67_generated_6fd323230fcf4bdc { f0: 0u16, f1: 0u16, f2: 0u16, f3: 0u16 };
        _18 = _22.f0;
        _19 = _22.f1;
        _20 = _22.f2;
        _21 = _22.f3;
        _1.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().write(_18);
        _1.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().write(_19);
        _1.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().write(_20);
        _1.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().write(_21);
        'b0: {
            'b1: {
                'b2: {
                    'b3: {
                        _23 = f95_needs_drop();
                        if _23 {
                        } else {
                            break 'b3;
                        }
                        break 'b2;
                    }
                    _24 = f96_needs_drop();
                    if _24 {
                    } else {
                        break 'b1;
                    }
                }
                _29 = _5;
                _28 = f169_slots_mut(_29, _2, _4);
                _25 = _28.f0;
                _26 = _28.f1;
                _27 = 0usize;
                'b4: {
                    'l5: loop {
                        _30 = _27 < _3;
                        if _30 {
                            _31 = _27;
                            _41 = _25.f1;
                            _39 = _25.f0;
                            _41 = rt::Int::sub(_41, _31);
                            _41 = rt::Int::sub(_41, 1usize);
                            _45 = _39.cast::<T43_Slot>().wrapping_add(_31).cast::<u8>();
                            _32 = _45;
                            _33 = f170_clear(_32);
                            _34 = _27;
                            _41 = _26.f1;
                            _39 = _26.f0;
                            _41 = rt::Int::sub(_41, _34);
                            _41 = rt::Int::sub(_41, 1usize);
                            _45 = _39.cast::<T44_Slot>().wrapping_add(_34).cast::<u8>();
                            _35 = _45;
                            _36 = f171_clear(_35);
                            _27 = rt::Int::add(_27, 1usize);
                        } else {
                            break 'b4;
                        }
                    }
                }
                break 'b0;
            }
        }
        _38 = _5.cast::<T7_Block>().read();
        _37 = f172_free(_38, _2, _4);
    }
    _39 = _0;
    _43 = f35_drop(_39);
    return ();
}

/// `alloc::vec::impl-Vec-T-A-2::truncate<std::collections::btree_map::node::Node<usize, demos_follower::Place>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl std::collections::btree_map::node::impl-Drop-for-Node-K-V<usize, demos_follower::Place, impl core::ops::impl-Drop-for-T<usize>, impl demos_follower::Place::impl-Drop>>`
pub unsafe fn f131_truncate(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: *mut u8;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: bool;
    let mut _9: bool;
    let mut _10: bool;
    let mut _11: bool;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: *mut u8;
    _7 = _0;
    _2 = _7;
    _3 = f125_drops_nothing();
    _9 = _1 == 0usize;
    _8 = _3 & _9;
    if _8 {
        _2.wrapping_add(const { rt::pick(8, 16) }).cast::<usize>().write(_1);
        return ();
    }
    _4 = _2.wrapping_add(const { rt::pick(8, 16) }).cast::<usize>().read();
    _10 = _4 <= _1;
    if _10 {
        return ();
    }
    _2.wrapping_add(const { rt::pick(8, 16) }).cast::<usize>().write(_1);
    if _3 {
        return ();
    }
    _5 = rt::non_null(_2.cast::<*mut u8>().read());
    _6 = _1;
    'b0: {
        'l1: loop {
            _11 = _6 != _4;
            if _11 {
                _12 = f118_slot(_5, _6);
                _14 = _12;
                _13 = f98_drop(_14);
                _6 = rt::Int::add(_6, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<std::collections::btree_map::node::Node<usize, demos_follower::Place>, alloc::alloc::Global, impl std::collections::btree_map::node::impl-Drop-for-Node-K-V<usize, demos_follower::Place, impl core::ops::impl-Drop-for-T<usize>, impl demos_follower::Place::impl-Drop>, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f132_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: T9_Header;
    let mut _3: *mut u8;
    let mut _4: ();
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T10_Global;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: ();
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: T10_Global;
    let mut _15: *mut u8;
    let mut _19: ();
    _1 = _0;
    _3 = _1;
    _4 = f131_truncate(_3, 0usize);
    _2 = _1.cast::<T9_Header>().read();
    {
        let mut storage = core::mem::MaybeUninit::<T10_Global>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _6 = _1.wrapping_add(const { rt::pick(12, 24) });
        _7 = _6.cast::<T10_Global>().read();
        _5.cast::<T10_Global>().write(_7);
        _8 = _5;
        _9 = _2.f0;
        _11 = _2.f1;
        _10 = f174_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(const { rt::pick(12, 24) });
        _14 = _5.cast::<T10_Global>().read();
        _12.cast::<T10_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(const { rt::pick(12, 24) });
    _19 = f35_drop(_15);
    return ();
}

/// `std::collections::btree_map::row::impl-Row-K-V::pop_first<u64, usize>`
#[inline]
pub unsafe fn f136_pop_first(mut _0: *mut u8) -> T36_Option {
    let mut _1: T36_Option;
    let mut _2: usize;
    let mut _3: T30_RefSlice;
    let mut _4: T30_RefSlice;
    let mut _5: T35_generated_5515cc7a453fbe40;
    let mut _6: bool;
    let mut _7: u16;
    let mut _8: T36_Option;
    let mut _9: u16;
    let mut _10: T47_generated_5515cc7a453fbe40;
    let mut _12: *mut u8;
    let mut _13: usize;
    let mut _14: usize;
    let mut _15: u16;
    let mut _16: u16;
    let mut _17: u64;
    let mut _18: usize;
    let mut _19: *mut u8;
    let mut _20: usize;
    let mut _21: usize;
    let mut _22: *mut u8;
    let mut _24: *mut u8;
    let mut _25: usize;
    let mut _26: ();
    let mut _27: u16;
    let mut _28: u16;
    let mut _29: u16;
    let mut _30: usize;
    let mut _31: *mut u8;
    let mut _32: usize;
    let mut _33: usize;
    let mut _34: u16;
    let mut _35: u16;
    let mut _36: u16;
    let mut _37: u16;
    let mut _38: *mut u8;
    let mut _40: usize;
    let mut _44: *mut u8;
    _7 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
    _6 = _7 == 0u16;
    if _6 {
        _8 = T36_Option::v0();
        return _8;
    }
    _9 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _2 = _9 as usize;
    _15 = _0.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _13 = _15 as usize;
    _16 = _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _14 = _16 as usize;
    _12 = _0;
    _10 = f177_slots_mut_by(_12, _2, _13, _14);
    _3 = _10.f0;
    _4 = _10.f1;
    _18 = 0usize;
    _40 = _3.f1;
    _38 = _3.f0;
    _40 = rt::Int::sub(_40, _18);
    _40 = rt::Int::sub(_40, 1usize);
    _44 = _38.cast::<T52_Slot>().wrapping_add(_18).cast::<u8>();
    _19 = _44;
    _17 = f178_take(_19);
    _21 = 0usize;
    _40 = _4.f1;
    _38 = _4.f0;
    _40 = rt::Int::sub(_40, _21);
    _40 = rt::Int::sub(_40, 1usize);
    _44 = _38.cast::<T43_Slot>().wrapping_add(_21).cast::<u8>();
    _22 = _44;
    _20 = f162_take(_22);
    _5 = T35_generated_5515cc7a453fbe40 { f0: _17, f1: _20 };
    _25 = rt::Int::add(_2, 1usize);
    _24 = _0;
    _26 = f179_move_start(_24, _2, _25);
    _27 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _28 = rt::Int::add(_27, 1u16);
    _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().write(_28);
    _31 = _0;
    _34 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _32 = _34 as usize;
    _35 = _0.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _33 = _35 as usize;
    _30 = f180_shortcut(_31, _32, _33);
    _29 = rt::exact!(_30, usize, u16);
    _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().write(_29);
    _36 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
    _37 = rt::Int::sub(_36, 1u16);
    _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().write(_37);
    _1 = T36_Option::v1(_5);
    return _1;
}

/// `core::ops::impl-Drop-for-A-B::drop<u64, usize, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>>`
#[inline]
pub unsafe fn f137_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f35_drop(_1);
    _1 = _0.wrapping_add(8);
    _5 = f35_drop(_1);
    return ();
}

/// `std::collections::btree_map::row::impl-Drop-for-Row-K-V::drop<u64, usize, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>>`
#[inline]
pub unsafe fn f138_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: usize;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: bool;
    let mut _7: u16;
    let mut _8: T66_generated_2ddfb47c19085556;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: u16;
    let mut _13: u16;
    let mut _14: u16;
    let mut _15: *mut u8;
    let mut _16: T7_Block;
    let mut _17: T7_Block;
    let mut _18: u16;
    let mut _19: u16;
    let mut _20: u16;
    let mut _21: u16;
    let mut _22: T67_generated_6fd323230fcf4bdc;
    let mut _23: bool;
    let mut _24: bool;
    let mut _25: T30_RefSlice;
    let mut _26: T30_RefSlice;
    let mut _27: usize;
    let mut _28: T47_generated_5515cc7a453fbe40;
    let mut _29: *mut u8;
    let mut _30: bool;
    let mut _31: usize;
    let mut _32: *mut u8;
    let mut _33: ();
    let mut _34: usize;
    let mut _35: *mut u8;
    let mut _36: ();
    let mut _37: ();
    let mut _38: T7_Block;
    let mut _39: *mut u8;
    let mut _41: usize;
    let mut _43: ();
    let mut _45: *mut u8;
    _1 = _0;
    {
        let mut storage = core::mem::MaybeUninit::<T7_Block>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _7 = _1.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
        _6 = _7 == 0u16;
        if _6 {
            _39 = _0;
            _43 = f35_drop(_39);
            return ();
        }
        _12 = _1.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
        _9 = _12 as usize;
        _13 = _1.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
        _10 = _13 as usize;
        _14 = _1.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
        _11 = _14 as usize;
        _8 = T66_generated_2ddfb47c19085556 { f0: _9, f1: _10, f2: _11 };
        _2 = _8.f0;
        _3 = _8.f1;
        _4 = _8.f2;
        _15 = _1;
        _16 = f102_empty();
        _17 = f168_replace(_15, _16);
        _5.cast::<T7_Block>().write(_17);
        _22 = T67_generated_6fd323230fcf4bdc { f0: 0u16, f1: 0u16, f2: 0u16, f3: 0u16 };
        _18 = _22.f0;
        _19 = _22.f1;
        _20 = _22.f2;
        _21 = _22.f3;
        _1.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().write(_18);
        _1.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().write(_19);
        _1.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().write(_20);
        _1.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().write(_21);
        'b0: {
            'b1: {
                'b2: {
                    'b3: {
                        _23 = f95_needs_drop();
                        if _23 {
                        } else {
                            break 'b3;
                        }
                        break 'b2;
                    }
                    _24 = f95_needs_drop();
                    if _24 {
                    } else {
                        break 'b1;
                    }
                }
                _29 = _5;
                _28 = f183_slots_mut(_29, _2, _4);
                _25 = _28.f0;
                _26 = _28.f1;
                _27 = 0usize;
                'b4: {
                    'l5: loop {
                        _30 = _27 < _3;
                        if _30 {
                            _31 = _27;
                            _41 = _25.f1;
                            _39 = _25.f0;
                            _41 = rt::Int::sub(_41, _31);
                            _41 = rt::Int::sub(_41, 1usize);
                            _45 = _39.cast::<T52_Slot>().wrapping_add(_31).cast::<u8>();
                            _32 = _45;
                            _33 = f170_clear(_32);
                            _34 = _27;
                            _41 = _26.f1;
                            _39 = _26.f0;
                            _41 = rt::Int::sub(_41, _34);
                            _41 = rt::Int::sub(_41, 1usize);
                            _45 = _39.cast::<T43_Slot>().wrapping_add(_34).cast::<u8>();
                            _35 = _45;
                            _36 = f170_clear(_35);
                            _27 = rt::Int::add(_27, 1usize);
                        } else {
                            break 'b4;
                        }
                    }
                }
                break 'b0;
            }
        }
        _38 = _5.cast::<T7_Block>().read();
        _37 = f185_free(_38, _2, _4);
    }
    _39 = _0;
    _43 = f35_drop(_39);
    return ();
}

/// `alloc::vec::impl-Vec-T-A-2::truncate<std::collections::btree_map::node::Node<u64, usize>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl std::collections::btree_map::node::impl-Drop-for-Node-K-V<u64, usize, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>>>`
pub unsafe fn f139_truncate(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: *mut u8;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: bool;
    let mut _9: bool;
    let mut _10: bool;
    let mut _11: bool;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: *mut u8;
    _7 = _0;
    _2 = _7;
    _3 = f125_drops_nothing();
    _9 = _1 == 0usize;
    _8 = _3 & _9;
    if _8 {
        _2.wrapping_add(const { rt::pick(8, 16) }).cast::<usize>().write(_1);
        return ();
    }
    _4 = _2.wrapping_add(const { rt::pick(8, 16) }).cast::<usize>().read();
    _10 = _4 <= _1;
    if _10 {
        return ();
    }
    _2.wrapping_add(const { rt::pick(8, 16) }).cast::<usize>().write(_1);
    if _3 {
        return ();
    }
    _5 = rt::non_null(_2.cast::<*mut u8>().read());
    _6 = _1;
    'b0: {
        'l1: loop {
            _11 = _6 != _4;
            if _11 {
                _12 = f118_slot(_5, _6);
                _14 = _12;
                _13 = f101_drop(_14);
                _6 = rt::Int::add(_6, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<std::collections::btree_map::node::Node<u64, usize>, alloc::alloc::Global, impl std::collections::btree_map::node::impl-Drop-for-Node-K-V<u64, usize, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>>, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f140_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: T9_Header;
    let mut _3: *mut u8;
    let mut _4: ();
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T10_Global;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: ();
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: T10_Global;
    let mut _15: *mut u8;
    let mut _19: ();
    _1 = _0;
    _3 = _1;
    _4 = f139_truncate(_3, 0usize);
    _2 = _1.cast::<T9_Header>().read();
    {
        let mut storage = core::mem::MaybeUninit::<T10_Global>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _6 = _1.wrapping_add(const { rt::pick(12, 24) });
        _7 = _6.cast::<T10_Global>().read();
        _5.cast::<T10_Global>().write(_7);
        _8 = _5;
        _9 = _2.f0;
        _11 = _2.f1;
        _10 = f174_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(const { rt::pick(12, 24) });
        _14 = _5.cast::<T10_Global>().read();
        _12.cast::<T10_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(const { rt::pick(12, 24) });
    _19 = f35_drop(_15);
    return ();
}

/// `std::collections::btree_map::by_key::look_up<usize, demos_follower::Place, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<usize, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>>>`
#[inline(always)]
pub unsafe fn f141_look_up(mut _0: *mut u8, mut _1: usize, mut _2: T7_Block) -> T38_Option {
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: T60_Result;
    let mut _7: *mut u8;
    let mut _8: usize;
    let mut _9: T38_Option;
    let mut _10: T37_generated_5515cc7a453fbe40;
    let mut _11: *mut u8;
    let mut _12: usize;
    let mut _13: bool;
    let mut _14: usize;
    let mut _15: *mut u8;
    let mut _16: T38_Option;
    let mut _17: *mut u8;
    let mut _18: *mut u8;
    let mut _22: u32;
    _4 = _0;
    'b0: {
        'l1: loop {
            _7 = _4;
            _6 = f188_search_by(_7, _1, _2);
            _22 = rt::Enum::variant_of(&_6);
            match _22 as u32 {
                0 => {
                    _8 = rt::field::<_, usize>(&_6, 0, const { rt::pick(4, 8) });
                    _11 = _4;
                    _10 = f73_at(_11, _8);
                    _9 = T38_Option::v1(_10);
                    return _9;
                }
                1 => {
                    _12 = rt::field::<_, usize>(&_6, 1, const { rt::pick(4, 8) });
                    _5 = _12;
                }
                _ => {
                    rt::unreachable();
                }
            }
            _15 = _4.wrapping_add(const { rt::pick(12, 16) });
            _14 = f88_len(_15);
            _13 = _14 == 0usize;
            if _13 {
                _16 = T38_Option::v0();
                return _16;
            }
            _18 = _4.wrapping_add(const { rt::pick(12, 16) });
            _17 = f90_at(_18, _5);
            _4 = _17;
        }
    }
    rt::unreachable()
}

/// `std::collections::btree_map::by_key::find_mut<usize, demos_follower::Place, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<usize, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<usize, impl core::cmp::scalars::impl-Ord-for-usize>>>`
#[inline(always)]
pub unsafe fn f142_find_mut(mut _0: *mut u8, mut _1: T11_Trend, mut _2: usize, mut _3: T59_Key) -> T62_generated_6fd323230fcf4bdc {
    let mut _5: *mut u8;
    let mut _6: T70_Path;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _11: T60_Result;
    let mut _12: *mut u8;
    let mut _13: usize;
    let mut _14: T62_generated_6fd323230fcf4bdc;
    let mut _15: *mut u8;
    let mut _16: T60_Result;
    let mut _17: T61_Position;
    let mut _18: T70_Path;
    let mut _19: usize;
    let mut _20: usize;
    let mut _21: T62_generated_6fd323230fcf4bdc;
    let mut _22: *mut u8;
    let mut _23: T60_Result;
    let mut _24: T61_Position;
    let mut _25: *mut u8;
    let mut _26: *mut u8;
    let mut _27: T70_Path;
    let mut _31: u32;
    _5 = _0;
    _6 = f189_root();
    'b0: {
        'l1: loop {
            _10 = _5.wrapping_add(const { rt::pick(12, 16) });
            _9 = f88_len(_10);
            _7 = _9 == 0usize;
            _12 = _5;
            _11 = f190_search_along(_12, _1, _2, _3);
            _31 = rt::Enum::variant_of(&_11);
            match _31 as u32 {
                0 => {
                    _13 = rt::field::<_, usize>(&_11, 0, const { rt::pick(4, 8) });
                    _15 = _5;
                    _16 = T60_Result::v0(_13);
                    _18 = _6;
                    _19 = rt::Int::add(_13, 1usize);
                    _17 = f191_after(_18, _19);
                    _14 = T62_generated_6fd323230fcf4bdc { f0: rt::non_null_field(_15), f1: _16, f2: _17, f3: _7 };
                    return _14;
                }
                1 => {
                    _20 = rt::field::<_, usize>(&_11, 1, const { rt::pick(4, 8) });
                    _8 = _20;
                }
                _ => {
                    rt::unreachable();
                }
            }
            if _7 {
                _22 = _5;
                _23 = T60_Result::v1(_8);
                _24 = f191_after(_6, _8);
                _21 = T62_generated_6fd323230fcf4bdc { f0: rt::non_null_field(_22), f1: _23, f2: _24, f3: true };
                return _21;
            }
            _26 = _5.wrapping_add(const { rt::pick(12, 16) });
            _25 = f90_at(_26, _8);
            _5 = _25;
            _27 = f193_to_child(_6, _8);
            _6 = _27;
        }
    }
    rt::unreachable()
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::at_mut<usize, demos_follower::Place>`
#[inline(always)]
pub unsafe fn f143_at_mut(mut _0: *mut u8, mut _1: usize) -> T37_generated_5515cc7a453fbe40 {
    let mut _2: T37_generated_5515cc7a453fbe40;
    let mut _3: T30_RefSlice;
    let mut _4: T30_RefSlice;
    let mut _5: T30_RefSlice;
    let mut _6: T47_generated_5515cc7a453fbe40;
    let mut _8: *mut u8;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: u16;
    let mut _13: u16;
    let mut _14: u16;
    let mut _15: *mut u8;
    let mut _16: *mut u8;
    let mut _17: usize;
    let mut _18: *mut u8;
    let mut _19: usize;
    let mut _20: *mut u8;
    let mut _21: *mut u8;
    let mut _23: usize;
    let mut _27: *mut u8;
    _12 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _9 = _12 as usize;
    _13 = _0.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _10 = _13 as usize;
    _14 = _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _11 = _14 as usize;
    _8 = _0;
    _6 = f161_slots_mut_by(_8, _9, _10, _11);
    _3 = _6.f0;
    _4 = _6.f1;
    _23 = _3.f1;
    _21 = _3.f0;
    _5 = T30_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
    _17 = _1;
    _23 = _5.f1;
    _21 = _5.f0;
    _23 = rt::Int::sub(_23, _17);
    _23 = rt::Int::sub(_23, 1usize);
    _27 = _21.cast::<T43_Slot>().wrapping_add(_17).cast::<u8>();
    _16 = _27;
    _15 = f93_get(_16);
    _19 = _1;
    _23 = _4.f1;
    _21 = _4.f0;
    _23 = rt::Int::sub(_23, _19);
    _23 = rt::Int::sub(_23, 1usize);
    _27 = _21.cast::<T44_Slot>().wrapping_add(_19).cast::<u8>();
    _20 = _27;
    _18 = f93_get(_20);
    _2 = T37_generated_5515cc7a453fbe40 { f0: rt::non_null_field(_15), f1: rt::non_null_field(_18) };
    return _2;
}

/// `core::mem::replace<demos_follower::Place>`
#[inline]
pub unsafe fn f144_replace(mut _0: *mut u8, mut _1: T33_Place) -> T33_Place {
    let mut _2: T33_Place;
    let mut _3: *mut u8;
    let mut _4: T33_Place;
    let mut _5: *mut u8;
    let mut _6: ();
    _3 = _0;
    _5 = _3;
    _4 = _5.cast::<T33_Place>().read();
    _3.cast::<T33_Place>().write(_1);
    _6 = ();
    _2 = _4;
    return _2;
}

/// `std::collections::btree_map::search::impl-Trend::after`
#[inline(always)]
pub unsafe fn f145_after(mut _0: T11_Trend, mut _1: usize, mut _2: usize) -> T11_Trend {
    let mut _3: T11_Trend;
    let mut _4: u16;
    let mut _5: u16;
    let mut _6: u16;
    let mut _7: u16;
    let mut _8: bool;
    let mut _9: u16;
    let mut _10: u16;
    let mut _11: bool;
    let mut _12: u16;
    _12 = _0.f0;
    _6 = rt::Int::shl(_12, 2i32 as u64);
    _8 = _1 == 0usize;
    _7 = _8 as u16;
    _5 = _6 | _7;
    _11 = _1 == _2;
    _10 = _11 as u16;
    _9 = rt::Int::shl(_10, 1i32 as u64);
    _4 = _5 | _9;
    _3 = T11_Trend { f0: _4 };
    return _3;
}

/// `std::collections::btree_map::by_position::impl-RawMap-K-V::insert_at<usize, demos_follower::Place>`
#[inline(never)]
pub unsafe fn f146_insert_at(mut _0: *mut u8, mut _1: T61_Position, mut _2: T50_generated_5515cc7a453fbe40) -> T61_Position {
    let mut _3: T61_Position;
    let mut _4: T61_Position;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _9: bool;
    let mut _10: bool;
    let mut _11: *mut u8;
    let mut _12: T61_Position;
    let mut _13: *mut u8;
    let mut _14: ();
    _7 = _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().read();
    _6 = f148_one_more(_7);
    _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().write(_6);
    _8 = _0;
    _4 = f195_insert_at(_8, _1, _2);
    _11 = _0;
    _10 = f196_is_too_full(_11);
    _9 = !_10;
    if _9 {
        _12 = _4;
        return _12;
    }
    _5 = f197_cut_for(_4);
    _13 = _0;
    _14 = f198_grow(_13, _5);
    _3 = f199_after_split(0usize, _5, _4);
    return _3;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::insert<usize, demos_follower::Place>`
#[inline(always)]
pub unsafe fn f147_insert(mut _0: *mut u8, mut _1: usize, mut _2: usize, mut _3: T33_Place) -> () {
    let mut _4: usize;
    let mut _5: T30_RefSlice;
    let mut _6: T30_RefSlice;
    let mut _7: u16;
    let mut _8: bool;
    let mut _9: bool;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: T71_generated_7f443bcd057b90f4;
    let mut _15: T47_generated_5515cc7a453fbe40;
    let mut _17: *mut u8;
    let mut _18: usize;
    let mut _19: usize;
    let mut _20: usize;
    let mut _21: u16;
    let mut _22: u16;
    let mut _23: u16;
    let mut _24: u16;
    let mut _25: u16;
    let mut _26: usize;
    let mut _27: *mut u8;
    let mut _28: ();
    let mut _29: usize;
    let mut _30: *mut u8;
    let mut _31: ();
    let mut _32: *mut u8;
    let mut _34: usize;
    let mut _38: *mut u8;
    _7 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
    _4 = _7 as usize;
    _10 = _0;
    _11 = _0.wrapping_add(const { rt::pick(6, 10) });
    _12 = _0.wrapping_add(const { rt::pick(8, 12) });
    _13 = _0.wrapping_add(const { rt::pick(10, 14) });
    _9 = f200_try_open(_10, _11, _12, _13, _4, _1);
    _8 = !_9;
    if _8 {
        _14 = f201_out_of_memory();
        rt::unreachable();
    }
    _21 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _18 = _21 as usize;
    _22 = _0.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _19 = _22 as usize;
    _23 = _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _20 = _23 as usize;
    _17 = _0;
    _15 = f161_slots_mut_by(_17, _18, _19, _20);
    _5 = _15.f0;
    _6 = _15.f1;
    _24 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
    _25 = rt::Int::add(_24, 1u16);
    _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().write(_25);
    _26 = _1;
    _34 = _5.f1;
    _32 = _5.f0;
    _34 = rt::Int::sub(_34, _26);
    _34 = rt::Int::sub(_34, 1usize);
    _38 = _32.cast::<T43_Slot>().wrapping_add(_26).cast::<u8>();
    _27 = _38;
    _28 = f202_put(_27, _2);
    _29 = _1;
    _34 = _6.f1;
    _32 = _6.f0;
    _34 = rt::Int::sub(_34, _29);
    _34 = rt::Int::sub(_34, 1usize);
    _38 = _32.cast::<T44_Slot>().wrapping_add(_29).cast::<u8>();
    _30 = _38;
    _31 = f203_put(_30, _3);
    return ();
}

/// `std::collections::btree_map::raw::one_more`
#[inline]
pub unsafe fn f148_one_more(mut _0: usize) -> usize {
    let mut _1: usize;
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: T71_generated_7f443bcd057b90f4;
    _3 = !0usize;
    _2 = _0 == _3;
    if _2 {
        _4 = f201_out_of_memory();
        rt::unreachable();
    }
    _1 = rt::Int::add(_0, 1usize);
    return _1;
}

/// `std::collections::btree_map::by_key::impl-RawMap-K-V-2::remove_by<usize, demos_follower::Place, impl core::ops::impl-Drop-for-T<usize>, impl demos_follower::Place::impl-Drop, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<usize, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>>>`
#[inline]
pub unsafe fn f149_remove_by(mut _0: *mut u8, mut _1: T7_Block) -> T51_Option {
    let mut _2: T51_Option;
    let mut _3: usize;
    let mut _4: *mut u8;
    let mut _5: T60_Result;
    let mut _6: T61_Position;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: bool;
    let mut _11: usize;
    let mut _12: T51_Option;
    let mut _13: *mut u8;
    let mut _14: T62_generated_6fd323230fcf4bdc;
    let mut _15: *mut u8;
    let mut _16: T11_Trend;
    let mut _17: usize;
    let mut _18: T51_Option;
    let mut _19: *mut u8;
    let mut _20: T11_Trend;
    let mut _21: T11_Trend;
    let mut _22: usize;
    let mut _23: bool;
    let mut _24: usize;
    let mut _25: usize;
    let mut _26: T51_Option;
    let mut _27: T50_generated_5515cc7a453fbe40;
    let mut _28: *mut u8;
    let mut _29: T50_generated_5515cc7a453fbe40;
    let mut _30: *mut u8;
    let mut _34: u32;
    _11 = _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().read();
    _10 = _11 == 0usize;
    if _10 {
        _12 = T51_Option::v0();
        return _12;
    }
    _13 = _0;
    _3 = f204_least_in_leaf(_13);
    _15 = _0;
    _16 = _0.wrapping_add(const { rt::pick(30, 50) }).cast::<T11_Trend>().read();
    _17 = _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().read();
    _14 = f205_find_mut(_15, _16, _17, _1);
    _4 = _14.f0;
    _5 = _14.f1;
    _6 = _14.f2;
    _7 = _14.f3;
    'b0: {
        'b1: {
            _34 = rt::Enum::variant_of(&_5);
            match _34 as u32 {
                0 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _8 = rt::field::<_, usize>(&_5, 0, const { rt::pick(4, 8) });
            break 'b0;
        }
        _18 = T51_Option::v0();
        return _18;
    }
    _19 = _4;
    _9 = f91_len(_19);
    _21 = _0.wrapping_add(const { rt::pick(30, 50) }).cast::<T11_Trend>().read();
    _22 = rt::Int::sub(_9, 1usize);
    _20 = f145_after(_21, _8, _22);
    _0.wrapping_add(const { rt::pick(30, 50) }).cast::<T11_Trend>().write(_20);
    'b2: {
        'b3: {
            if _7 {
            } else {
                break 'b3;
            }
            _23 = _9 > _3;
            if _23 {
            } else {
                break 'b3;
            }
            _25 = _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().read();
            _24 = f206_one_fewer(_25);
            _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().write(_24);
            _28 = _4;
            _27 = f207_remove(_28, _8);
            _26 = T51_Option::v1(_27);
            return _26;
        }
    }
    _30 = _0;
    _29 = f208_remove_at(_30, _6);
    _2 = T51_Option::v1(_29);
    return _2;
}

/// `std::collections::btree_map::by_key::find_mut<u64, usize, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<u64, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<u64, impl core::cmp::scalars::impl-Ord-for-u64>>>`
#[inline(always)]
pub unsafe fn f150_find_mut(mut _0: *mut u8, mut _1: T11_Trend, mut _2: usize, mut _3: T59_Key) -> T62_generated_6fd323230fcf4bdc {
    let mut _5: *mut u8;
    let mut _6: T70_Path;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _11: T60_Result;
    let mut _12: *mut u8;
    let mut _13: usize;
    let mut _14: T62_generated_6fd323230fcf4bdc;
    let mut _15: *mut u8;
    let mut _16: T60_Result;
    let mut _17: T61_Position;
    let mut _18: T70_Path;
    let mut _19: usize;
    let mut _20: usize;
    let mut _21: T62_generated_6fd323230fcf4bdc;
    let mut _22: *mut u8;
    let mut _23: T60_Result;
    let mut _24: T61_Position;
    let mut _25: *mut u8;
    let mut _26: *mut u8;
    let mut _27: T70_Path;
    let mut _31: u32;
    _5 = _0;
    _6 = f189_root();
    'b0: {
        'l1: loop {
            _10 = _5.wrapping_add(const { rt::pick(12, 16) });
            _9 = f88_len(_10);
            _7 = _9 == 0usize;
            _12 = _5;
            _11 = f209_search_along(_12, _1, _2, _3);
            _31 = rt::Enum::variant_of(&_11);
            match _31 as u32 {
                0 => {
                    _13 = rt::field::<_, usize>(&_11, 0, const { rt::pick(4, 8) });
                    _15 = _5;
                    _16 = T60_Result::v0(_13);
                    _18 = _6;
                    _19 = rt::Int::add(_13, 1usize);
                    _17 = f191_after(_18, _19);
                    _14 = T62_generated_6fd323230fcf4bdc { f0: rt::non_null_field(_15), f1: _16, f2: _17, f3: _7 };
                    return _14;
                }
                1 => {
                    _20 = rt::field::<_, usize>(&_11, 1, const { rt::pick(4, 8) });
                    _8 = _20;
                }
                _ => {
                    rt::unreachable();
                }
            }
            if _7 {
                _22 = _5;
                _23 = T60_Result::v1(_8);
                _24 = f191_after(_6, _8);
                _21 = T62_generated_6fd323230fcf4bdc { f0: rt::non_null_field(_22), f1: _23, f2: _24, f3: true };
                return _21;
            }
            _26 = _5.wrapping_add(const { rt::pick(12, 16) });
            _25 = f90_at(_26, _8);
            _5 = _25;
            _27 = f193_to_child(_6, _8);
            _6 = _27;
        }
    }
    rt::unreachable()
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::at_mut<u64, usize>`
#[inline(always)]
pub unsafe fn f151_at_mut(mut _0: *mut u8, mut _1: usize) -> T37_generated_5515cc7a453fbe40 {
    let mut _2: T37_generated_5515cc7a453fbe40;
    let mut _3: T30_RefSlice;
    let mut _4: T30_RefSlice;
    let mut _5: T30_RefSlice;
    let mut _6: T47_generated_5515cc7a453fbe40;
    let mut _8: *mut u8;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: u16;
    let mut _13: u16;
    let mut _14: u16;
    let mut _15: *mut u8;
    let mut _16: *mut u8;
    let mut _17: usize;
    let mut _18: *mut u8;
    let mut _19: usize;
    let mut _20: *mut u8;
    let mut _21: *mut u8;
    let mut _23: usize;
    let mut _27: *mut u8;
    _12 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _9 = _12 as usize;
    _13 = _0.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _10 = _13 as usize;
    _14 = _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _11 = _14 as usize;
    _8 = _0;
    _6 = f177_slots_mut_by(_8, _9, _10, _11);
    _3 = _6.f0;
    _4 = _6.f1;
    _23 = _3.f1;
    _21 = _3.f0;
    _5 = T30_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
    _17 = _1;
    _23 = _5.f1;
    _21 = _5.f0;
    _23 = rt::Int::sub(_23, _17);
    _23 = rt::Int::sub(_23, 1usize);
    _27 = _21.cast::<T52_Slot>().wrapping_add(_17).cast::<u8>();
    _16 = _27;
    _15 = f93_get(_16);
    _19 = _1;
    _23 = _4.f1;
    _21 = _4.f0;
    _23 = rt::Int::sub(_23, _19);
    _23 = rt::Int::sub(_23, 1usize);
    _27 = _21.cast::<T43_Slot>().wrapping_add(_19).cast::<u8>();
    _20 = _27;
    _18 = f93_get(_20);
    _2 = T37_generated_5515cc7a453fbe40 { f0: rt::non_null_field(_15), f1: rt::non_null_field(_18) };
    return _2;
}

/// `core::mem::replace<usize>`
#[inline]
pub unsafe fn f152_replace(mut _0: *mut u8, mut _1: usize) -> usize {
    let mut _2: usize;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: ();
    _3 = _0;
    _5 = _3;
    _4 = _5.cast::<usize>().read();
    _3.cast::<usize>().write(_1);
    _6 = ();
    _2 = _4;
    return _2;
}

/// `std::collections::btree_map::by_position::impl-RawMap-K-V::insert_at<u64, usize>`
#[inline(never)]
pub unsafe fn f153_insert_at(mut _0: *mut u8, mut _1: T61_Position, mut _2: T35_generated_5515cc7a453fbe40) -> T61_Position {
    let mut _3: T61_Position;
    let mut _4: T61_Position;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _9: bool;
    let mut _10: bool;
    let mut _11: *mut u8;
    let mut _12: T61_Position;
    let mut _13: *mut u8;
    let mut _14: ();
    _7 = _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().read();
    _6 = f148_one_more(_7);
    _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().write(_6);
    _8 = _0;
    _4 = f212_insert_at(_8, _1, _2);
    _11 = _0;
    _10 = f196_is_too_full(_11);
    _9 = !_10;
    if _9 {
        _12 = _4;
        return _12;
    }
    _5 = f197_cut_for(_4);
    _13 = _0;
    _14 = f214_grow(_13, _5);
    _3 = f199_after_split(0usize, _5, _4);
    return _3;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::insert<u64, usize>`
#[inline(always)]
pub unsafe fn f154_insert(mut _0: *mut u8, mut _1: usize, mut _2: u64, mut _3: usize) -> () {
    let mut _4: usize;
    let mut _5: T30_RefSlice;
    let mut _6: T30_RefSlice;
    let mut _7: u16;
    let mut _8: bool;
    let mut _9: bool;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: T71_generated_7f443bcd057b90f4;
    let mut _15: T47_generated_5515cc7a453fbe40;
    let mut _17: *mut u8;
    let mut _18: usize;
    let mut _19: usize;
    let mut _20: usize;
    let mut _21: u16;
    let mut _22: u16;
    let mut _23: u16;
    let mut _24: u16;
    let mut _25: u16;
    let mut _26: usize;
    let mut _27: *mut u8;
    let mut _28: ();
    let mut _29: usize;
    let mut _30: *mut u8;
    let mut _31: ();
    let mut _32: *mut u8;
    let mut _34: usize;
    let mut _38: *mut u8;
    _7 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
    _4 = _7 as usize;
    _10 = _0;
    _11 = _0.wrapping_add(const { rt::pick(6, 10) });
    _12 = _0.wrapping_add(const { rt::pick(8, 12) });
    _13 = _0.wrapping_add(const { rt::pick(10, 14) });
    _9 = f215_try_open(_10, _11, _12, _13, _4, _1);
    _8 = !_9;
    if _8 {
        _14 = f201_out_of_memory();
        rt::unreachable();
    }
    _21 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _18 = _21 as usize;
    _22 = _0.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _19 = _22 as usize;
    _23 = _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _20 = _23 as usize;
    _17 = _0;
    _15 = f177_slots_mut_by(_17, _18, _19, _20);
    _5 = _15.f0;
    _6 = _15.f1;
    _24 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
    _25 = rt::Int::add(_24, 1u16);
    _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().write(_25);
    _26 = _1;
    _34 = _5.f1;
    _32 = _5.f0;
    _34 = rt::Int::sub(_34, _26);
    _34 = rt::Int::sub(_34, 1usize);
    _38 = _32.cast::<T52_Slot>().wrapping_add(_26).cast::<u8>();
    _27 = _38;
    _28 = f216_put(_27, _2);
    _29 = _1;
    _34 = _6.f1;
    _32 = _6.f0;
    _34 = rt::Int::sub(_34, _29);
    _34 = rt::Int::sub(_34, 1usize);
    _38 = _32.cast::<T43_Slot>().wrapping_add(_29).cast::<u8>();
    _30 = _38;
    _31 = f202_put(_30, _3);
    return ();
}

/// `std::collections::btree_map::by_key::impl-RawMap-K-V-2::remove_by<u64, usize, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<u64, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>>>`
#[inline]
pub unsafe fn f155_remove_by(mut _0: *mut u8, mut _1: T7_Block) -> T36_Option {
    let mut _2: T36_Option;
    let mut _3: usize;
    let mut _4: *mut u8;
    let mut _5: T60_Result;
    let mut _6: T61_Position;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: bool;
    let mut _11: usize;
    let mut _12: T36_Option;
    let mut _13: *mut u8;
    let mut _14: T62_generated_6fd323230fcf4bdc;
    let mut _15: *mut u8;
    let mut _16: T11_Trend;
    let mut _17: usize;
    let mut _18: T36_Option;
    let mut _19: *mut u8;
    let mut _20: T11_Trend;
    let mut _21: T11_Trend;
    let mut _22: usize;
    let mut _23: bool;
    let mut _24: usize;
    let mut _25: usize;
    let mut _26: T36_Option;
    let mut _27: T35_generated_5515cc7a453fbe40;
    let mut _28: *mut u8;
    let mut _29: T35_generated_5515cc7a453fbe40;
    let mut _30: *mut u8;
    let mut _34: u32;
    _11 = _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().read();
    _10 = _11 == 0usize;
    if _10 {
        _12 = T36_Option::v0();
        return _12;
    }
    _13 = _0;
    _3 = f204_least_in_leaf(_13);
    _15 = _0;
    _16 = _0.wrapping_add(const { rt::pick(30, 50) }).cast::<T11_Trend>().read();
    _17 = _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().read();
    _14 = f218_find_mut(_15, _16, _17, _1);
    _4 = _14.f0;
    _5 = _14.f1;
    _6 = _14.f2;
    _7 = _14.f3;
    'b0: {
        'b1: {
            _34 = rt::Enum::variant_of(&_5);
            match _34 as u32 {
                0 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _8 = rt::field::<_, usize>(&_5, 0, const { rt::pick(4, 8) });
            break 'b0;
        }
        _18 = T36_Option::v0();
        return _18;
    }
    _19 = _4;
    _9 = f91_len(_19);
    _21 = _0.wrapping_add(const { rt::pick(30, 50) }).cast::<T11_Trend>().read();
    _22 = rt::Int::sub(_9, 1usize);
    _20 = f145_after(_21, _8, _22);
    _0.wrapping_add(const { rt::pick(30, 50) }).cast::<T11_Trend>().write(_20);
    'b2: {
        'b3: {
            if _7 {
            } else {
                break 'b3;
            }
            _23 = _9 > _3;
            if _23 {
            } else {
                break 'b3;
            }
            _25 = _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().read();
            _24 = f206_one_fewer(_25);
            _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().write(_24);
            _28 = _4;
            _27 = f219_remove(_28, _8);
            _26 = T36_Option::v1(_27);
            return _26;
        }
    }
    _30 = _0;
    _29 = f220_remove_at(_30, _6);
    _2 = T36_Option::v1(_29);
    return _2;
}

/// `std::collections::btree_map::block::has_shortcut`
#[inline(always)]
pub unsafe fn f158_has_shortcut(mut _0: usize, mut _1: usize) -> bool {
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: bool;
    let mut _6: bool;
    'b0: {
        'b1: {
            _3 = _0 != _1;
            if _3 {
            } else {
                break 'b1;
            }
            _4 = _1 != 0usize;
            if _4 {
            } else {
                break 'b1;
            }
            _5 = _0 <= 256usize;
            if _5 {
            } else {
                break 'b1;
            }
            _6 = _1 <= 256usize;
            if _6 {
            } else {
                break 'b1;
            }
            _2 = true;
            break 'b0;
        }
        _2 = false;
    }
    return _2;
}

/// `std::collections::btree_map::block::distance`
#[inline(always)]
pub unsafe fn f159_distance(mut _0: usize, mut _1: usize, mut _2: usize, mut _3: usize, mut _4: usize) -> usize {
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: usize;
    _7 = _2 == _3;
    if _7 {
        _6 = 0usize;
    } else {
        _6 = _0;
    }
    _10 = rt::Int::sub(_1, _6);
    _9 = rt::Int::mul(_10, _2);
    _11 = f221_padding(_1, _2, _4);
    _8 = rt::Int::add(_9, _11);
    _12 = rt::Int::mul(_6, _3);
    _5 = rt::Int::add(_8, _12);
    return _5;
}

/// `core::slice::from_raw_parts_mut<std::collections::btree_map::node::Node<usize, demos_follower::Place>>`
/// `core::slice::from_raw_parts_mut<std::collections::btree_map::node::Node<u64, usize>>`
#[inline]
pub unsafe fn f160_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T30_RefSlice {
    let mut _2: T30_RefSlice;
    let mut _3: T30_RefSlice;
    let mut _4: usize;
    let mut _5: T30_RefSlice;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _9: usize;
    _4 = size_of::<[T5_Node; 0]>();
    _6 = _0;
    _5 = T30_RefSlice { f0: rt::non_null_field(_6), f1: _1 };
    _9 = _5.f1;
    _7 = _5.f0;
    _3 = T30_RefSlice { f0: rt::non_null_field(_7), f1: _9 };
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T30_RefSlice { f0: rt::non_null_field(_7), f1: _9 };
    return _2;
}

/// `std::collections::btree_map::block::impl-Block-K-V::slots_mut_by<usize, demos_follower::Place>`
#[inline(always)]
pub unsafe fn f161_slots_mut_by(mut _0: *mut u8, mut _1: usize, mut _2: usize, mut _3: usize) -> T47_generated_5515cc7a453fbe40 {
    let mut _4: T47_generated_5515cc7a453fbe40;
    let mut _5: *mut u8;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: usize;
    let mut _9: *mut u8;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: *mut u8;
    let mut _14: usize;
    let mut _15: usize;
    let mut _16: usize;
    let mut _17: usize;
    let mut _18: usize;
    let mut _19: usize;
    let mut _20: usize;
    let mut _21: *mut u8;
    let mut _22: usize;
    let mut _23: usize;
    let mut _24: *mut u8;
    let mut _25: T30_RefSlice;
    let mut _26: T30_RefSlice;
    let mut _27: *mut u8;
    let mut _28: T30_RefSlice;
    let mut _29: T30_RefSlice;
    let mut _30: *mut u8;
    let mut _31: *mut u8;
    let mut _33: usize;
    _11 = size_of::<[T43_Slot; 0]>();
    _12 = size_of::<[T44_Slot; 0]>();
    _13 = rt::non_null(_0.cast::<*mut u8>().read());
    _5 = _13;
    _14 = align_of::<usize>();
    _15 = align_of::<T33_Place>();
    _6 = f119_alignment(_14, _15);
    _17 = _5.addr();
    _16 = f120_usable(_17, _2, _6);
    _7 = _5.with_addr(_16);
    _18 = size_of::<usize>();
    _19 = size_of::<T33_Place>();
    _20 = align_of::<T33_Place>();
    _8 = f121_distance_by(_3, _1, _2, _18, _19, _20);
    _21 = _7;
    _24 = _7;
    _23 = _24.addr();
    _22 = rt::Int::add(_23, _8);
    _9 = _21.with_addr(_22);
    _10 = rt::Int::sub(_2, _1);
    _27 = _7;
    _26 = f222_from_raw_parts_mut(_27, _10);
    _33 = _26.f1;
    _31 = _26.f0;
    _25 = T30_RefSlice { f0: rt::non_null_field(_31), f1: _33 };
    _30 = _9;
    _29 = f223_from_raw_parts_mut(_30, _10);
    _33 = _29.f1;
    _31 = _29.f0;
    _28 = T30_RefSlice { f0: rt::non_null_field(_31), f1: _33 };
    _4 = T47_generated_5515cc7a453fbe40 { f0: _25, f1: _28 };
    return _4;
}

/// `core::slot::impl-Slot-T-2::take<usize>`
#[inline]
pub unsafe fn f162_take(mut _0: *mut u8) -> usize {
    let mut _1: usize;
    let mut _2: *mut u8;
    _2 = _0;
    _1 = _2.cast::<usize>().read();
    return _1;
}

/// `core::slot::impl-Slot-T-2::take<demos_follower::Place>`
#[inline]
pub unsafe fn f163_take(mut _0: *mut u8) -> T33_Place {
    let mut _1: T33_Place;
    let mut _2: *mut u8;
    _2 = _0;
    _1 = _2.cast::<T33_Place>().read();
    return _1;
}

/// `std::collections::btree_map::block::impl-Block-K-V::move_start<usize, demos_follower::Place>`
#[inline(always)]
pub unsafe fn f164_move_start(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> () {
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: usize;
    _5 = rt::non_null(_0.cast::<*mut u8>().read());
    _3 = _5;
    _4 = size_of::<usize>();
    _10 = _3.addr();
    _11 = rt::Int::mul(_1, _4);
    _9 = rt::Int::sub(_10, _11);
    _12 = rt::Int::mul(_2, _4);
    _8 = rt::Int::add(_9, _12);
    _7 = _3.with_addr(_8);
    _6 = _7;
    _0.cast::<*mut u8>().write(_6);
    return ();
}

/// `std::collections::btree_map::block::impl-Block-K-V::shortcut<usize, demos_follower::Place>`
#[inline(always)]
pub unsafe fn f165_shortcut(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> usize {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    _4 = size_of::<usize>();
    _5 = size_of::<T33_Place>();
    _6 = align_of::<T33_Place>();
    _3 = f224_shortcut(_1, _2, _4, _5, _6);
    return _3;
}

/// `demos_follower::Place::impl-Drop::drop`
#[inline]
pub unsafe fn f166_drop(mut _0: *mut u8) -> () {
    let mut _4: u32;
    _4 = <T33_Place as rt::Enum>::variant(_0, true);
    match _4 as u32 {
        0 => {
            return ();
        }
        1 => {
            return ();
        }
        2 => {
            return ();
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `core::mem::replace<std::collections::btree_map::block::Block<usize, demos_follower::Place>>`
/// `core::mem::replace<std::collections::btree_map::block::Block<u64, usize>>`
#[inline]
pub unsafe fn f168_replace(mut _0: *mut u8, mut _1: T7_Block) -> T7_Block {
    let mut _2: T7_Block;
    let mut _3: *mut u8;
    let mut _4: T7_Block;
    let mut _5: *mut u8;
    let mut _6: ();
    _3 = _0;
    _5 = _3;
    _4 = _5.cast::<T7_Block>().read();
    _3.cast::<T7_Block>().write(_1);
    _6 = ();
    _2 = _4;
    return _2;
}

/// `std::collections::btree_map::block::impl-Block-K-V::slots_mut<usize, demos_follower::Place>`
#[inline(always)]
pub unsafe fn f169_slots_mut(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> T47_generated_5515cc7a453fbe40 {
    let mut _3: T47_generated_5515cc7a453fbe40;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    _5 = _0;
    _4 = f165_shortcut(_5, _1, _2);
    _6 = _0;
    _3 = f161_slots_mut_by(_6, _1, _2, _4);
    return _3;
}

/// `core::slot::impl-Slot-T-2::clear<usize, impl core::ops::impl-Drop-for-T<usize>>`
/// `core::slot::impl-Slot-T-2::clear<u64, impl core::ops::impl-Drop-for-T<u64>>`
#[inline]
pub unsafe fn f170_clear(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: ();
    let mut _3: *mut u8;
    _1 = _0;
    _3 = _1;
    _2 = f35_drop(_3);
    return ();
}

/// `core::slot::impl-Slot-T-2::clear<demos_follower::Place, impl demos_follower::Place::impl-Drop>`
#[inline]
pub unsafe fn f171_clear(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: ();
    let mut _3: *mut u8;
    _1 = _0;
    _3 = _1;
    _2 = f166_drop(_3);
    return ();
}

/// `std::collections::btree_map::block::impl-Block-K-V::free<usize, demos_follower::Place>`
#[inline]
pub unsafe fn f172_free(mut _0: T7_Block, mut _1: usize, mut _2: usize) -> () {
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: usize;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: usize;
    let mut _15: usize;
    let mut _16: usize;
    let mut _17: usize;
    let mut _18: usize;
    let mut _19: usize;
    let mut _20: ();
    _3 = _0.f0;
    _7 = _2 == 0usize;
    if _7 {
        return ();
    }
    _8 = size_of::<T43_Slot>();
    _9 = size_of::<T44_Slot>();
    _4 = _3;
    _11 = _4.addr();
    _13 = size_of::<usize>();
    _12 = rt::Int::mul(_1, _13);
    _10 = rt::Int::sub(_11, _12);
    _5 = _4.with_addr(_10);
    _14 = size_of::<usize>();
    _15 = size_of::<T33_Place>();
    _16 = align_of::<T33_Place>();
    _6 = f225_block_size(_2, _14, _15, _16);
    _18 = align_of::<usize>();
    _19 = align_of::<T33_Place>();
    _17 = f119_alignment(_18, _19);
    _20 = f226_deallocate_bytes(_5, _6, _17);
    return ();
}

/// `alloc::vec::buffer::deallocate_in<std::collections::btree_map::node::Node<usize, demos_follower::Place>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::buffer::deallocate_in<std::collections::btree_map::node::Node<u64, usize>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f174_deallocate_in(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
    let mut _3: usize;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: ();
    _4 = _2 == 0usize;
    if _4 {
        return ();
    }
    _5 = size_of::<T5_Node>();
    _3 = rt::Int::mul(_2, _5);
    _6 = _1;
    _7 = align_of::<T5_Node>();
    _8 = f227_deallocate(_0, _6, _3, _7);
    return ();
}

/// `std::collections::btree_map::block::impl-Block-K-V::slots_mut_by<u64, usize>`
#[inline(always)]
pub unsafe fn f177_slots_mut_by(mut _0: *mut u8, mut _1: usize, mut _2: usize, mut _3: usize) -> T47_generated_5515cc7a453fbe40 {
    let mut _4: T47_generated_5515cc7a453fbe40;
    let mut _5: *mut u8;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: usize;
    let mut _9: *mut u8;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: *mut u8;
    let mut _14: usize;
    let mut _15: usize;
    let mut _16: usize;
    let mut _17: usize;
    let mut _18: usize;
    let mut _19: usize;
    let mut _20: usize;
    let mut _21: *mut u8;
    let mut _22: usize;
    let mut _23: usize;
    let mut _24: *mut u8;
    let mut _25: T30_RefSlice;
    let mut _26: T30_RefSlice;
    let mut _27: *mut u8;
    let mut _28: T30_RefSlice;
    let mut _29: T30_RefSlice;
    let mut _30: *mut u8;
    let mut _31: *mut u8;
    let mut _33: usize;
    _11 = size_of::<[T52_Slot; 0]>();
    _12 = size_of::<[T43_Slot; 0]>();
    _13 = rt::non_null(_0.cast::<*mut u8>().read());
    _5 = _13;
    _14 = align_of::<u64>();
    _15 = align_of::<usize>();
    _6 = f119_alignment(_14, _15);
    _17 = _5.addr();
    _16 = f120_usable(_17, _2, _6);
    _7 = _5.with_addr(_16);
    _18 = size_of::<u64>();
    _19 = size_of::<usize>();
    _20 = align_of::<usize>();
    _8 = f121_distance_by(_3, _1, _2, _18, _19, _20);
    _21 = _7;
    _24 = _7;
    _23 = _24.addr();
    _22 = rt::Int::add(_23, _8);
    _9 = _21.with_addr(_22);
    _10 = rt::Int::sub(_2, _1);
    _27 = _7;
    _26 = f228_from_raw_parts_mut(_27, _10);
    _33 = _26.f1;
    _31 = _26.f0;
    _25 = T30_RefSlice { f0: rt::non_null_field(_31), f1: _33 };
    _30 = _9;
    _29 = f222_from_raw_parts_mut(_30, _10);
    _33 = _29.f1;
    _31 = _29.f0;
    _28 = T30_RefSlice { f0: rt::non_null_field(_31), f1: _33 };
    _4 = T47_generated_5515cc7a453fbe40 { f0: _25, f1: _28 };
    return _4;
}

/// `core::slot::impl-Slot-T-2::take<u64>`
#[inline]
pub unsafe fn f178_take(mut _0: *mut u8) -> u64 {
    let mut _1: u64;
    let mut _2: *mut u8;
    _2 = _0;
    _1 = _2.cast::<u64>().read();
    return _1;
}

/// `std::collections::btree_map::block::impl-Block-K-V::move_start<u64, usize>`
#[inline(always)]
pub unsafe fn f179_move_start(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> () {
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: usize;
    _5 = rt::non_null(_0.cast::<*mut u8>().read());
    _3 = _5;
    _4 = size_of::<u64>();
    _10 = _3.addr();
    _11 = rt::Int::mul(_1, _4);
    _9 = rt::Int::sub(_10, _11);
    _12 = rt::Int::mul(_2, _4);
    _8 = rt::Int::add(_9, _12);
    _7 = _3.with_addr(_8);
    _6 = _7;
    _0.cast::<*mut u8>().write(_6);
    return ();
}

/// `std::collections::btree_map::block::impl-Block-K-V::shortcut<u64, usize>`
#[inline(always)]
pub unsafe fn f180_shortcut(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> usize {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    _4 = size_of::<u64>();
    _5 = size_of::<usize>();
    _6 = align_of::<usize>();
    _3 = f224_shortcut(_1, _2, _4, _5, _6);
    return _3;
}

/// `std::collections::btree_map::block::impl-Block-K-V::slots_mut<u64, usize>`
#[inline(always)]
pub unsafe fn f183_slots_mut(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> T47_generated_5515cc7a453fbe40 {
    let mut _3: T47_generated_5515cc7a453fbe40;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    _5 = _0;
    _4 = f180_shortcut(_5, _1, _2);
    _6 = _0;
    _3 = f177_slots_mut_by(_6, _1, _2, _4);
    return _3;
}

/// `std::collections::btree_map::block::impl-Block-K-V::free<u64, usize>`
#[inline]
pub unsafe fn f185_free(mut _0: T7_Block, mut _1: usize, mut _2: usize) -> () {
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: usize;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: usize;
    let mut _15: usize;
    let mut _16: usize;
    let mut _17: usize;
    let mut _18: usize;
    let mut _19: usize;
    let mut _20: ();
    _3 = _0.f0;
    _7 = _2 == 0usize;
    if _7 {
        return ();
    }
    _8 = size_of::<T52_Slot>();
    _9 = size_of::<T43_Slot>();
    _4 = _3;
    _11 = _4.addr();
    _13 = size_of::<u64>();
    _12 = rt::Int::mul(_1, _13);
    _10 = rt::Int::sub(_11, _12);
    _5 = _4.with_addr(_10);
    _14 = size_of::<u64>();
    _15 = size_of::<usize>();
    _16 = align_of::<usize>();
    _6 = f225_block_size(_2, _14, _15, _16);
    _18 = align_of::<u64>();
    _19 = align_of::<usize>();
    _17 = f119_alignment(_18, _19);
    _20 = f226_deallocate_bytes(_5, _6, _17);
    return ();
}

/// `std::collections::btree_map::search::search_by<usize, demos_follower::Place, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<usize, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>>>`
#[inline(always)]
pub unsafe fn f188_search_by(mut _0: *mut u8, mut _1: usize, mut _2: T7_Block) -> T60_Result {
    let mut _3: T60_Result;
    let mut _4: T30_RefSlice;
    let mut _5: T30_RefSlice;
    let mut _6: *mut u8;
    let mut _8: usize;
    _5 = f229_keys(_0);
    _8 = _5.f1;
    _6 = _5.f0;
    _4 = T30_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _3 = f230_search(_4, _1, _2);
    return _3;
}

/// `std::collections::btree_map::position::impl-Path::root`
#[inline]
pub unsafe fn f189_root() -> T70_Path {
    let mut _0: T70_Path;
    _0 = T70_Path { f0: 0u64, f1: 57u32 };
    return _0;
}

/// `std::collections::btree_map::search::search_along<usize, demos_follower::Place, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<usize, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<usize, impl core::cmp::scalars::impl-Ord-for-usize>>>`
#[inline(always)]
pub unsafe fn f190_search_along(mut _0: *mut u8, mut _1: T11_Trend, mut _2: usize, mut _3: T59_Key) -> T60_Result {
    let mut _4: T60_Result;
    let mut _5: T30_RefSlice;
    let mut _6: T30_RefSlice;
    let mut _7: *mut u8;
    let mut _9: usize;
    _6 = f229_keys(_0);
    _9 = _6.f1;
    _7 = _6.f0;
    _5 = T30_RefSlice { f0: rt::non_null_field(_7), f1: _9 };
    _4 = f231_follow(_5, _1, _2, _3);
    return _4;
}

/// `std::collections::btree_map::position::impl-Path::after`
#[inline]
pub unsafe fn f191_after(mut _0: T70_Path, mut _1: usize) -> T61_Position {
    let mut _2: T61_Position;
    let mut _3: u64;
    let mut _4: u64;
    let mut _5: u64;
    let mut _6: u64;
    let mut _7: u32;
    let mut _8: u32;
    _4 = _0.f0;
    _6 = _1 as u64;
    _8 = _0.f1;
    _7 = _8 & 63u32;
    _5 = rt::Int::shl(_6, _7 as u64);
    _3 = _4 | _5;
    _2 = T61_Position { f0: _3 };
    return _2;
}

/// `std::collections::btree_map::position::impl-Path::to_child`
#[inline]
pub unsafe fn f193_to_child(mut _0: T70_Path, mut _1: usize) -> T70_Path {
    let mut _2: T70_Path;
    let mut _3: u64;
    let mut _4: T61_Position;
    let mut _5: u32;
    let mut _6: u32;
    _4 = f191_after(_0, _1);
    _3 = _4.f0;
    _6 = _0.f1;
    _5 = rt::Int::sub(_6, 6u32);
    _2 = T70_Path { f0: _3, f1: _5 };
    return _2;
}

/// `std::collections::btree_map::editing::impl-Node-K-V-2::insert_at<usize, demos_follower::Place>`
pub unsafe fn f195_insert_at(mut _0: *mut u8, mut _1: T61_Position, mut _2: T50_generated_5515cc7a453fbe40) -> T61_Position {
    let mut _3: T61_Position;
    let mut _4: usize;
    let mut _5: T61_Position;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: T61_Position;
    let mut _9: usize;
    let mut _10: T73_generated_5515cc7a453fbe40;
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _13: bool;
    let mut _14: usize;
    let mut _15: *mut u8;
    let mut _16: *mut u8;
    let mut _17: ();
    let mut _18: T61_Position;
    let mut _19: usize;
    let mut _20: T61_Position;
    let mut _21: *mut u8;
    let mut _22: *mut u8;
    let mut _23: bool;
    let mut _24: bool;
    let mut _25: *mut u8;
    let mut _26: T61_Position;
    let mut _27: bool;
    let mut _29: *mut u8;
    _10 = f232_split(_1);
    _4 = _10.f0;
    _5 = _10.f1;
    _12 = _0;
    _11 = f91_len(_12);
    _6 = f233_min(_4, _11);
    _15 = _0.wrapping_add(const { rt::pick(12, 16) });
    _14 = f88_len(_15);
    _13 = _6 >= _14;
    if _13 {
        _16 = _0;
        _17 = f234_insert_seldom(_16, _6, _2);
        _19 = f28_wrapping_add(_6, 1usize);
        _20 = f235_first();
        _18 = f236_join(_19, _20);
        return _18;
    }
    _21 = _0.wrapping_add(const { rt::pick(12, 16) });
    _7 = f90_at(_21, _6);
    _22 = _7;
    _8 = f195_insert_at(_22, _5, _2);
    _25 = _7;
    _24 = f196_is_too_full(_25);
    _23 = !_24;
    if _23 {
        _26 = f236_join(_6, _8);
        return _26;
    }
    _9 = f197_cut_for(_8);
    _29 = _0;
    _27 = f237_split_child(_29, _6, 63usize, _9);
    _3 = f199_after_split(_6, _9, _8);
    return _3;
}

/// `std::collections::btree_map::node::impl-Node-K-V::is_too_full<usize, demos_follower::Place>`
/// `std::collections::btree_map::node::impl-Node-K-V::is_too_full<u64, usize>`
#[inline]
pub unsafe fn f196_is_too_full(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _2: usize;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = f91_len(_3);
    _1 = _2 > 63usize;
    return _1;
}

/// `std::collections::btree_map::editing::cut_for`
#[inline]
pub unsafe fn f197_cut_for(mut _0: T61_Position) -> usize {
    let mut _1: usize;
    let mut _2: usize;
    let mut _3: T73_generated_5515cc7a453fbe40;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: usize;
    _3 = f232_split(_0);
    _2 = _3.f0;
    _4 = _2 <= 1usize;
    if _4 {
        _5 = rt::Int::add(15usize, 4usize);
        return _5;
    }
    _6 = _2 > 63usize;
    if _6 {
        _7 = rt::Int::sub(63usize, 15usize);
        _1 = rt::Int::sub(_7, 4usize);
    } else {
        _1 = 32usize;
    }
    return _1;
}

/// `std::collections::btree_map::node::impl-Node-K-V::grow<usize, demos_follower::Place>`
pub unsafe fn f198_grow(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: T6_Row;
    let mut _3: T8_Vec;
    let mut _4: bool;
    let mut _5: T74_generated_5515cc7a453fbe40;
    let mut _6: *mut u8;
    let mut _7: T70_Path;
    let mut _8: T71_generated_7f443bcd057b90f4;
    let mut _9: *mut u8;
    let mut _10: T6_Row;
    let mut _11: *mut u8;
    let mut _12: T8_Vec;
    let mut _14: *mut u8;
    let mut _15: T5_Node;
    let mut _16: ();
    let mut _17: bool;
    let mut _19: *mut u8;
    _6 = _0;
    _5 = f238_first_leaf(_6);
    _7 = _5.f1;
    _4 = f239_is_longest(_7);
    if _4 {
        _8 = f201_out_of_memory();
        rt::unreachable();
    }
    _9 = _0;
    _10 = f76_new();
    _2 = f240_replace(_9, _10);
    _11 = _0.wrapping_add(const { rt::pick(12, 16) });
    _12 = f77_new();
    _3 = f241_replace(_11, _12);
    _15 = T5_Node { f0: _2, f1: _3 };
    _14 = _0.wrapping_add(const { rt::pick(12, 16) });
    _16 = f242_push(_14, _15);
    _19 = _0;
    _17 = f237_split_child(_19, 0usize, 63usize, _1);
    return ();
}

/// `std::collections::btree_map::editing::after_split`
pub unsafe fn f199_after_split(mut _0: usize, mut _1: usize, mut _2: T61_Position) -> T61_Position {
    let mut _3: T61_Position;
    let mut _4: T61_Position;
    let mut _5: usize;
    let mut _6: T61_Position;
    let mut _7: bool;
    let mut _8: u64;
    let mut _9: u64;
    let mut _10: T61_Position;
    let mut _11: usize;
    let mut _12: T61_Position;
    let mut _13: u64;
    let mut _14: u64;
    let mut _15: u64;
    _5 = rt::Int::add(_1, 1usize);
    _6 = f235_first();
    _4 = f236_join(_5, _6);
    _8 = _2.f0;
    _9 = _4.f0;
    _7 = _8 < _9;
    if _7 {
        _10 = f236_join(_0, _2);
        return _10;
    }
    _11 = f28_wrapping_add(_0, 1usize);
    _14 = _2.f0;
    _15 = _4.f0;
    _13 = rt::Int::sub(_14, _15);
    _12 = T61_Position { f0: _13 };
    _3 = f236_join(_11, _12);
    return _3;
}

/// `std::collections::btree_map::room::try_open<usize, demos_follower::Place>`
#[inline(always)]
pub unsafe fn f200_try_open(mut _0: *mut u8, mut _1: *mut u8, mut _2: *mut u8, mut _3: *mut u8, mut _4: usize, mut _5: usize) -> bool {
    let mut _6: bool;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: bool;
    let mut _10: bool;
    let mut _11: bool;
    let mut _13: *mut u8;
    let mut _15: *mut u8;
    let mut _17: *mut u8;
    let mut _18: *mut u8;
    let mut _20: *mut u8;
    let mut _22: *mut u8;
    let mut _24: *mut u8;
    let mut _25: *mut u8;
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _7 = _4 > 8usize;
                    if _7 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _10 = f243_is_light();
                _8 = !_10;
                if _8 {
                } else {
                    break 'b1;
                }
            }
            _9 = _5 == _4;
            if _9 {
            } else {
                break 'b1;
            }
            _18 = _3;
            _13 = _0;
            _15 = _1;
            _17 = _2;
            _11 = f244_try_reserve(_13, _15, _17, _18, _4, 1usize);
            return _11;
        }
    }
    _25 = _3;
    _20 = _0;
    _22 = _1;
    _24 = _2;
    _6 = f245_try_shift(_20, _22, _24, _25, _4, _5);
    return _6;
}

/// `alloc::alloc::out_of_memory`
#[inline(never)]
pub unsafe fn f201_out_of_memory() -> T71_generated_7f443bcd057b90f4 {
    rt::abort();
}

/// `core::slot::impl-Slot-T::put<usize>`
#[inline]
pub unsafe fn f202_put(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: *mut u8;
    let mut _3: ();
    _2 = _0;
    _2.cast::<usize>().write(_1);
    _3 = ();
    return ();
}

/// `core::slot::impl-Slot-T::put<demos_follower::Place>`
#[inline]
pub unsafe fn f203_put(mut _0: *mut u8, mut _1: T33_Place) -> () {
    let mut _2: *mut u8;
    let mut _3: ();
    _2 = _0;
    _2.cast::<T33_Place>().write(_1);
    _3 = ();
    return ();
}

/// `std::collections::btree_map::leaves::impl-Node-K-V::least_in_leaf<usize, demos_follower::Place>`
/// `std::collections::btree_map::leaves::impl-Node-K-V::least_in_leaf<u64, usize>`
#[inline(always)]
pub unsafe fn f204_least_in_leaf(mut _0: *mut u8) -> usize {
    let mut _1: usize;
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: *mut u8;
    _4 = _0.wrapping_add(const { rt::pick(12, 16) });
    _3 = f88_len(_4);
    _2 = _3 == 0usize;
    if _2 {
        _1 = 0usize;
    } else {
        _1 = 15usize;
    }
    return _1;
}

/// `std::collections::btree_map::by_key::find_mut<usize, demos_follower::Place, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<usize, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>>>`
#[inline(always)]
pub unsafe fn f205_find_mut(mut _0: *mut u8, mut _1: T11_Trend, mut _2: usize, mut _3: T7_Block) -> T62_generated_6fd323230fcf4bdc {
    let mut _5: *mut u8;
    let mut _6: T70_Path;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _11: T60_Result;
    let mut _12: *mut u8;
    let mut _13: usize;
    let mut _14: T62_generated_6fd323230fcf4bdc;
    let mut _15: *mut u8;
    let mut _16: T60_Result;
    let mut _17: T61_Position;
    let mut _18: T70_Path;
    let mut _19: usize;
    let mut _20: usize;
    let mut _21: T62_generated_6fd323230fcf4bdc;
    let mut _22: *mut u8;
    let mut _23: T60_Result;
    let mut _24: T61_Position;
    let mut _25: *mut u8;
    let mut _26: *mut u8;
    let mut _27: T70_Path;
    let mut _31: u32;
    _5 = _0;
    _6 = f189_root();
    'b0: {
        'l1: loop {
            _10 = _5.wrapping_add(const { rt::pick(12, 16) });
            _9 = f88_len(_10);
            _7 = _9 == 0usize;
            _12 = _5;
            _11 = f246_search_along(_12, _1, _2, _3);
            _31 = rt::Enum::variant_of(&_11);
            match _31 as u32 {
                0 => {
                    _13 = rt::field::<_, usize>(&_11, 0, const { rt::pick(4, 8) });
                    _15 = _5;
                    _16 = T60_Result::v0(_13);
                    _18 = _6;
                    _19 = rt::Int::add(_13, 1usize);
                    _17 = f191_after(_18, _19);
                    _14 = T62_generated_6fd323230fcf4bdc { f0: rt::non_null_field(_15), f1: _16, f2: _17, f3: _7 };
                    return _14;
                }
                1 => {
                    _20 = rt::field::<_, usize>(&_11, 1, const { rt::pick(4, 8) });
                    _8 = _20;
                }
                _ => {
                    rt::unreachable();
                }
            }
            if _7 {
                _22 = _5;
                _23 = T60_Result::v1(_8);
                _24 = f191_after(_6, _8);
                _21 = T62_generated_6fd323230fcf4bdc { f0: rt::non_null_field(_22), f1: _23, f2: _24, f3: true };
                return _21;
            }
            _26 = _5.wrapping_add(const { rt::pick(12, 16) });
            _25 = f90_at(_26, _8);
            _5 = _25;
            _27 = f193_to_child(_6, _8);
            _6 = _27;
        }
    }
    rt::unreachable()
}

/// `std::collections::btree_map::raw::one_fewer`
#[inline]
pub unsafe fn f206_one_fewer(mut _0: usize) -> usize {
    let mut _1: usize;
    let mut _2: bool;
    _2 = _0 == 0usize;
    if _2 {
        _1 = 0usize;
    } else {
        _1 = rt::Int::sub(_0, 1usize);
    }
    return _1;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::remove<usize, demos_follower::Place>`
#[inline(always)]
pub unsafe fn f207_remove(mut _0: *mut u8, mut _1: usize) -> T50_generated_5515cc7a453fbe40 {
    let mut _2: T50_generated_5515cc7a453fbe40;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: T30_RefSlice;
    let mut _6: T30_RefSlice;
    let mut _7: usize;
    let mut _8: T33_Place;
    let mut _9: T75_generated_5515cc7a453fbe40;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: u16;
    let mut _14: u16;
    let mut _15: T47_generated_5515cc7a453fbe40;
    let mut _17: *mut u8;
    let mut _18: usize;
    let mut _19: usize;
    let mut _20: u16;
    let mut _21: u16;
    let mut _22: usize;
    let mut _23: *mut u8;
    let mut _24: usize;
    let mut _25: *mut u8;
    let mut _26: u16;
    let mut _27: u16;
    let mut _28: *mut u8;
    let mut _29: *mut u8;
    let mut _30: *mut u8;
    let mut _31: ();
    let mut _32: *mut u8;
    let mut _34: usize;
    let mut _38: *mut u8;
    _13 = _0.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _10 = _13 as usize;
    _14 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
    _12 = _14 as usize;
    _11 = rt::Int::sub(_12, 1usize);
    _9 = T75_generated_5515cc7a453fbe40 { f0: _10, f1: _11 };
    _3 = _9.f0;
    _4 = _9.f1;
    _20 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _18 = _20 as usize;
    _21 = _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _19 = _21 as usize;
    _17 = _0;
    _15 = f161_slots_mut_by(_17, _18, _3, _19);
    _5 = _15.f0;
    _6 = _15.f1;
    _22 = _1;
    _34 = _5.f1;
    _32 = _5.f0;
    _34 = rt::Int::sub(_34, _22);
    _34 = rt::Int::sub(_34, 1usize);
    _38 = _32.cast::<T43_Slot>().wrapping_add(_22).cast::<u8>();
    _23 = _38;
    _7 = f162_take(_23);
    _24 = _1;
    _34 = _6.f1;
    _32 = _6.f0;
    _34 = rt::Int::sub(_34, _24);
    _34 = rt::Int::sub(_34, 1usize);
    _38 = _32.cast::<T44_Slot>().wrapping_add(_24).cast::<u8>();
    _25 = _38;
    _8 = f163_take(_25);
    _26 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
    _27 = rt::Int::sub(_26, 1u16);
    _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().write(_27);
    _28 = _0;
    _29 = _0.wrapping_add(const { rt::pick(6, 10) });
    _30 = _0.wrapping_add(const { rt::pick(10, 14) });
    _31 = f247_close(_28, _29, _3, _30, _4, _1);
    _2 = T50_generated_5515cc7a453fbe40 { f0: _7, f1: _8 };
    return _2;
}

/// `std::collections::btree_map::by_position::impl-RawMap-K-V-2::remove_at<usize, demos_follower::Place, impl core::ops::impl-Drop-for-T<usize>, impl demos_follower::Place::impl-Drop>`
pub unsafe fn f208_remove_at(mut _0: *mut u8, mut _1: T61_Position) -> T50_generated_5515cc7a453fbe40 {
    let mut _2: T50_generated_5515cc7a453fbe40;
    let mut _3: T50_generated_5515cc7a453fbe40;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: ();
    _4 = _0;
    _3 = f248_remove_at(_4, _1);
    _5 = _0;
    _6 = _0.wrapping_add(const { rt::pick(24, 40) });
    _7 = f249_lose_one(_5, _6);
    _2 = _3;
    return _2;
}

/// `std::collections::btree_map::search::search_along<u64, usize, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<u64, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<u64, impl core::cmp::scalars::impl-Ord-for-u64>>>`
#[inline(always)]
pub unsafe fn f209_search_along(mut _0: *mut u8, mut _1: T11_Trend, mut _2: usize, mut _3: T59_Key) -> T60_Result {
    let mut _4: T60_Result;
    let mut _5: T30_RefSlice;
    let mut _6: T30_RefSlice;
    let mut _7: *mut u8;
    let mut _9: usize;
    _6 = f250_keys(_0);
    _9 = _6.f1;
    _7 = _6.f0;
    _5 = T30_RefSlice { f0: rt::non_null_field(_7), f1: _9 };
    _4 = f251_follow(_5, _1, _2, _3);
    return _4;
}

/// `std::collections::btree_map::editing::impl-Node-K-V-2::insert_at<u64, usize>`
pub unsafe fn f212_insert_at(mut _0: *mut u8, mut _1: T61_Position, mut _2: T35_generated_5515cc7a453fbe40) -> T61_Position {
    let mut _3: T61_Position;
    let mut _4: usize;
    let mut _5: T61_Position;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: T61_Position;
    let mut _9: usize;
    let mut _10: T73_generated_5515cc7a453fbe40;
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _13: bool;
    let mut _14: usize;
    let mut _15: *mut u8;
    let mut _16: *mut u8;
    let mut _17: ();
    let mut _18: T61_Position;
    let mut _19: usize;
    let mut _20: T61_Position;
    let mut _21: *mut u8;
    let mut _22: *mut u8;
    let mut _23: bool;
    let mut _24: bool;
    let mut _25: *mut u8;
    let mut _26: T61_Position;
    let mut _27: bool;
    let mut _29: *mut u8;
    _10 = f232_split(_1);
    _4 = _10.f0;
    _5 = _10.f1;
    _12 = _0;
    _11 = f91_len(_12);
    _6 = f233_min(_4, _11);
    _15 = _0.wrapping_add(const { rt::pick(12, 16) });
    _14 = f88_len(_15);
    _13 = _6 >= _14;
    if _13 {
        _16 = _0;
        _17 = f252_insert_seldom(_16, _6, _2);
        _19 = f28_wrapping_add(_6, 1usize);
        _20 = f235_first();
        _18 = f236_join(_19, _20);
        return _18;
    }
    _21 = _0.wrapping_add(const { rt::pick(12, 16) });
    _7 = f90_at(_21, _6);
    _22 = _7;
    _8 = f212_insert_at(_22, _5, _2);
    _25 = _7;
    _24 = f196_is_too_full(_25);
    _23 = !_24;
    if _23 {
        _26 = f236_join(_6, _8);
        return _26;
    }
    _9 = f197_cut_for(_8);
    _29 = _0;
    _27 = f253_split_child(_29, _6, 63usize, _9);
    _3 = f199_after_split(_6, _9, _8);
    return _3;
}

/// `std::collections::btree_map::node::impl-Node-K-V::grow<u64, usize>`
pub unsafe fn f214_grow(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: T6_Row;
    let mut _3: T8_Vec;
    let mut _4: bool;
    let mut _5: T74_generated_5515cc7a453fbe40;
    let mut _6: *mut u8;
    let mut _7: T70_Path;
    let mut _8: T71_generated_7f443bcd057b90f4;
    let mut _9: *mut u8;
    let mut _10: T6_Row;
    let mut _11: *mut u8;
    let mut _12: T8_Vec;
    let mut _14: *mut u8;
    let mut _15: T5_Node;
    let mut _16: ();
    let mut _17: bool;
    let mut _19: *mut u8;
    _6 = _0;
    _5 = f238_first_leaf(_6);
    _7 = _5.f1;
    _4 = f239_is_longest(_7);
    if _4 {
        _8 = f201_out_of_memory();
        rt::unreachable();
    }
    _9 = _0;
    _10 = f76_new();
    _2 = f240_replace(_9, _10);
    _11 = _0.wrapping_add(const { rt::pick(12, 16) });
    _12 = f77_new();
    _3 = f241_replace(_11, _12);
    _15 = T5_Node { f0: _2, f1: _3 };
    _14 = _0.wrapping_add(const { rt::pick(12, 16) });
    _16 = f242_push(_14, _15);
    _19 = _0;
    _17 = f253_split_child(_19, 0usize, 63usize, _1);
    return ();
}

/// `std::collections::btree_map::room::try_open<u64, usize>`
#[inline(always)]
pub unsafe fn f215_try_open(mut _0: *mut u8, mut _1: *mut u8, mut _2: *mut u8, mut _3: *mut u8, mut _4: usize, mut _5: usize) -> bool {
    let mut _6: bool;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: bool;
    let mut _10: bool;
    let mut _11: bool;
    let mut _13: *mut u8;
    let mut _15: *mut u8;
    let mut _17: *mut u8;
    let mut _18: *mut u8;
    let mut _20: *mut u8;
    let mut _22: *mut u8;
    let mut _24: *mut u8;
    let mut _25: *mut u8;
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _7 = _4 > 8usize;
                    if _7 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _10 = f258_is_light();
                _8 = !_10;
                if _8 {
                } else {
                    break 'b1;
                }
            }
            _9 = _5 == _4;
            if _9 {
            } else {
                break 'b1;
            }
            _18 = _3;
            _13 = _0;
            _15 = _1;
            _17 = _2;
            _11 = f259_try_reserve(_13, _15, _17, _18, _4, 1usize);
            return _11;
        }
    }
    _25 = _3;
    _20 = _0;
    _22 = _1;
    _24 = _2;
    _6 = f260_try_shift(_20, _22, _24, _25, _4, _5);
    return _6;
}

/// `core::slot::impl-Slot-T::put<u64>`
#[inline]
pub unsafe fn f216_put(mut _0: *mut u8, mut _1: u64) -> () {
    let mut _2: *mut u8;
    let mut _3: ();
    _2 = _0;
    _2.cast::<u64>().write(_1);
    _3 = ();
    return ();
}

/// `std::collections::btree_map::by_key::find_mut<u64, usize, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<u64, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>>>`
#[inline(always)]
pub unsafe fn f218_find_mut(mut _0: *mut u8, mut _1: T11_Trend, mut _2: usize, mut _3: T7_Block) -> T62_generated_6fd323230fcf4bdc {
    let mut _5: *mut u8;
    let mut _6: T70_Path;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _11: T60_Result;
    let mut _12: *mut u8;
    let mut _13: usize;
    let mut _14: T62_generated_6fd323230fcf4bdc;
    let mut _15: *mut u8;
    let mut _16: T60_Result;
    let mut _17: T61_Position;
    let mut _18: T70_Path;
    let mut _19: usize;
    let mut _20: usize;
    let mut _21: T62_generated_6fd323230fcf4bdc;
    let mut _22: *mut u8;
    let mut _23: T60_Result;
    let mut _24: T61_Position;
    let mut _25: *mut u8;
    let mut _26: *mut u8;
    let mut _27: T70_Path;
    let mut _31: u32;
    _5 = _0;
    _6 = f189_root();
    'b0: {
        'l1: loop {
            _10 = _5.wrapping_add(const { rt::pick(12, 16) });
            _9 = f88_len(_10);
            _7 = _9 == 0usize;
            _12 = _5;
            _11 = f261_search_along(_12, _1, _2, _3);
            _31 = rt::Enum::variant_of(&_11);
            match _31 as u32 {
                0 => {
                    _13 = rt::field::<_, usize>(&_11, 0, const { rt::pick(4, 8) });
                    _15 = _5;
                    _16 = T60_Result::v0(_13);
                    _18 = _6;
                    _19 = rt::Int::add(_13, 1usize);
                    _17 = f191_after(_18, _19);
                    _14 = T62_generated_6fd323230fcf4bdc { f0: rt::non_null_field(_15), f1: _16, f2: _17, f3: _7 };
                    return _14;
                }
                1 => {
                    _20 = rt::field::<_, usize>(&_11, 1, const { rt::pick(4, 8) });
                    _8 = _20;
                }
                _ => {
                    rt::unreachable();
                }
            }
            if _7 {
                _22 = _5;
                _23 = T60_Result::v1(_8);
                _24 = f191_after(_6, _8);
                _21 = T62_generated_6fd323230fcf4bdc { f0: rt::non_null_field(_22), f1: _23, f2: _24, f3: true };
                return _21;
            }
            _26 = _5.wrapping_add(const { rt::pick(12, 16) });
            _25 = f90_at(_26, _8);
            _5 = _25;
            _27 = f193_to_child(_6, _8);
            _6 = _27;
        }
    }
    rt::unreachable()
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::remove<u64, usize>`
#[inline(always)]
pub unsafe fn f219_remove(mut _0: *mut u8, mut _1: usize) -> T35_generated_5515cc7a453fbe40 {
    let mut _2: T35_generated_5515cc7a453fbe40;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: T30_RefSlice;
    let mut _6: T30_RefSlice;
    let mut _7: u64;
    let mut _8: usize;
    let mut _9: T75_generated_5515cc7a453fbe40;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: u16;
    let mut _14: u16;
    let mut _15: T47_generated_5515cc7a453fbe40;
    let mut _17: *mut u8;
    let mut _18: usize;
    let mut _19: usize;
    let mut _20: u16;
    let mut _21: u16;
    let mut _22: usize;
    let mut _23: *mut u8;
    let mut _24: usize;
    let mut _25: *mut u8;
    let mut _26: u16;
    let mut _27: u16;
    let mut _28: *mut u8;
    let mut _29: *mut u8;
    let mut _30: *mut u8;
    let mut _31: ();
    let mut _32: *mut u8;
    let mut _34: usize;
    let mut _38: *mut u8;
    _13 = _0.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _10 = _13 as usize;
    _14 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
    _12 = _14 as usize;
    _11 = rt::Int::sub(_12, 1usize);
    _9 = T75_generated_5515cc7a453fbe40 { f0: _10, f1: _11 };
    _3 = _9.f0;
    _4 = _9.f1;
    _20 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _18 = _20 as usize;
    _21 = _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _19 = _21 as usize;
    _17 = _0;
    _15 = f177_slots_mut_by(_17, _18, _3, _19);
    _5 = _15.f0;
    _6 = _15.f1;
    _22 = _1;
    _34 = _5.f1;
    _32 = _5.f0;
    _34 = rt::Int::sub(_34, _22);
    _34 = rt::Int::sub(_34, 1usize);
    _38 = _32.cast::<T52_Slot>().wrapping_add(_22).cast::<u8>();
    _23 = _38;
    _7 = f178_take(_23);
    _24 = _1;
    _34 = _6.f1;
    _32 = _6.f0;
    _34 = rt::Int::sub(_34, _24);
    _34 = rt::Int::sub(_34, 1usize);
    _38 = _32.cast::<T43_Slot>().wrapping_add(_24).cast::<u8>();
    _25 = _38;
    _8 = f162_take(_25);
    _26 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
    _27 = rt::Int::sub(_26, 1u16);
    _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().write(_27);
    _28 = _0;
    _29 = _0.wrapping_add(const { rt::pick(6, 10) });
    _30 = _0.wrapping_add(const { rt::pick(10, 14) });
    _31 = f262_close(_28, _29, _3, _30, _4, _1);
    _2 = T35_generated_5515cc7a453fbe40 { f0: _7, f1: _8 };
    return _2;
}

/// `std::collections::btree_map::by_position::impl-RawMap-K-V-2::remove_at<u64, usize, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>>`
pub unsafe fn f220_remove_at(mut _0: *mut u8, mut _1: T61_Position) -> T35_generated_5515cc7a453fbe40 {
    let mut _2: T35_generated_5515cc7a453fbe40;
    let mut _3: T35_generated_5515cc7a453fbe40;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: ();
    _4 = _0;
    _3 = f263_remove_at(_4, _1);
    _5 = _0;
    _6 = _0.wrapping_add(const { rt::pick(24, 40) });
    _7 = f264_lose_one(_5, _6);
    _2 = _3;
    return _2;
}

/// `std::collections::btree_map::block::padding`
#[inline(always)]
pub unsafe fn f221_padding(mut _0: usize, mut _1: usize, mut _2: usize) -> usize {
    let mut _3: usize;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: usize;
    _5 = rt::Int::rem(_1, _2);
    _4 = _5 == 0usize;
    if _4 {
        return 0usize;
    }
    _8 = rt::Int::mul(_0, _1);
    _7 = rt::Int::rem(_8, _2);
    _6 = rt::Int::sub(_2, _7);
    _3 = rt::Int::rem(_6, _2);
    return _3;
}

/// `core::slice::from_raw_parts_mut<core::slot::Slot<usize>>`
#[inline]
pub unsafe fn f222_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T30_RefSlice {
    let mut _2: T30_RefSlice;
    let mut _3: T30_RefSlice;
    let mut _4: usize;
    let mut _5: T30_RefSlice;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _9: usize;
    _4 = size_of::<[T43_Slot; 0]>();
    _6 = _0;
    _5 = T30_RefSlice { f0: rt::non_null_field(_6), f1: _1 };
    _9 = _5.f1;
    _7 = _5.f0;
    _3 = T30_RefSlice { f0: rt::non_null_field(_7), f1: _9 };
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T30_RefSlice { f0: rt::non_null_field(_7), f1: _9 };
    return _2;
}

/// `core::slice::from_raw_parts_mut<core::slot::Slot<demos_follower::Place>>`
#[inline]
pub unsafe fn f223_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T30_RefSlice {
    let mut _2: T30_RefSlice;
    let mut _3: T30_RefSlice;
    let mut _4: usize;
    let mut _5: T30_RefSlice;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _9: usize;
    _4 = size_of::<[T44_Slot; 0]>();
    _6 = _0;
    _5 = T30_RefSlice { f0: rt::non_null_field(_6), f1: _1 };
    _9 = _5.f1;
    _7 = _5.f0;
    _3 = T30_RefSlice { f0: rt::non_null_field(_7), f1: _9 };
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T30_RefSlice { f0: rt::non_null_field(_7), f1: _9 };
    return _2;
}

/// `std::collections::btree_map::block::shortcut`
#[inline(always)]
pub unsafe fn f224_shortcut(mut _0: usize, mut _1: usize, mut _2: usize, mut _3: usize, mut _4: usize) -> usize {
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: bool;
    _7 = f158_has_shortcut(_2, _3);
    _6 = !_7;
    if _6 {
        return 0usize;
    }
    _5 = f159_distance(_0, _1, _2, _3, _4);
    return _5;
}

/// `std::collections::btree_map::block::block_size`
#[inline(always)]
pub unsafe fn f225_block_size(mut _0: usize, mut _1: usize, mut _2: usize, mut _3: usize) -> usize {
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: usize;
    _6 = rt::Int::mul(_0, _1);
    _7 = f221_padding(_0, _1, _3);
    _5 = rt::Int::add(_6, _7);
    _8 = rt::Int::mul(_0, _2);
    _4 = rt::Int::add(_5, _8);
    return _4;
}

/// `alloc::alloc::deallocate_bytes`
#[inline]
pub unsafe fn f226_deallocate_bytes(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> () {
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: ();
    _4 = S0_LEDGER.get();
    _3 = _4;
    _5 = f265_give_back(_0, _1, _2);
    return ();
}

/// `alloc::alloc::impl-Allocator-for-Global::deallocate`
#[inline]
pub unsafe fn f227_deallocate(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> () {
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: ();
    _5 = S0_LEDGER.get();
    _4 = _5;
    _6 = f265_give_back(_1, _2, _3);
    return ();
}

/// `core::slice::from_raw_parts_mut<core::slot::Slot<u64>>`
#[inline]
pub unsafe fn f228_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T30_RefSlice {
    let mut _2: T30_RefSlice;
    let mut _3: T30_RefSlice;
    let mut _4: usize;
    let mut _5: T30_RefSlice;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _9: usize;
    _4 = size_of::<[T52_Slot; 0]>();
    _6 = _0;
    _5 = T30_RefSlice { f0: rt::non_null_field(_6), f1: _1 };
    _9 = _5.f1;
    _7 = _5.f0;
    _3 = T30_RefSlice { f0: rt::non_null_field(_7), f1: _9 };
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T30_RefSlice { f0: rt::non_null_field(_7), f1: _9 };
    return _2;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::keys<usize, demos_follower::Place>`
#[inline(always)]
pub unsafe fn f229_keys(mut _0: *mut u8) -> T30_RefSlice {
    let mut _1: T30_RefSlice;
    let mut _2: T30_RefSlice;
    let mut _3: T30_RefSlice;
    let mut _4: T47_generated_5515cc7a453fbe40;
    let mut _5: *mut u8;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: u16;
    let mut _10: u16;
    let mut _11: u16;
    let mut _12: T30_RefSlice;
    let mut _13: T30_RefSlice;
    let mut _14: *mut u8;
    let mut _15: T30_RefSlice;
    let mut _16: usize;
    let mut _17: u16;
    let mut _18: T47_generated_5515cc7a453fbe40;
    let mut _19: *mut u8;
    let mut _21: usize;
    _5 = _0;
    _9 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _6 = _9 as usize;
    _10 = _0.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _7 = _10 as usize;
    _11 = _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _8 = _11 as usize;
    _4 = f92_slots(_5, _6, _7, _8);
    _3 = _4.f0;
    {
        let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
        _14 = (&raw mut storage).cast::<u8>();
        _15 = _3;
        _17 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
        _16 = _17 as usize;
        _18 = f266_split_at(_15, _16);
        _14.cast::<T47_generated_5515cc7a453fbe40>().write(_18);
        _21 = _14.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
        _19 = rt::non_null(_14.cast::<*mut u8>().read());
        _13 = T30_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
        _12 = f267_values(_13);
        _21 = _12.f1;
        _19 = _12.f0;
        _2 = T30_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
    }
    _21 = _2.f1;
    _19 = _2.f0;
    _1 = T30_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
    return _1;
}

/// `std::collections::btree_map::search::search<usize, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<usize, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>>>`
#[inline(always)]
pub unsafe fn f230_search(mut _0: T30_RefSlice, mut _1: usize, mut _2: T7_Block) -> T60_Result {
    let mut _3: T60_Result;
    let mut _4: bool;
    let mut _5: T60_Result;
    let mut _6: T30_RefSlice;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: bool;
    let mut _10: usize;
    let mut _11: T60_Result;
    let mut _12: T30_RefSlice;
    let mut _13: bool;
    let mut _14: bool;
    let mut _15: bool;
    let mut _16: usize;
    let mut _17: T79_Ordering;
    let mut _18: T30_RefSlice;
    let mut _19: *mut u8;
    let mut _20: T30_RefSlice;
    let mut _21: T78_Result;
    let mut _22: usize;
    let mut _23: T60_Result;
    let mut _24: usize;
    let mut _25: T60_Result;
    let mut _26: T30_RefSlice;
    let mut _27: *mut u8;
    let mut _29: usize;
    let mut _30: u32;
    _4 = f268_is_like_number();
    if _4 {
        _29 = _0.f1;
        _27 = _0.f0;
        _6 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _5 = f269_narrow(_6, _2);
        return _5;
    }
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _7 = f270_is_like_text();
                    if _7 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _10 = f36_len(_0);
                _8 = _10 >= 16usize;
                if _8 {
                } else {
                    break 'b1;
                }
                _9 = f272_is_spread(_1);
                if _9 {
                } else {
                    break 'b1;
                }
            }
            _29 = _0.f1;
            _27 = _0.f0;
            _12 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
            _11 = f273_scan(_12, _2);
            return _11;
        }
    }
    'b4: {
        'b5: {
            _13 = f274_is_plain();
            if _13 {
            } else {
                break 'b5;
            }
            _16 = f36_len(_0);
            _14 = _16 >= 16usize;
            if _14 {
            } else {
                break 'b5;
            }
            _29 = _0.f1;
            _27 = _0.f0;
            _18 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
            _17 = f275_probe(_18, 3usize, _2);
            _15 = f276_is_lt(_17);
            if _15 {
            } else {
                break 'b5;
            }
            {
                let mut storage = core::mem::MaybeUninit::<T78_Result>::uninit();
                _19 = (&raw mut storage).cast::<u8>();
                _29 = _0.f1;
                _27 = _0.f0;
                _20 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
                _21 = f277_stride(_20, 0usize, 3usize, 0usize, _2);
                _19.cast::<T78_Result>().write(_21);
                _30 = <T78_Result as rt::Enum>::variant(_19, true);
                match _30 as u32 {
                    0 => {
                        _22 = _19.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                        _23 = T60_Result::v0(_22);
                        return _23;
                    }
                    1 => {
                        _24 = _19.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                        _25 = T60_Result::v1(_24);
                        return _25;
                    }
                    _ => {
                        rt::unreachable();
                    }
                }
            }
        }
    }
    _29 = _0.f1;
    _27 = _0.f0;
    _26 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _3 = f278_halve(_26, _2);
    return _3;
}

/// `std::collections::btree_map::search::follow<usize, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<usize, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<usize, impl core::cmp::scalars::impl-Ord-for-usize>>>`
#[inline(always)]
pub unsafe fn f231_follow(mut _0: T30_RefSlice, mut _1: T11_Trend, mut _2: usize, mut _3: T59_Key) -> T60_Result {
    let mut _4: T60_Result;
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: u16;
    let mut _10: u16;
    let mut _11: usize;
    let mut _12: bool;
    let mut _13: u16;
    let mut _14: T79_Ordering;
    let mut _15: T30_RefSlice;
    let mut _17: bool;
    let mut _18: T60_Result;
    let mut _19: T60_Result;
    let mut _21: bool;
    let mut _22: usize;
    let mut _23: T60_Result;
    let mut _24: T30_RefSlice;
    let mut _25: *mut u8;
    let mut _27: usize;
    let mut _28: u32;
    _5 = f36_len(_0);
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _9 = _1.f0;
                    _6 = _9 == 21845u16;
                    if _6 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _10 = _1.f0;
                _7 = _10 == 43690u16;
                if _7 {
                } else {
                    break 'b1;
                }
            }
            _8 = _5 > 0usize;
            if _8 {
            } else {
                break 'b1;
            }
            _13 = _1.f0;
            _12 = _13 == 21845u16;
            if _12 {
                _11 = 0usize;
            } else {
                _11 = rt::Int::sub(_5, 1usize);
            }
            _27 = _0.f1;
            _25 = _0.f0;
            _15 = T30_RefSlice { f0: rt::non_null_field(_25), f1: _27 };
            _14 = f279_probe(_15, _11, _3);
            'b4: {
                _28 = rt::Enum::variant_of(&_14);
                match _28 as u32 {
                    0 => {
                        'b5: {
                            _17 = _11 == 0usize;
                            if _17 {
                            } else {
                                break 'b5;
                            }
                            _18 = T60_Result::v1(0usize);
                            return _18;
                        }
                    }
                    1 => {
                        'b6: {
                            _19 = T60_Result::v0(_11);
                            return _19;
                        }
                    }
                    2 => {
                        'b7: {
                            _22 = rt::Int::add(_11, 1usize);
                            _21 = _22 == _5;
                            if _21 {
                            } else {
                                break 'b7;
                            }
                            _23 = T60_Result::v1(_5);
                            return _23;
                        }
                    }
                    _ => {
                    }
                }
                'b8: {
                    break 'b4;
                }
            }
            break 'b0;
        }
    }
    _27 = _0.f1;
    _25 = _0.f0;
    _24 = T30_RefSlice { f0: rt::non_null_field(_25), f1: _27 };
    _4 = f280_search(_24, _2, _3);
    return _4;
}

/// `std::collections::btree_map::position::impl-Position::split`
#[inline]
pub unsafe fn f232_split(mut _0: T61_Position) -> T73_generated_5515cc7a453fbe40 {
    let mut _1: T73_generated_5515cc7a453fbe40;
    let mut _2: usize;
    let mut _3: u64;
    let mut _4: u64;
    let mut _5: T61_Position;
    let mut _6: u64;
    let mut _7: u64;
    let mut _8: u64;
    _4 = _0.f0;
    _3 = rt::Int::shr(_4, 57u32 as u64);
    _2 = rt::exact!(_3, u64, usize);
    _8 = _0.f0;
    _7 = rt::Int::shl(_8, 6u32 as u64);
    _6 = _7 & 9223372036854775807u64;
    _5 = T61_Position { f0: _6 };
    _1 = T73_generated_5515cc7a453fbe40 { f0: _2, f1: _5 };
    return _1;
}

/// `core::cmp::impl-usize::min`
#[inline]
pub unsafe fn f233_min(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize;
    _2 = Ord::min(_0, _1);
    return _2;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::insert_seldom<usize, demos_follower::Place>`
#[inline(never)]
pub unsafe fn f234_insert_seldom(mut _0: *mut u8, mut _1: usize, mut _2: T50_generated_5515cc7a453fbe40) -> () {
    let mut _3: usize;
    let mut _4: T33_Place;
    let mut _5: *mut u8;
    let mut _6: ();
    _3 = _2.f0;
    _4 = _2.f1;
    _5 = _0;
    _6 = f147_insert(_5, _1, _3, _4);
    return ();
}

/// `std::collections::btree_map::position::impl-Position::first`
#[inline]
pub unsafe fn f235_first() -> T61_Position {
    let mut _0: T61_Position;
    _0 = T61_Position { f0: 0u64 };
    return _0;
}

/// `std::collections::btree_map::position::impl-Position::join`
#[inline]
pub unsafe fn f236_join(mut _0: usize, mut _1: T61_Position) -> T61_Position {
    let mut _2: T61_Position;
    let mut _3: u64;
    let mut _4: u64;
    let mut _5: u64;
    let mut _6: u64;
    let mut _7: u64;
    _5 = _0 as u64;
    _4 = rt::Int::shl(_5, 57u32 as u64);
    _7 = _1.f0;
    _6 = rt::Int::shr(_7, 6u32 as u64);
    _3 = _4 | _6;
    _2 = T61_Position { f0: _3 };
    return _2;
}

/// `std::collections::btree_map::node::impl-Node-K-V::split_child<usize, demos_follower::Place>`
pub unsafe fn f237_split_child(mut _0: *mut u8, mut _1: usize, mut _2: usize, mut _3: usize) -> bool {
    let mut _4: bool;
    let mut _5: T50_generated_5515cc7a453fbe40;
    let mut _6: T5_Node;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: T80_Option;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _15: *mut u8;
    let mut _16: usize;
    let mut _17: T5_Node;
    let mut _18: ();
    let mut _19: T82_Location;
    let mut _23: u32;
    'b0: {
        'b1: {
            {
                let mut storage = core::mem::MaybeUninit::<T80_Option>::uninit();
                _7 = (&raw mut storage).cast::<u8>();
                _9 = _0.wrapping_add(const { rt::pick(12, 16) });
                _8 = f90_at(_9, _1);
                _10 = _8;
                _11 = f281_split(_10, _2, _3);
                _7.cast::<T80_Option>().write(_11);
                _23 = <T80_Option as rt::Enum>::variant(_7, true);
                match _23 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b1;
                    }
                }
                _5 = _7.cast::<T50_generated_5515cc7a453fbe40>().read();
                _6 = _7.wrapping_add(const { rt::pick_layout(16, 24, 24) }).cast::<T5_Node>().read();
            }
            break 'b0;
        }
        return false;
    }
    _12 = _0;
    _13 = f234_insert_seldom(_12, _1, _5);
    _16 = rt::Int::add(_1, 1usize);
    _17 = _6;
    _15 = _0.wrapping_add(const { rt::pick(12, 16) });
    _19 = T82_Location::v0();
    _18 = f282_insert(_15, _16, _17, _19);
    _4 = true;
    return _4;
}

/// `std::collections::btree_map::position::impl-Node-K-V::first_leaf<usize, demos_follower::Place>`
/// `std::collections::btree_map::position::impl-Node-K-V::first_leaf<u64, usize>`
pub unsafe fn f238_first_leaf(mut _0: *mut u8) -> T74_generated_5515cc7a453fbe40 {
    let mut _1: T74_generated_5515cc7a453fbe40;
    let mut _2: *mut u8;
    let mut _3: T70_Path;
    let mut _4: T74_generated_5515cc7a453fbe40;
    let mut _5: T70_Path;
    let mut _6: T83_Option;
    let mut _7: T74_generated_5515cc7a453fbe40;
    let mut _8: *mut u8;
    let mut _9: T70_Path;
    let mut _10: T70_Path;
    let mut _14: u32;
    _5 = f189_root();
    _4 = T74_generated_5515cc7a453fbe40 { f0: rt::non_null_field(_0), f1: _5 };
    _2 = _4.f0;
    _3 = _4.f1;
    'b0: {
        'l1: loop {
            'b2: {
                'b3: {
                    _6 = f283_child(_2, _3, 0usize);
                    _14 = rt::Enum::variant_of(&_6);
                    match _14 as u32 {
                        1 => {
                        }
                        _ => {
                            break 'b3;
                        }
                    }
                    _7 = rt::field::<_, T74_generated_5515cc7a453fbe40>(&_6, 1, 0);
                    _8 = _7.f0;
                    _9 = _7.f1;
                    _2 = _8;
                    _10 = _9;
                    _3 = _10;
                    break 'b2;
                }
                break 'b0;
            }
        }
    }
    _1 = T74_generated_5515cc7a453fbe40 { f0: rt::non_null_field(_2), f1: _3 };
    return _1;
}

/// `std::collections::btree_map::position::impl-Path::is_longest`
#[inline]
pub unsafe fn f239_is_longest(mut _0: T70_Path) -> bool {
    let mut _1: bool;
    let mut _2: u32;
    _2 = _0.f1;
    _1 = _2 < 6u32;
    return _1;
}

/// `core::mem::replace<std::collections::btree_map::row::Row<usize, demos_follower::Place>>`
/// `core::mem::replace<std::collections::btree_map::row::Row<u64, usize>>`
#[inline]
pub unsafe fn f240_replace(mut _0: *mut u8, mut _1: T6_Row) -> T6_Row {
    let mut _2: T6_Row;
    let mut _3: *mut u8;
    let mut _4: T6_Row;
    let mut _5: *mut u8;
    let mut _6: ();
    _3 = _0;
    _5 = _3;
    _4 = _5.cast::<T6_Row>().read();
    _3.cast::<T6_Row>().write(_1);
    _6 = ();
    _2 = _4;
    return _2;
}

/// `core::mem::replace<alloc::vec::Vec<std::collections::btree_map::node::Node<usize, demos_follower::Place>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>>`
/// `core::mem::replace<alloc::vec::Vec<std::collections::btree_map::node::Node<u64, usize>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>>`
#[inline]
pub unsafe fn f241_replace(mut _0: *mut u8, mut _1: T8_Vec) -> T8_Vec {
    let mut _2: T8_Vec;
    let mut _3: *mut u8;
    let mut _4: T8_Vec;
    let mut _5: *mut u8;
    let mut _6: ();
    _3 = _0;
    _5 = _3;
    _4 = _5.cast::<T8_Vec>().read();
    _3.cast::<T8_Vec>().write(_1);
    _6 = ();
    _2 = _4;
    return _2;
}

/// `alloc::vec::impl-Vec-T-A::push<std::collections::btree_map::node::Node<usize, demos_follower::Place>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::impl-Vec-T-A::push<std::collections::btree_map::node::Node<u64, usize>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f242_push(mut _0: *mut u8, mut _1: T5_Node) -> () {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: bool;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: ();
    let mut _15: usize;
    _3 = _0;
    _2 = _3;
    _4 = _2.wrapping_add(const { rt::pick(8, 16) }).cast::<usize>().read();
    _6 = _2.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
    _5 = _4 == _6;
    if _5 {
        _8 = size_of::<T5_Node>();
        _7 = f284_doubled(_4, _8);
        _10 = _0.wrapping_add(const { rt::pick(12, 24) });
        _11 = rt::non_null(_2.cast::<*mut u8>().read());
        _9 = f285_grow_to(_10, _11, _4, _7);
        _2.cast::<*mut u8>().write(_9);
        _2.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().write(_7);
    }
    _13 = rt::non_null(_2.cast::<*mut u8>().read());
    _12 = f118_slot(_13, _4);
    _12.cast::<T5_Node>().write(_1);
    _14 = ();
    _15 = rt::Int::add(_4, 1usize);
    _2.wrapping_add(const { rt::pick(8, 16) }).cast::<usize>().write(_15);
    return ();
}

/// `std::collections::btree_map::shifting::is_light<usize, demos_follower::Place>`
#[inline(always)]
pub unsafe fn f243_is_light() -> bool {
    let mut _0: bool;
    let mut _1: usize;
    let mut _2: usize;
    let mut _3: usize;
    _2 = f286_size_of();
    _3 = f287_size_of();
    _1 = f28_wrapping_add(_2, _3);
    _0 = _1 <= 16usize;
    return _0;
}

/// `std::collections::btree_map::room::try_reserve<usize, demos_follower::Place>`
#[inline(always)]
pub unsafe fn f244_try_reserve(mut _0: *mut u8, mut _1: *mut u8, mut _2: *mut u8, mut _3: *mut u8, mut _4: usize, mut _5: usize) -> bool {
    let mut _6: bool;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: u16;
    let mut _13: u16;
    let mut _15: *mut u8;
    let mut _17: *mut u8;
    let mut _19: *mut u8;
    let mut _21: *mut u8;
    let mut _22: T84_Spare;
    _12 = _1.cast::<u16>().read();
    _10 = _12 as usize;
    _9 = rt::Int::add(_10, _4);
    _8 = rt::Int::add(_9, _5);
    _13 = _2.cast::<u16>().read();
    _11 = _13 as usize;
    _7 = _8 <= _11;
    if _7 {
        return true;
    }
    _22 = T84_Spare::v0();
    _15 = _0;
    _17 = _1;
    _19 = _2;
    _21 = _3;
    _6 = f288_try_make_room(_15, _17, _19, _21, _4, _5, _22);
    return _6;
}

/// `std::collections::btree_map::room::try_shift<usize, demos_follower::Place>`
#[inline(always)]
pub unsafe fn f245_try_shift(mut _0: *mut u8, mut _1: *mut u8, mut _2: *mut u8, mut _3: *mut u8, mut _4: usize, mut _5: usize) -> bool {
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: T30_RefSlice;
    let mut _10: T30_RefSlice;
    let mut _11: u16;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: u16;
    let mut _15: bool;
    let mut _16: bool;
    let mut _17: bool;
    let mut _18: bool;
    let mut _20: *mut u8;
    let mut _22: *mut u8;
    let mut _24: *mut u8;
    let mut _26: *mut u8;
    let mut _27: T84_Spare;
    let mut _29: *mut u8;
    let mut _31: *mut u8;
    let mut _32: usize;
    let mut _33: *mut u8;
    let mut _34: ();
    let mut _35: u16;
    let mut _36: bool;
    let mut _37: T84_Spare;
    let mut _38: bool;
    let mut _39: bool;
    let mut _40: bool;
    let mut _42: *mut u8;
    let mut _44: *mut u8;
    let mut _46: *mut u8;
    let mut _47: *mut u8;
    let mut _48: T84_Spare;
    let mut _49: T47_generated_5515cc7a453fbe40;
    let mut _51: *mut u8;
    let mut _52: usize;
    let mut _53: usize;
    let mut _54: usize;
    let mut _55: u16;
    let mut _56: u16;
    let mut _57: u16;
    let mut _59: T30_RefSlice;
    let mut _60: T30_RefSlice;
    let mut _61: ();
    let mut _62: *mut u8;
    let mut _64: usize;
    _11 = _1.cast::<u16>().read();
    _7 = _11 as usize;
    _14 = _2.cast::<u16>().read();
    _13 = _14 as usize;
    _12 = rt::Int::sub(_13, _7);
    _8 = rt::Int::sub(_12, _4);
    _15 = f289_opens_front(_5, _4, _7, _8);
    if _15 {
        'b0: {
            'b1: {
                _16 = _7 == 0usize;
                if _16 {
                } else {
                    break 'b1;
                }
                _27 = T84_Spare::v1();
                _20 = _0;
                _22 = _1;
                _24 = _2;
                _26 = _3;
                _18 = f288_try_make_room(_20, _22, _24, _26, _4, 1usize, _27);
                _17 = !_18;
                if _17 {
                } else {
                    break 'b1;
                }
                return false;
            }
        }
        _35 = _2.cast::<u16>().read();
        _32 = _35 as usize;
        _33 = _3;
        _29 = _0;
        _31 = _1;
        _34 = f290_open_front(_29, _31, _32, _33, _4, _5);
        return true;
    }
    _36 = _8 == 0usize;
    if _36 {
        _38 = f291_is_two_sided(_4);
        if _38 {
            _37 = T84_Spare::v2();
        } else {
            _37 = T84_Spare::v0();
        }
        _47 = _3;
        _48 = _37;
        _42 = _0;
        _44 = _1;
        _46 = _2;
        _40 = f288_try_make_room(_42, _44, _46, _47, _4, 1usize, _48);
        _39 = !_40;
        if _39 {
            return false;
        }
    }
    _55 = _1.cast::<u16>().read();
    _52 = _55 as usize;
    _56 = _2.cast::<u16>().read();
    _53 = _56 as usize;
    _57 = _3.cast::<u16>().read();
    _54 = _57 as usize;
    _51 = _0;
    _49 = f161_slots_mut_by(_51, _52, _53, _54);
    _9 = _49.f0;
    _10 = _49.f1;
    _64 = _10.f1;
    _62 = _10.f0;
    _60 = T30_RefSlice { f0: rt::non_null_field(_62), f1: _64 };
    _64 = _9.f1;
    _62 = _9.f0;
    _59 = T30_RefSlice { f0: rt::non_null_field(_62), f1: _64 };
    _61 = f292_open(_59, _60, _5, _4);
    _6 = true;
    return _6;
}

/// `std::collections::btree_map::search::search_along<usize, demos_follower::Place, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<usize, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>>>`
#[inline(always)]
pub unsafe fn f246_search_along(mut _0: *mut u8, mut _1: T11_Trend, mut _2: usize, mut _3: T7_Block) -> T60_Result {
    let mut _4: T60_Result;
    let mut _5: T30_RefSlice;
    let mut _6: T30_RefSlice;
    let mut _7: *mut u8;
    let mut _9: usize;
    _6 = f229_keys(_0);
    _9 = _6.f1;
    _7 = _6.f0;
    _5 = T30_RefSlice { f0: rt::non_null_field(_7), f1: _9 };
    _4 = f293_follow(_5, _1, _2, _3);
    return _4;
}

/// `std::collections::btree_map::room::close<usize, demos_follower::Place>`
#[inline]
pub unsafe fn f247_close(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: *mut u8, mut _4: usize, mut _5: usize) -> () {
    let mut _6: usize;
    let mut _7: T30_RefSlice;
    let mut _8: T30_RefSlice;
    let mut _9: u16;
    let mut _10: T47_generated_5515cc7a453fbe40;
    let mut _12: *mut u8;
    let mut _13: usize;
    let mut _14: u16;
    let mut _15: bool;
    let mut _16: bool;
    let mut _17: usize;
    let mut _19: T30_RefSlice;
    let mut _20: T30_RefSlice;
    let mut _21: ();
    let mut _23: T30_RefSlice;
    let mut _24: T30_RefSlice;
    let mut _25: ();
    let mut _27: *mut u8;
    let mut _28: usize;
    let mut _29: ();
    let mut _30: u16;
    let mut _31: u16;
    let mut _32: u16;
    let mut _33: usize;
    let mut _34: *mut u8;
    let mut _35: usize;
    let mut _36: *mut u8;
    let mut _38: usize;
    _9 = _1.cast::<u16>().read();
    _6 = _9 as usize;
    _14 = _3.cast::<u16>().read();
    _13 = _14 as usize;
    _12 = _0;
    _10 = f161_slots_mut_by(_12, _6, _2, _13);
    _7 = _10.f0;
    _8 = _10.f1;
    _17 = rt::Int::add(_4, 1usize);
    _16 = f294_is_near_front(_5, _17);
    _15 = !_16;
    if _15 {
        _38 = _8.f1;
        _36 = _8.f0;
        _20 = T30_RefSlice { f0: rt::non_null_field(_36), f1: _38 };
        _38 = _7.f1;
        _36 = _7.f0;
        _19 = T30_RefSlice { f0: rt::non_null_field(_36), f1: _38 };
        _21 = f295_close(_19, _20, _5, _4);
        return ();
    }
    _38 = _8.f1;
    _36 = _8.f0;
    _24 = T30_RefSlice { f0: rt::non_null_field(_36), f1: _38 };
    _38 = _7.f1;
    _36 = _7.f0;
    _23 = T30_RefSlice { f0: rt::non_null_field(_36), f1: _38 };
    _25 = f296_raise(_23, _24, 0usize, 0usize, _5);
    _28 = rt::Int::add(_6, 1usize);
    _27 = _0;
    _29 = f164_move_start(_27, _6, _28);
    _30 = _1.cast::<u16>().read();
    _31 = rt::Int::add(_30, 1u16);
    _1.cast::<u16>().write(_31);
    _34 = _0;
    _35 = rt::Int::add(_6, 1usize);
    _33 = f165_shortcut(_34, _35, _2);
    _32 = rt::exact!(_33, usize, u16);
    _3.cast::<u16>().write(_32);
    return ();
}

/// `std::collections::btree_map::editing::impl-Node-K-V::remove_at<usize, demos_follower::Place, impl core::ops::impl-Drop-for-T<usize>, impl demos_follower::Place::impl-Drop>`
pub unsafe fn f248_remove_at(mut _0: *mut u8, mut _1: T61_Position) -> T50_generated_5515cc7a453fbe40 {
    let mut _2: T50_generated_5515cc7a453fbe40;
    let mut _3: usize;
    let mut _4: T61_Position;
    let mut _5: usize;
    let mut _6: T50_generated_5515cc7a453fbe40;
    let mut _7: T73_generated_5515cc7a453fbe40;
    let mut _8: bool;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _11: T71_generated_7f443bcd057b90f4;
    let mut _12: bool;
    let mut _13: u64;
    let mut _14: T50_generated_5515cc7a453fbe40;
    let mut _15: *mut u8;
    let mut _16: T30_RefSlice;
    let mut _17: *mut u8;
    let mut _18: T30_RefSlice;
    let mut _19: *mut u8;
    let mut _20: *mut u8;
    let mut _21: ();
    let mut _22: T50_generated_5515cc7a453fbe40;
    let mut _23: bool;
    let mut _24: T71_generated_7f443bcd057b90f4;
    let mut _25: *mut u8;
    let mut _26: *mut u8;
    let mut _27: *mut u8;
    let mut _28: ();
    let mut _29: *mut u8;
    let mut _31: usize;
    _7 = f232_split(_1);
    _3 = _7.f0;
    _4 = _7.f1;
    _10 = _0;
    _9 = f91_len(_10);
    _8 = _3 <= _9;
    if _8 {
    } else {
        _11 = f297_abort();
        rt::unreachable();
    }
    _13 = _4.f0;
    _12 = _13 != 0u64;
    if _12 {
        _17 = _0.wrapping_add(const { rt::pick(12, 16) });
        _16 = f298_as_mut_slice(_17);
        _31 = _16.f1;
        _29 = _16.f0;
        _18 = T30_RefSlice { f0: rt::non_null_field(_29), f1: _31 };
        _15 = f299_checked_index_mut(_18, _3);
        _19 = _15;
        _14 = f248_remove_at(_19, _4);
        _20 = _0;
        _21 = f300_mend(_20, _3);
        _22 = _14;
        return _22;
    }
    _23 = 0usize < _3;
    if _23 {
    } else {
        _24 = f297_abort();
        rt::unreachable();
    }
    _5 = rt::Int::sub(_3, 1usize);
    _25 = _0;
    _26 = _0.wrapping_add(const { rt::pick(12, 16) });
    _6 = f301_take_own(_25, _26, _5);
    _27 = _0;
    _28 = f300_mend(_27, _5);
    _2 = _6;
    return _2;
}

/// `std::collections::btree_map::raw::lose_one<usize, demos_follower::Place, impl core::ops::impl-Drop-for-T<usize>, impl demos_follower::Place::impl-Drop>`
#[inline]
pub unsafe fn f249_lose_one(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _2: bool;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    _3 = _0;
    _2 = f302_shrink(_3);
    _5 = _1.cast::<usize>().read();
    _4 = f206_one_fewer(_5);
    _1.cast::<usize>().write(_4);
    return ();
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::keys<u64, usize>`
#[inline(always)]
pub unsafe fn f250_keys(mut _0: *mut u8) -> T30_RefSlice {
    let mut _1: T30_RefSlice;
    let mut _2: T30_RefSlice;
    let mut _3: T30_RefSlice;
    let mut _4: T47_generated_5515cc7a453fbe40;
    let mut _5: *mut u8;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: u16;
    let mut _10: u16;
    let mut _11: u16;
    let mut _12: T30_RefSlice;
    let mut _13: T30_RefSlice;
    let mut _14: *mut u8;
    let mut _15: T30_RefSlice;
    let mut _16: usize;
    let mut _17: u16;
    let mut _18: T47_generated_5515cc7a453fbe40;
    let mut _19: *mut u8;
    let mut _21: usize;
    _5 = _0;
    _9 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _6 = _9 as usize;
    _10 = _0.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _7 = _10 as usize;
    _11 = _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _8 = _11 as usize;
    _4 = f116_slots(_5, _6, _7, _8);
    _3 = _4.f0;
    {
        let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
        _14 = (&raw mut storage).cast::<u8>();
        _15 = _3;
        _17 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
        _16 = _17 as usize;
        _18 = f303_split_at(_15, _16);
        _14.cast::<T47_generated_5515cc7a453fbe40>().write(_18);
        _21 = _14.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
        _19 = rt::non_null(_14.cast::<*mut u8>().read());
        _13 = T30_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
        _12 = f304_values(_13);
        _21 = _12.f1;
        _19 = _12.f0;
        _2 = T30_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
    }
    _21 = _2.f1;
    _19 = _2.f0;
    _1 = T30_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
    return _1;
}

/// `std::collections::btree_map::search::follow<u64, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<u64, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<u64, impl core::cmp::scalars::impl-Ord-for-u64>>>`
#[inline(always)]
pub unsafe fn f251_follow(mut _0: T30_RefSlice, mut _1: T11_Trend, mut _2: usize, mut _3: T59_Key) -> T60_Result {
    let mut _4: T60_Result;
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: u16;
    let mut _10: u16;
    let mut _11: usize;
    let mut _12: bool;
    let mut _13: u16;
    let mut _14: T79_Ordering;
    let mut _15: T30_RefSlice;
    let mut _17: bool;
    let mut _18: T60_Result;
    let mut _19: T60_Result;
    let mut _21: bool;
    let mut _22: usize;
    let mut _23: T60_Result;
    let mut _24: T30_RefSlice;
    let mut _25: *mut u8;
    let mut _27: usize;
    let mut _28: u32;
    _5 = f36_len(_0);
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _9 = _1.f0;
                    _6 = _9 == 21845u16;
                    if _6 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _10 = _1.f0;
                _7 = _10 == 43690u16;
                if _7 {
                } else {
                    break 'b1;
                }
            }
            _8 = _5 > 0usize;
            if _8 {
            } else {
                break 'b1;
            }
            _13 = _1.f0;
            _12 = _13 == 21845u16;
            if _12 {
                _11 = 0usize;
            } else {
                _11 = rt::Int::sub(_5, 1usize);
            }
            _27 = _0.f1;
            _25 = _0.f0;
            _15 = T30_RefSlice { f0: rt::non_null_field(_25), f1: _27 };
            _14 = f306_probe(_15, _11, _3);
            'b4: {
                _28 = rt::Enum::variant_of(&_14);
                match _28 as u32 {
                    0 => {
                        'b5: {
                            _17 = _11 == 0usize;
                            if _17 {
                            } else {
                                break 'b5;
                            }
                            _18 = T60_Result::v1(0usize);
                            return _18;
                        }
                    }
                    1 => {
                        'b6: {
                            _19 = T60_Result::v0(_11);
                            return _19;
                        }
                    }
                    2 => {
                        'b7: {
                            _22 = rt::Int::add(_11, 1usize);
                            _21 = _22 == _5;
                            if _21 {
                            } else {
                                break 'b7;
                            }
                            _23 = T60_Result::v1(_5);
                            return _23;
                        }
                    }
                    _ => {
                    }
                }
                'b8: {
                    break 'b4;
                }
            }
            break 'b0;
        }
    }
    _27 = _0.f1;
    _25 = _0.f0;
    _24 = T30_RefSlice { f0: rt::non_null_field(_25), f1: _27 };
    _4 = f307_search(_24, _2, _3);
    return _4;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::insert_seldom<u64, usize>`
#[inline(never)]
pub unsafe fn f252_insert_seldom(mut _0: *mut u8, mut _1: usize, mut _2: T35_generated_5515cc7a453fbe40) -> () {
    let mut _3: u64;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: ();
    _3 = _2.f0;
    _4 = _2.f1;
    _5 = _0;
    _6 = f154_insert(_5, _1, _3, _4);
    return ();
}

/// `std::collections::btree_map::node::impl-Node-K-V::split_child<u64, usize>`
pub unsafe fn f253_split_child(mut _0: *mut u8, mut _1: usize, mut _2: usize, mut _3: usize) -> bool {
    let mut _4: bool;
    let mut _5: T35_generated_5515cc7a453fbe40;
    let mut _6: T5_Node;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: T86_Option;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _15: *mut u8;
    let mut _16: usize;
    let mut _17: T5_Node;
    let mut _18: ();
    let mut _19: T82_Location;
    let mut _23: u32;
    'b0: {
        'b1: {
            {
                let mut storage = core::mem::MaybeUninit::<T86_Option>::uninit();
                _7 = (&raw mut storage).cast::<u8>();
                _9 = _0.wrapping_add(const { rt::pick(12, 16) });
                _8 = f90_at(_9, _1);
                _10 = _8;
                _11 = f308_split(_10, _2, _3);
                _7.cast::<T86_Option>().write(_11);
                _23 = <T86_Option as rt::Enum>::variant(_7, true);
                match _23 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b1;
                    }
                }
                _5 = _7.cast::<T35_generated_5515cc7a453fbe40>().read();
                _6 = _7.wrapping_add(const { rt::pick_layout(12, 16, 16) }).cast::<T5_Node>().read();
            }
            break 'b0;
        }
        return false;
    }
    _12 = _0;
    _13 = f252_insert_seldom(_12, _1, _5);
    _16 = rt::Int::add(_1, 1usize);
    _17 = _6;
    _15 = _0.wrapping_add(const { rt::pick(12, 16) });
    _19 = T82_Location::v0();
    _18 = f282_insert(_15, _16, _17, _19);
    _4 = true;
    return _4;
}

/// `std::collections::btree_map::shifting::is_light<u64, usize>`
#[inline(always)]
pub unsafe fn f258_is_light() -> bool {
    let mut _0: bool;
    let mut _1: usize;
    let mut _2: usize;
    let mut _3: usize;
    _2 = f312_size_of();
    _3 = f286_size_of();
    _1 = f28_wrapping_add(_2, _3);
    _0 = _1 <= 16usize;
    return _0;
}

/// `std::collections::btree_map::room::try_reserve<u64, usize>`
#[inline(always)]
pub unsafe fn f259_try_reserve(mut _0: *mut u8, mut _1: *mut u8, mut _2: *mut u8, mut _3: *mut u8, mut _4: usize, mut _5: usize) -> bool {
    let mut _6: bool;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: u16;
    let mut _13: u16;
    let mut _15: *mut u8;
    let mut _17: *mut u8;
    let mut _19: *mut u8;
    let mut _21: *mut u8;
    let mut _22: T84_Spare;
    _12 = _1.cast::<u16>().read();
    _10 = _12 as usize;
    _9 = rt::Int::add(_10, _4);
    _8 = rt::Int::add(_9, _5);
    _13 = _2.cast::<u16>().read();
    _11 = _13 as usize;
    _7 = _8 <= _11;
    if _7 {
        return true;
    }
    _22 = T84_Spare::v0();
    _15 = _0;
    _17 = _1;
    _19 = _2;
    _21 = _3;
    _6 = f313_try_make_room(_15, _17, _19, _21, _4, _5, _22);
    return _6;
}

/// `std::collections::btree_map::room::try_shift<u64, usize>`
#[inline(always)]
pub unsafe fn f260_try_shift(mut _0: *mut u8, mut _1: *mut u8, mut _2: *mut u8, mut _3: *mut u8, mut _4: usize, mut _5: usize) -> bool {
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: T30_RefSlice;
    let mut _10: T30_RefSlice;
    let mut _11: u16;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: u16;
    let mut _15: bool;
    let mut _16: bool;
    let mut _17: bool;
    let mut _18: bool;
    let mut _20: *mut u8;
    let mut _22: *mut u8;
    let mut _24: *mut u8;
    let mut _26: *mut u8;
    let mut _27: T84_Spare;
    let mut _29: *mut u8;
    let mut _31: *mut u8;
    let mut _32: usize;
    let mut _33: *mut u8;
    let mut _34: ();
    let mut _35: u16;
    let mut _36: bool;
    let mut _37: T84_Spare;
    let mut _38: bool;
    let mut _39: bool;
    let mut _40: bool;
    let mut _42: *mut u8;
    let mut _44: *mut u8;
    let mut _46: *mut u8;
    let mut _47: *mut u8;
    let mut _48: T84_Spare;
    let mut _49: T47_generated_5515cc7a453fbe40;
    let mut _51: *mut u8;
    let mut _52: usize;
    let mut _53: usize;
    let mut _54: usize;
    let mut _55: u16;
    let mut _56: u16;
    let mut _57: u16;
    let mut _59: T30_RefSlice;
    let mut _60: T30_RefSlice;
    let mut _61: ();
    let mut _62: *mut u8;
    let mut _64: usize;
    _11 = _1.cast::<u16>().read();
    _7 = _11 as usize;
    _14 = _2.cast::<u16>().read();
    _13 = _14 as usize;
    _12 = rt::Int::sub(_13, _7);
    _8 = rt::Int::sub(_12, _4);
    _15 = f314_opens_front(_5, _4, _7, _8);
    if _15 {
        'b0: {
            'b1: {
                _16 = _7 == 0usize;
                if _16 {
                } else {
                    break 'b1;
                }
                _27 = T84_Spare::v1();
                _20 = _0;
                _22 = _1;
                _24 = _2;
                _26 = _3;
                _18 = f313_try_make_room(_20, _22, _24, _26, _4, 1usize, _27);
                _17 = !_18;
                if _17 {
                } else {
                    break 'b1;
                }
                return false;
            }
        }
        _35 = _2.cast::<u16>().read();
        _32 = _35 as usize;
        _33 = _3;
        _29 = _0;
        _31 = _1;
        _34 = f315_open_front(_29, _31, _32, _33, _4, _5);
        return true;
    }
    _36 = _8 == 0usize;
    if _36 {
        _38 = f316_is_two_sided(_4);
        if _38 {
            _37 = T84_Spare::v2();
        } else {
            _37 = T84_Spare::v0();
        }
        _47 = _3;
        _48 = _37;
        _42 = _0;
        _44 = _1;
        _46 = _2;
        _40 = f313_try_make_room(_42, _44, _46, _47, _4, 1usize, _48);
        _39 = !_40;
        if _39 {
            return false;
        }
    }
    _55 = _1.cast::<u16>().read();
    _52 = _55 as usize;
    _56 = _2.cast::<u16>().read();
    _53 = _56 as usize;
    _57 = _3.cast::<u16>().read();
    _54 = _57 as usize;
    _51 = _0;
    _49 = f177_slots_mut_by(_51, _52, _53, _54);
    _9 = _49.f0;
    _10 = _49.f1;
    _64 = _10.f1;
    _62 = _10.f0;
    _60 = T30_RefSlice { f0: rt::non_null_field(_62), f1: _64 };
    _64 = _9.f1;
    _62 = _9.f0;
    _59 = T30_RefSlice { f0: rt::non_null_field(_62), f1: _64 };
    _61 = f317_open(_59, _60, _5, _4);
    _6 = true;
    return _6;
}

/// `std::collections::btree_map::search::search_along<u64, usize, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<u64, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>>>`
#[inline(always)]
pub unsafe fn f261_search_along(mut _0: *mut u8, mut _1: T11_Trend, mut _2: usize, mut _3: T7_Block) -> T60_Result {
    let mut _4: T60_Result;
    let mut _5: T30_RefSlice;
    let mut _6: T30_RefSlice;
    let mut _7: *mut u8;
    let mut _9: usize;
    _6 = f250_keys(_0);
    _9 = _6.f1;
    _7 = _6.f0;
    _5 = T30_RefSlice { f0: rt::non_null_field(_7), f1: _9 };
    _4 = f318_follow(_5, _1, _2, _3);
    return _4;
}

/// `std::collections::btree_map::room::close<u64, usize>`
#[inline]
pub unsafe fn f262_close(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: *mut u8, mut _4: usize, mut _5: usize) -> () {
    let mut _6: usize;
    let mut _7: T30_RefSlice;
    let mut _8: T30_RefSlice;
    let mut _9: u16;
    let mut _10: T47_generated_5515cc7a453fbe40;
    let mut _12: *mut u8;
    let mut _13: usize;
    let mut _14: u16;
    let mut _15: bool;
    let mut _16: bool;
    let mut _17: usize;
    let mut _19: T30_RefSlice;
    let mut _20: T30_RefSlice;
    let mut _21: ();
    let mut _23: T30_RefSlice;
    let mut _24: T30_RefSlice;
    let mut _25: ();
    let mut _27: *mut u8;
    let mut _28: usize;
    let mut _29: ();
    let mut _30: u16;
    let mut _31: u16;
    let mut _32: u16;
    let mut _33: usize;
    let mut _34: *mut u8;
    let mut _35: usize;
    let mut _36: *mut u8;
    let mut _38: usize;
    _9 = _1.cast::<u16>().read();
    _6 = _9 as usize;
    _14 = _3.cast::<u16>().read();
    _13 = _14 as usize;
    _12 = _0;
    _10 = f177_slots_mut_by(_12, _6, _2, _13);
    _7 = _10.f0;
    _8 = _10.f1;
    _17 = rt::Int::add(_4, 1usize);
    _16 = f319_is_near_front(_5, _17);
    _15 = !_16;
    if _15 {
        _38 = _8.f1;
        _36 = _8.f0;
        _20 = T30_RefSlice { f0: rt::non_null_field(_36), f1: _38 };
        _38 = _7.f1;
        _36 = _7.f0;
        _19 = T30_RefSlice { f0: rt::non_null_field(_36), f1: _38 };
        _21 = f320_close(_19, _20, _5, _4);
        return ();
    }
    _38 = _8.f1;
    _36 = _8.f0;
    _24 = T30_RefSlice { f0: rt::non_null_field(_36), f1: _38 };
    _38 = _7.f1;
    _36 = _7.f0;
    _23 = T30_RefSlice { f0: rt::non_null_field(_36), f1: _38 };
    _25 = f321_raise(_23, _24, 0usize, 0usize, _5);
    _28 = rt::Int::add(_6, 1usize);
    _27 = _0;
    _29 = f179_move_start(_27, _6, _28);
    _30 = _1.cast::<u16>().read();
    _31 = rt::Int::add(_30, 1u16);
    _1.cast::<u16>().write(_31);
    _34 = _0;
    _35 = rt::Int::add(_6, 1usize);
    _33 = f180_shortcut(_34, _35, _2);
    _32 = rt::exact!(_33, usize, u16);
    _3.cast::<u16>().write(_32);
    return ();
}

/// `std::collections::btree_map::editing::impl-Node-K-V::remove_at<u64, usize, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>>`
pub unsafe fn f263_remove_at(mut _0: *mut u8, mut _1: T61_Position) -> T35_generated_5515cc7a453fbe40 {
    let mut _2: T35_generated_5515cc7a453fbe40;
    let mut _3: usize;
    let mut _4: T61_Position;
    let mut _5: usize;
    let mut _6: T35_generated_5515cc7a453fbe40;
    let mut _7: T73_generated_5515cc7a453fbe40;
    let mut _8: bool;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _11: T71_generated_7f443bcd057b90f4;
    let mut _12: bool;
    let mut _13: u64;
    let mut _14: T35_generated_5515cc7a453fbe40;
    let mut _15: *mut u8;
    let mut _16: T30_RefSlice;
    let mut _17: *mut u8;
    let mut _18: T30_RefSlice;
    let mut _19: *mut u8;
    let mut _20: *mut u8;
    let mut _21: ();
    let mut _22: T35_generated_5515cc7a453fbe40;
    let mut _23: bool;
    let mut _24: T71_generated_7f443bcd057b90f4;
    let mut _25: *mut u8;
    let mut _26: *mut u8;
    let mut _27: *mut u8;
    let mut _28: ();
    let mut _29: *mut u8;
    let mut _31: usize;
    _7 = f232_split(_1);
    _3 = _7.f0;
    _4 = _7.f1;
    _10 = _0;
    _9 = f91_len(_10);
    _8 = _3 <= _9;
    if _8 {
    } else {
        _11 = f297_abort();
        rt::unreachable();
    }
    _13 = _4.f0;
    _12 = _13 != 0u64;
    if _12 {
        _17 = _0.wrapping_add(const { rt::pick(12, 16) });
        _16 = f298_as_mut_slice(_17);
        _31 = _16.f1;
        _29 = _16.f0;
        _18 = T30_RefSlice { f0: rt::non_null_field(_29), f1: _31 };
        _15 = f299_checked_index_mut(_18, _3);
        _19 = _15;
        _14 = f263_remove_at(_19, _4);
        _20 = _0;
        _21 = f324_mend(_20, _3);
        _22 = _14;
        return _22;
    }
    _23 = 0usize < _3;
    if _23 {
    } else {
        _24 = f297_abort();
        rt::unreachable();
    }
    _5 = rt::Int::sub(_3, 1usize);
    _25 = _0;
    _26 = _0.wrapping_add(const { rt::pick(12, 16) });
    _6 = f325_take_own(_25, _26, _5);
    _27 = _0;
    _28 = f324_mend(_27, _5);
    _2 = _6;
    return _2;
}

/// `std::collections::btree_map::raw::lose_one<u64, usize, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>>`
#[inline]
pub unsafe fn f264_lose_one(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _2: bool;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    _3 = _0;
    _2 = f326_shrink(_3);
    _5 = _1.cast::<usize>().read();
    _4 = f206_one_fewer(_5);
    _1.cast::<usize>().write(_4);
    return ();
}

/// `alloc::alloc::LEDGER`
pub static S0_LEDGER: rt::Static<T88_Ledger> = rt::Static::new(unsafe { T88_Ledger { f0: 0u8 } });

/// `alloc::alloc::give_back`
#[inline]
pub unsafe fn f265_give_back(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> () {
    let mut _3: bool;
    let mut _4: ();
    _3 = _1 == 0usize;
    if _3 {
        return ();
    }
    _4 = f327_extern_deallocate(_0, _1, _2);
    return ();
}

/// `core::slice::impl-RefSlice-a-T::split_at<core::slot::Slot<usize>>`
/// `core::slice::impl-MutSlice-a-T::split_at_mut<core::slot::Slot<usize>>`
#[inline]
pub unsafe fn f266_split_at(mut _0: T30_RefSlice, mut _1: usize) -> T47_generated_5515cc7a453fbe40 {
    let mut _2: T47_generated_5515cc7a453fbe40;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: T30_RefSlice;
    let mut _7: T30_RefSlice;
    let mut _8: T30_RefSlice;
    let mut _9: T30_RefSlice;
    let mut _10: *mut u8;
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _14: usize;
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = f328_element(_3, _1);
    _7 = T30_RefSlice { f0: rt::non_null_field(_3), f1: _1 };
    _14 = _7.f1;
    _12 = _7.f0;
    _6 = T30_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
    _10 = _5;
    _11 = rt::Int::sub(_4, _1);
    _9 = T30_RefSlice { f0: rt::non_null_field(_10), f1: _11 };
    _14 = _9.f1;
    _12 = _9.f0;
    _8 = T30_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
    _2 = T47_generated_5515cc7a453fbe40 { f0: _6, f1: _8 };
    return _2;
}

/// `core::slice::slots::values<usize>`
#[inline]
pub unsafe fn f267_values(mut _0: T30_RefSlice) -> T30_RefSlice {
    let mut _1: T30_RefSlice;
    let mut _2: T30_RefSlice;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: T30_RefSlice;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _10: usize;
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = size_of::<T43_Slot>();
    _7 = _3;
    _6 = T30_RefSlice { f0: rt::non_null_field(_7), f1: _4 };
    _10 = _6.f1;
    _8 = _6.f0;
    _2 = T30_RefSlice { f0: rt::non_null_field(_8), f1: _10 };
    _10 = _2.f1;
    _8 = _2.f0;
    _1 = T30_RefSlice { f0: rt::non_null_field(_8), f1: _10 };
    return _1;
}

/// `std::collections::btree_map::search::is_like_number<usize>`
#[inline(always)]
pub unsafe fn f268_is_like_number() -> bool {
    let mut _0: bool;
    let mut _1: bool;
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: bool;
    'b0: {
        'b1: {
            _4 = f286_size_of();
            _1 = _4 <= 8usize;
            if _1 {
            } else {
                break 'b1;
            }
            _5 = f286_size_of();
            _6 = f329_align_of();
            _2 = _5 == _6;
            if _2 {
            } else {
                break 'b1;
            }
            _7 = f330_has_pointer();
            _3 = !_7;
            if _3 {
            } else {
                break 'b1;
            }
            _0 = true;
            break 'b0;
        }
        _0 = false;
    }
    return _0;
}

/// `std::collections::btree_map::search::narrow<usize, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<usize, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>>>`
#[inline(always)]
pub unsafe fn f269_narrow(mut _0: T30_RefSlice, mut _1: T7_Block) -> T60_Result {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: T75_generated_5515cc7a453fbe40;
    let mut _6: usize;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: T30_RefSlice;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: usize;
    let mut _15: usize;
    let mut _16: T30_RefSlice;
    let mut _17: usize;
    let mut _18: T30_RefSlice;
    let mut _19: bool;
    let mut _20: T60_Result;
    let mut _21: bool;
    let mut _22: usize;
    let mut _23: T30_RefSlice;
    let mut _24: usize;
    let mut _25: usize;
    let mut _26: usize;
    let mut _27: usize;
    let mut _28: usize;
    let mut _29: T79_Ordering;
    let mut _30: T30_RefSlice;
    let mut _31: T60_Result;
    let mut _32: T60_Result;
    let mut _33: T60_Result;
    let mut _34: usize;
    let mut _35: *mut u8;
    let mut _37: usize;
    let mut _38: u32;
    _6 = f36_len(_0);
    _5 = T75_generated_5515cc7a453fbe40 { f0: 0usize, f1: _6 };
    _3 = _5.f0;
    _4 = _5.f1;
    'b0: {
        'b1: {
            _7 = 16usize <= _4;
            if _7 {
            } else {
                break 'b1;
            }
            _8 = _4 <= 64usize;
            if _8 {
            } else {
                break 'b1;
            }
            _37 = _0.f1;
            _35 = _0.f0;
            _11 = T30_RefSlice { f0: rt::non_null_field(_35), f1: _37 };
            _13 = rt::Int::add(_4, 3usize);
            _12 = rt::Int::div(_13, 4usize);
            _10 = f331_quarter(_11, 0usize, _12, _1);
            _14 = rt::Int::sub(_4, 16usize);
            _9 = f233_min(_10, _14);
            _3 = _9;
            _37 = _0.f1;
            _35 = _0.f0;
            _16 = T30_RefSlice { f0: rt::non_null_field(_35), f1: _37 };
            _15 = f331_quarter(_16, _3, 4usize, _1);
            _3 = _15;
            _37 = _0.f1;
            _35 = _0.f0;
            _18 = T30_RefSlice { f0: rt::non_null_field(_35), f1: _37 };
            _17 = f331_quarter(_18, _3, 1usize, _1);
            _3 = _17;
            break 'b0;
        }
        _19 = _4 == 0usize;
        if _19 {
            _20 = T60_Result::v1(0usize);
            return _20;
        } else {
            'b2: {
                'l3: loop {
                    _21 = _4 > 1usize;
                    if _21 {
                        _37 = _0.f1;
                        _35 = _0.f0;
                        _23 = T30_RefSlice { f0: rt::non_null_field(_35), f1: _37 };
                        _24 = _3;
                        _26 = _3;
                        _27 = rt::Int::div(_4, 2usize);
                        _25 = rt::Int::add(_26, _27);
                        _22 = f332_pick(_23, _24, _25, _1);
                        _3 = _22;
                        _28 = rt::Int::div(_4, 2usize);
                        _4 = rt::Int::sub(_4, _28);
                    } else {
                        break 'b2;
                    }
                }
            }
        }
    }
    _37 = _0.f1;
    _35 = _0.f0;
    _30 = T30_RefSlice { f0: rt::non_null_field(_35), f1: _37 };
    _29 = f275_probe(_30, _3, _1);
    _38 = rt::Enum::variant_of(&_29);
    match _38 as u32 {
        0 => {
            _31 = T60_Result::v1(_3);
            return _31;
        }
        1 => {
            _32 = T60_Result::v0(_3);
            return _32;
        }
        2 => {
            _34 = rt::Int::add(_3, 1usize);
            _33 = T60_Result::v1(_34);
            return _33;
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `std::collections::btree_map::search::is_like_text<usize>`
#[inline(always)]
pub unsafe fn f270_is_like_text() -> bool {
    let mut _0: bool;
    let mut _1: bool;
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: usize;
    'b0: {
        'b1: {
            _4 = f286_size_of();
            _1 = 8usize < _4;
            if _1 {
            } else {
                break 'b1;
            }
            _5 = f286_size_of();
            _2 = _5 <= 24usize;
            if _2 {
            } else {
                break 'b1;
            }
            _3 = f330_has_pointer();
            if _3 {
            } else {
                break 'b1;
            }
            _0 = true;
            break 'b0;
        }
        _0 = false;
    }
    return _0;
}

/// `std::collections::btree_map::search::is_spread<usize>`
#[inline(always)]
pub unsafe fn f272_is_spread(mut _0: usize) -> bool {
    let mut _1: bool;
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: usize;
    'b0: {
        'b1: {
            _2 = _0 > 131072usize;
            if _2 {
            } else {
                break 'b1;
            }
            'b2: {
                'b3: {
                    _5 = f286_size_of();
                    _3 = _5 > 8usize;
                    if _3 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _4 = f330_has_pointer();
                if _4 {
                } else {
                    break 'b1;
                }
            }
            _1 = true;
            break 'b0;
        }
        _1 = false;
    }
    return _1;
}

/// `std::collections::btree_map::search::scan<usize, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<usize, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>>>`
#[inline(always)]
pub unsafe fn f273_scan(mut _0: T30_RefSlice, mut _1: T7_Block) -> T60_Result {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: T75_generated_5515cc7a453fbe40;
    let mut _8: T78_Result;
    let mut _9: T30_RefSlice;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: T60_Result;
    let mut _13: T75_generated_5515cc7a453fbe40;
    let mut _14: T75_generated_5515cc7a453fbe40;
    let mut _15: T78_Result;
    let mut _16: T30_RefSlice;
    let mut _17: usize;
    let mut _18: T60_Result;
    let mut _19: T75_generated_5515cc7a453fbe40;
    let mut _20: *mut u8;
    let mut _21: T30_RefSlice;
    let mut _22: T78_Result;
    let mut _23: usize;
    let mut _24: T60_Result;
    let mut _25: usize;
    let mut _26: T60_Result;
    let mut _27: *mut u8;
    let mut _29: usize;
    let mut _30: u32;
    _29 = _0.f1;
    _27 = _0.f0;
    _9 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _10 = f36_len(_0);
    _8 = f277_stride(_9, 0usize, _10, 15usize, _1);
    _30 = rt::Enum::variant_of(&_8);
    match _30 as u32 {
        0 => {
            _11 = rt::field::<_, usize>(&_8, 0, const { rt::pick(4, 8) });
            _12 = T60_Result::v0(_11);
            return _12;
        }
        1 => {
            _13 = rt::field::<_, T75_generated_5515cc7a453fbe40>(&_8, 1, const { rt::pick(4, 8) });
            _7 = _13;
        }
        _ => {
            rt::unreachable();
        }
    }
    _3 = _7.f0;
    _4 = _7.f1;
    _29 = _0.f1;
    _27 = _0.f0;
    _16 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _15 = f277_stride(_16, _3, _4, 3usize, _1);
    _30 = rt::Enum::variant_of(&_15);
    match _30 as u32 {
        0 => {
            _17 = rt::field::<_, usize>(&_15, 0, const { rt::pick(4, 8) });
            _18 = T60_Result::v0(_17);
            return _18;
        }
        1 => {
            _19 = rt::field::<_, T75_generated_5515cc7a453fbe40>(&_15, 1, const { rt::pick(4, 8) });
            _14 = _19;
        }
        _ => {
            rt::unreachable();
        }
    }
    _5 = _14.f0;
    _6 = _14.f1;
    {
        let mut storage = core::mem::MaybeUninit::<T78_Result>::uninit();
        _20 = (&raw mut storage).cast::<u8>();
        _29 = _0.f1;
        _27 = _0.f0;
        _21 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _22 = f277_stride(_21, _5, _6, 0usize, _1);
        _20.cast::<T78_Result>().write(_22);
        _30 = <T78_Result as rt::Enum>::variant(_20, true);
        match _30 as u32 {
            0 => {
                _23 = _20.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                _24 = T60_Result::v0(_23);
                return _24;
            }
            1 => {
                _25 = _20.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                _26 = T60_Result::v1(_25);
                return _26;
            }
            _ => {
                rt::unreachable();
            }
        }
    }
    rt::unreachable()
}

/// `std::collections::btree_map::search::is_plain<usize>`
#[inline(always)]
pub unsafe fn f274_is_plain() -> bool {
    let mut _0: bool;
    let mut _1: bool;
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: bool;
    'b0: {
        'b1: {
            _3 = f286_size_of();
            _1 = _3 <= 24usize;
            if _1 {
            } else {
                break 'b1;
            }
            _4 = f330_has_pointer();
            _2 = !_4;
            if _2 {
            } else {
                break 'b1;
            }
            _0 = true;
            break 'b0;
        }
        _0 = false;
    }
    return _0;
}

/// `std::collections::btree_map::search::probe<usize, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<usize, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>>>`
#[inline(always)]
pub unsafe fn f275_probe(mut _0: T30_RefSlice, mut _1: usize, mut _2: T7_Block) -> T79_Ordering {
    let mut _3: T79_Ordering;
    let mut _4: T7_Block;
    let mut _5: *mut u8;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _9: usize;
    let mut _13: *mut u8;
    _4 = _2;
    _6 = _1;
    _9 = _0.f1;
    _7 = _0.f0;
    _9 = rt::Int::sub(_9, _6);
    _9 = rt::Int::sub(_9, 1usize);
    _13 = _7.cast::<usize>().wrapping_add(_6).cast::<u8>();
    _5 = _13;
    _3 = f333_against(_4, _5);
    return _3;
}

/// `core::cmp::impl-Ordering::is_lt`
#[inline]
pub unsafe fn f276_is_lt(mut _0: T79_Ordering) -> bool {
    let mut _1: bool;
    let mut _5: u32;
    _5 = rt::Enum::variant_of(&_0);
    match _5 as u32 {
        0 => {
            _1 = true;
        }
        _ => {
            _1 = false;
        }
    }
    return _1;
}

/// `std::collections::btree_map::search::stride<usize, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<usize, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>>>`
#[inline(always)]
pub unsafe fn f277_stride(mut _0: T30_RefSlice, mut _1: usize, mut _2: usize, mut _3: usize, mut _4: T7_Block) -> T78_Result {
    let mut _5: T78_Result;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: T79_Ordering;
    let mut _10: T30_RefSlice;
    let mut _11: bool;
    let mut _12: bool;
    let mut _13: bool;
    let mut _14: T78_Result;
    let mut _15: T78_Result;
    let mut _16: T75_generated_5515cc7a453fbe40;
    let mut _17: T75_generated_5515cc7a453fbe40;
    let mut _18: *mut u8;
    let mut _20: usize;
    'b0: {
        'l1: loop {
            _7 = rt::Int::sub(_2, _1);
            _6 = _3 < _7;
            if _6 {
                _8 = rt::Int::add(_1, _3);
                _20 = _0.f1;
                _18 = _0.f0;
                _10 = T30_RefSlice { f0: rt::non_null_field(_18), f1: _20 };
                _9 = f275_probe(_10, _8, _4);
                _12 = f334_is_gt(_9);
                _11 = !_12;
                if _11 {
                    _13 = f335_is_eq(_9);
                    if _13 {
                        _14 = T78_Result::v0(_8);
                        return _14;
                    }
                    _16 = T75_generated_5515cc7a453fbe40 { f0: _1, f1: _8 };
                    _15 = T78_Result::v1(_16);
                    return _15;
                }
                _1 = rt::Int::add(_8, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    _17 = T75_generated_5515cc7a453fbe40 { f0: _1, f1: _2 };
    _5 = T78_Result::v1(_17);
    return _5;
}

/// `std::collections::btree_map::search::halve<usize, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<usize, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>>>`
#[inline(always)]
pub unsafe fn f278_halve(mut _0: T30_RefSlice, mut _1: T7_Block) -> T60_Result {
    let mut _2: T60_Result;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: T75_generated_5515cc7a453fbe40;
    let mut _6: usize;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: T79_Ordering;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: T30_RefSlice;
    let mut _15: usize;
    let mut _16: bool;
    let mut _17: T60_Result;
    let mut _18: usize;
    let mut _19: bool;
    let mut _20: *mut u8;
    let mut _22: usize;
    _6 = f36_len(_0);
    _5 = T75_generated_5515cc7a453fbe40 { f0: 0usize, f1: _6 };
    _3 = _5.f0;
    _4 = _5.f1;
    'b0: {
        'l1: loop {
            _7 = _4 > 0usize;
            if _7 {
                _10 = _3;
                _12 = _4;
                _13 = rt::Int::div(_4, 2usize);
                _11 = rt::Int::sub(_12, _13);
                _8 = rt::Int::add(_10, _11);
                _22 = _0.f1;
                _20 = _0.f0;
                _14 = T30_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                _15 = rt::Int::sub(_8, 1usize);
                _9 = f275_probe(_14, _15, _1);
                _16 = f335_is_eq(_9);
                if _16 {
                    _18 = rt::Int::sub(_8, 1usize);
                    _17 = T60_Result::v0(_18);
                    return _17;
                }
                _19 = f334_is_gt(_9);
                if _19 {
                    _3 = _8;
                }
                _4 = rt::Int::div(_4, 2usize);
            } else {
                break 'b0;
            }
        }
    }
    _2 = T60_Result::v1(_3);
    return _2;
}

/// `std::collections::btree_map::search::probe<usize, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<usize, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<usize, impl core::cmp::scalars::impl-Ord-for-usize>>>`
#[inline(always)]
pub unsafe fn f279_probe(mut _0: T30_RefSlice, mut _1: usize, mut _2: T59_Key) -> T79_Ordering {
    let mut _3: T79_Ordering;
    let mut _4: T59_Key;
    let mut _5: *mut u8;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _9: usize;
    let mut _13: *mut u8;
    _4 = _2;
    _6 = _1;
    _9 = _0.f1;
    _7 = _0.f0;
    _9 = rt::Int::sub(_9, _6);
    _9 = rt::Int::sub(_9, 1usize);
    _13 = _7.cast::<usize>().wrapping_add(_6).cast::<u8>();
    _5 = _13;
    _3 = f336_against(_4, _5);
    return _3;
}

/// `std::collections::btree_map::search::search<usize, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<usize, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<usize, impl core::cmp::scalars::impl-Ord-for-usize>>>`
#[inline(always)]
pub unsafe fn f280_search(mut _0: T30_RefSlice, mut _1: usize, mut _2: T59_Key) -> T60_Result {
    let mut _3: T60_Result;
    let mut _4: bool;
    let mut _5: T60_Result;
    let mut _6: T30_RefSlice;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: bool;
    let mut _10: usize;
    let mut _11: T60_Result;
    let mut _12: T30_RefSlice;
    let mut _13: bool;
    let mut _14: bool;
    let mut _15: bool;
    let mut _16: usize;
    let mut _17: T79_Ordering;
    let mut _18: T30_RefSlice;
    let mut _19: *mut u8;
    let mut _20: T30_RefSlice;
    let mut _21: T78_Result;
    let mut _22: usize;
    let mut _23: T60_Result;
    let mut _24: usize;
    let mut _25: T60_Result;
    let mut _26: T30_RefSlice;
    let mut _27: *mut u8;
    let mut _29: usize;
    let mut _30: u32;
    _4 = f268_is_like_number();
    if _4 {
        _29 = _0.f1;
        _27 = _0.f0;
        _6 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _5 = f337_narrow(_6, _2);
        return _5;
    }
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _7 = f270_is_like_text();
                    if _7 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _10 = f36_len(_0);
                _8 = _10 >= 16usize;
                if _8 {
                } else {
                    break 'b1;
                }
                _9 = f272_is_spread(_1);
                if _9 {
                } else {
                    break 'b1;
                }
            }
            _29 = _0.f1;
            _27 = _0.f0;
            _12 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
            _11 = f338_scan(_12, _2);
            return _11;
        }
    }
    'b4: {
        'b5: {
            _13 = f274_is_plain();
            if _13 {
            } else {
                break 'b5;
            }
            _16 = f36_len(_0);
            _14 = _16 >= 16usize;
            if _14 {
            } else {
                break 'b5;
            }
            _29 = _0.f1;
            _27 = _0.f0;
            _18 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
            _17 = f279_probe(_18, 3usize, _2);
            _15 = f276_is_lt(_17);
            if _15 {
            } else {
                break 'b5;
            }
            {
                let mut storage = core::mem::MaybeUninit::<T78_Result>::uninit();
                _19 = (&raw mut storage).cast::<u8>();
                _29 = _0.f1;
                _27 = _0.f0;
                _20 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
                _21 = f339_stride(_20, 0usize, 3usize, 0usize, _2);
                _19.cast::<T78_Result>().write(_21);
                _30 = <T78_Result as rt::Enum>::variant(_19, true);
                match _30 as u32 {
                    0 => {
                        _22 = _19.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                        _23 = T60_Result::v0(_22);
                        return _23;
                    }
                    1 => {
                        _24 = _19.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                        _25 = T60_Result::v1(_24);
                        return _25;
                    }
                    _ => {
                        rt::unreachable();
                    }
                }
            }
        }
    }
    _29 = _0.f1;
    _27 = _0.f0;
    _26 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _3 = f340_halve(_26, _2);
    return _3;
}

/// `std::collections::btree_map::node::impl-Node-K-V::split<usize, demos_follower::Place>`
pub unsafe fn f281_split(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> T80_Option {
    let mut _3: T80_Option;
    let mut _4: usize;
    let mut _5: T6_Row;
    let mut _6: T8_Vec;
    let mut _7: T50_generated_5515cc7a453fbe40;
    let mut _8: bool;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _11: T80_Option;
    let mut _13: *mut u8;
    let mut _14: usize;
    let mut _15: *mut u8;
    let mut _16: usize;
    let mut _17: T51_Option;
    let mut _18: *mut u8;
    let mut _19: T81_generated_5515cc7a453fbe40;
    let mut _20: T50_generated_5515cc7a453fbe40;
    let mut _21: T5_Node;
    _10 = _0;
    _9 = f91_len(_10);
    _8 = _9 <= _1;
    if _8 {
        _11 = T80_Option::v0();
        return _11;
    }
    _4 = rt::Int::add(_2, 1usize);
    _14 = f341_room_after(_2);
    _13 = _0;
    _5 = f342_split_off(_13, _4, _14);
    _15 = _0.wrapping_add(const { rt::pick(12, 16) });
    _16 = rt::Int::add(63usize, 2usize);
    _6 = f343_tail(_15, _4, _16);
    _18 = _0;
    _17 = f344_pop_last(_18);
    _7 = f345_unwrap_unchecked(_17);
    _20 = _7;
    _21 = T5_Node { f0: _5, f1: _6 };
    _19 = T81_generated_5515cc7a453fbe40 { f0: _20, f1: _21 };
    _3 = T80_Option::v1(_19);
    return _3;
}

/// `alloc::vec::editing::impl-Vec-T-A::insert<std::collections::btree_map::node::Node<usize, demos_follower::Place>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::editing::impl-Vec-T-A::insert<std::collections::btree_map::node::Node<u64, usize>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f282_insert(mut _0: *mut u8, mut _1: usize, mut _2: T5_Node, mut _3: T82_Location) -> () {
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: T89_RefStr;
    let mut _8: *mut u8;
    let mut _9: T30_RefSlice;
    let mut _10: T71_generated_7f443bcd057b90f4;
    let mut _11: *mut u8;
    let mut _12: ();
    let mut _15: usize;
    _6 = _0;
    _5 = f88_len(_6);
    _4 = _5 < _1;
    if _4 {
        _8 = S1_string_0.get();
        _15 = 19usize;
        _9 = T30_RefSlice { f0: rt::non_null_field(_8), f1: _15 };
        _7 = T89_RefStr { f0: _9 };
        _10 = f346_abort(_7, _3);
        rt::unreachable();
    }
    _11 = _0;
    _12 = f347_insert_at(_11, _1, _2);
    return ();
}

/// `std::collections::btree_map::position::impl-Node-K-V::child<usize, demos_follower::Place>`
/// `std::collections::btree_map::position::impl-Node-K-V::child<u64, usize>`
#[inline]
pub unsafe fn f283_child(mut _0: *mut u8, mut _1: T70_Path, mut _2: usize) -> T83_Option {
    let mut _3: T83_Option;
    let mut _4: bool;
    let mut _5: bool;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: u32;
    let mut _9: T83_Option;
    let mut _10: T74_generated_5515cc7a453fbe40;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: T70_Path;
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _7 = _0.wrapping_add(const { rt::pick(12, 16) });
                    _6 = f88_len(_7);
                    _4 = _2 >= _6;
                    if _4 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _8 = _1.f1;
                _5 = _8 < 6u32;
                if _5 {
                } else {
                    break 'b1;
                }
            }
            _9 = T83_Option::v0();
            return _9;
        }
    }
    _12 = _0.wrapping_add(const { rt::pick(12, 16) });
    _11 = f90_at(_12, _2);
    _13 = f193_to_child(_1, _2);
    _10 = T74_generated_5515cc7a453fbe40 { f0: rt::non_null_field(_11), f1: _13 };
    _3 = T83_Option::v1(_10);
    return _3;
}

/// `alloc::vec::buffer::doubled`
#[inline]
pub unsafe fn f284_doubled(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize;
    let mut _3: usize;
    let mut _4: usize;
    _3 = rt::Int::mul(2usize, _0);
    _4 = f348_least_capacity(_1);
    _2 = f349_max(_3, _4);
    return _2;
}

/// `alloc::vec::buffer::grow_to<std::collections::btree_map::node::Node<usize, demos_follower::Place>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::buffer::grow_to<std::collections::btree_map::node::Node<u64, usize>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f285_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T10_Global;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _14: T10_Global;
    _5 = size_of::<T5_Node>();
    _6 = align_of::<T5_Node>();
    {
        let mut storage = core::mem::MaybeUninit::<T10_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T10_Global>().read();
        _7.cast::<T10_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f350_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T10_Global>().read();
        _0.cast::<T10_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `core::mem::size_of<usize>`
#[inline]
pub unsafe fn f286_size_of() -> usize {
    let mut _0: usize;
    _0 = size_of::<usize>();
    return _0;
}

/// `core::mem::size_of<demos_follower::Place>`
#[inline]
pub unsafe fn f287_size_of() -> usize {
    let mut _0: usize;
    _0 = size_of::<T33_Place>();
    return _0;
}

/// `std::collections::btree_map::room::try_make_room<usize, demos_follower::Place>`
#[inline(never)]
pub unsafe fn f288_try_make_room(mut _0: *mut u8, mut _1: *mut u8, mut _2: *mut u8, mut _3: *mut u8, mut _4: usize, mut _5: usize, mut _6: T84_Spare) -> bool {
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: *mut u8;
    let mut _12: u16;
    let mut _13: bool;
    let mut _14: bool;
    let mut _15: T90_generated_2ddfb47c19085556;
    let mut _16: u16;
    let mut _17: usize;
    let mut _18: usize;
    let mut _19: *mut u8;
    let mut _20: bool;
    let mut _21: T91_generated_5515cc7a453fbe40;
    let mut _22: T7_Block;
    let mut _23: T7_Block;
    let mut _24: u16;
    let mut _25: u16;
    let mut _26: usize;
    let mut _27: *mut u8;
    let mut _28: bool;
    let mut _29: usize;
    let mut _30: u16;
    let mut _31: usize;
    let mut _32: usize;
    let mut _33: usize;
    let mut _34: bool;
    let mut _35: bool;
    let mut _37: *mut u8;
    let mut _38: usize;
    let mut _39: usize;
    let mut _40: u16;
    let mut _41: u16;
    let mut _42: u16;
    let mut _43: u16;
    let mut _44: u16;
    let mut _45: usize;
    let mut _46: *mut u8;
    let mut _47: bool;
    let mut _48: *mut u8;
    let mut _51: u32;
    let mut _52: ();
    _8 = f351_size_of();
    'b0: {
        'b1: {
            {
                let mut storage = core::mem::MaybeUninit::<T90_generated_2ddfb47c19085556>::uninit();
                _11 = (&raw mut storage).cast::<u8>();
                _12 = _2.cast::<u16>().read();
                _15 = T90_generated_2ddfb47c19085556 { f0: _12, f1: _5, f2: _6 };
                _11.cast::<T90_generated_2ddfb47c19085556>().write(_15);
                _16 = _11.cast::<u16>().read();
                _13 = _16 == 0u16;
                if _13 {
                } else {
                    break 'b1;
                }
                _17 = _11.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                _14 = _17 == 1usize;
                if _14 {
                } else {
                    break 'b1;
                }
                _51 = <T84_Spare as rt::Enum>::variant(_11.wrapping_add(const { rt::pick(8, 16) }), true);
                match _51 as u32 {
                    0 => {
                    }
                    _ => {
                        break 'b1;
                    }
                }
                {
                    let mut storage = core::mem::MaybeUninit::<T7_Block>::uninit();
                    _19 = (&raw mut storage).cast::<u8>();
                    _47 = false;
                    _18 = f352_step_for(1usize, _8);
                    _21 = f353_try_new(_18);
                    _22 = _21.f0;
                    _19.cast::<T7_Block>().write(_22);
                    _47 = true;
                    _20 = _21.f1;
                    if _20 {
                        _23 = _19.cast::<T7_Block>().read();
                        _47 = false;
                        _48 = _0;
                        _52 = f35_drop(_48);
                        _48.cast::<T7_Block>().write(_23);
                        _24 = rt::exact!(_18, usize, u16);
                        _2.cast::<u16>().write(_24);
                        _27 = _0;
                        _26 = f165_shortcut(_27, 0usize, _18);
                        _25 = rt::exact!(_26, usize, u16);
                        _3.cast::<u16>().write(_25);
                    }
                    _28 = _20;
                    if _47 {
                        _48 = _19;
                        _52 = f35_drop(_48);
                    }
                    _47 = false;
                    return _28;
                }
            }
        }
    }
    _29 = rt::Int::add(_4, _5);
    _30 = _2.cast::<u16>().read();
    _9 = f354_capacity_for(_29, _30, _8);
    _51 = rt::Enum::variant_of(&_6);
    match _51 as u32 {
        0 => {
            _10 = 0usize;
        }
        1 => {
            _32 = rt::Int::sub(_9, _4);
            _31 = rt::Int::add(_32, 1usize);
            _10 = rt::Int::div(_31, 2usize);
        }
        2 => {
            _33 = rt::Int::sub(_9, _4);
            _10 = rt::Int::div(_33, 2usize);
        }
        _ => {
            rt::unreachable();
        }
    }
    _40 = _1.cast::<u16>().read();
    _38 = _40 as usize;
    _41 = _2.cast::<u16>().read();
    _39 = _41 as usize;
    _37 = _0;
    _35 = f355_relocate(_37, _38, _39, _10, _9, _4);
    _34 = !_35;
    if _34 {
        return false;
    }
    _42 = rt::exact!(_10, usize, u16);
    _1.cast::<u16>().write(_42);
    _43 = rt::exact!(_9, usize, u16);
    _2.cast::<u16>().write(_43);
    _46 = _0;
    _45 = f165_shortcut(_46, _10, _9);
    _44 = rt::exact!(_45, usize, u16);
    _3.cast::<u16>().write(_44);
    _7 = true;
    return _7;
}

/// `std::collections::btree_map::room::opens_front<usize, demos_follower::Place>`
#[inline(always)]
pub unsafe fn f289_opens_front(mut _0: usize, mut _1: usize, mut _2: usize, mut _3: usize) -> bool {
    let mut _4: bool;
    let mut _5: bool;
    let mut _6: bool;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: bool;
    let mut _10: usize;
    let mut _11: bool;
    let mut _12: bool;
    let mut _13: bool;
    let mut _14: bool;
    let mut _15: usize;
    let mut _16: bool;
    let mut _17: bool;
    let mut _18: bool;
    let mut _19: bool;
    let mut _20: usize;
    let mut _21: bool;
    _5 = f356_is_heavy();
    if _5 {
        'b0: {
            'b1: {
                _10 = f28_wrapping_add(_2, _3);
                _6 = _10 < 4usize;
                if _6 {
                } else {
                    break 'b1;
                }
                _11 = _2 == 0usize;
                _12 = _3 == 0usize;
                _7 = _11 != _12;
                if _7 {
                } else {
                    break 'b1;
                }
                'b2: {
                    'b3: {
                        _8 = _0 > 0usize;
                        if _8 {
                        } else {
                            break 'b3;
                        }
                        break 'b2;
                    }
                    _9 = _1 <= 11usize;
                    if _9 {
                    } else {
                        break 'b1;
                    }
                }
                _13 = _3 == 0usize;
                return _13;
            }
        }
        _15 = f28_wrapping_add(_1, 1usize);
        _14 = f294_is_near_front(_0, _15);
        return _14;
    }
    'b4: {
        'b5: {
            _16 = f291_is_two_sided(_1);
            if _16 {
            } else {
                break 'b5;
            }
            _20 = f28_wrapping_add(_2, _3);
            _17 = _20 < 4usize;
            if _17 {
            } else {
                break 'b5;
            }
            _18 = _2 != _3;
            if _18 {
            } else {
                break 'b5;
            }
            _19 = _0 > 0usize;
            if _19 {
            } else {
                break 'b5;
            }
            _21 = _2 > _3;
            return _21;
        }
    }
    _4 = f294_is_near_front(_0, _1);
    return _4;
}

/// `std::collections::btree_map::room::open_front<usize, demos_follower::Place>`
#[inline(always)]
pub unsafe fn f290_open_front(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: *mut u8, mut _4: usize, mut _5: usize) -> () {
    let mut _6: T30_RefSlice;
    let mut _7: T30_RefSlice;
    let mut _8: u16;
    let mut _9: u16;
    let mut _11: *mut u8;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: usize;
    let mut _15: ();
    let mut _16: u16;
    let mut _17: u16;
    let mut _18: u16;
    let mut _19: usize;
    let mut _20: *mut u8;
    let mut _21: usize;
    let mut _22: u16;
    let mut _23: T47_generated_5515cc7a453fbe40;
    let mut _25: *mut u8;
    let mut _26: usize;
    let mut _27: usize;
    let mut _28: u16;
    let mut _29: u16;
    let mut _31: T30_RefSlice;
    let mut _32: T30_RefSlice;
    let mut _33: ();
    let mut _34: *mut u8;
    let mut _36: usize;
    _8 = _1.cast::<u16>().read();
    _9 = rt::Int::sub(_8, 1u16);
    _1.cast::<u16>().write(_9);
    _16 = _1.cast::<u16>().read();
    _13 = _16 as usize;
    _12 = rt::Int::add(_13, 1usize);
    _17 = _1.cast::<u16>().read();
    _14 = _17 as usize;
    _11 = _0;
    _15 = f164_move_start(_11, _12, _14);
    _20 = _0;
    _22 = _1.cast::<u16>().read();
    _21 = _22 as usize;
    _19 = f165_shortcut(_20, _21, _2);
    _18 = rt::exact!(_19, usize, u16);
    _3.cast::<u16>().write(_18);
    _28 = _1.cast::<u16>().read();
    _26 = _28 as usize;
    _29 = _3.cast::<u16>().read();
    _27 = _29 as usize;
    _25 = _0;
    _23 = f161_slots_mut_by(_25, _26, _2, _27);
    _6 = _23.f0;
    _7 = _23.f1;
    _36 = _7.f1;
    _34 = _7.f0;
    _32 = T30_RefSlice { f0: rt::non_null_field(_34), f1: _36 };
    _36 = _6.f1;
    _34 = _6.f0;
    _31 = T30_RefSlice { f0: rt::non_null_field(_34), f1: _36 };
    _33 = f357_lower(_31, _32, 0usize, 0usize, _5);
    return ();
}

/// `std::collections::btree_map::room::is_two_sided<usize, demos_follower::Place>`
#[inline(always)]
pub unsafe fn f291_is_two_sided(mut _0: usize) -> bool {
    let mut _1: bool;
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: bool;
    let mut _6: bool;
    _2 = f356_is_heavy();
    if _2 {
        _3 = _0 > 4usize;
        return _3;
    }
    'b0: {
        'b1: {
            _6 = f243_is_light();
            _4 = !_6;
            if _4 {
            } else {
                break 'b1;
            }
            _5 = _0 > 11usize;
            if _5 {
            } else {
                break 'b1;
            }
            _1 = true;
            break 'b0;
        }
        _1 = false;
    }
    return _1;
}

/// `std::collections::btree_map::shifting::open<usize, demos_follower::Place>`
#[inline(always)]
pub unsafe fn f292_open(mut _0: T30_RefSlice, mut _1: T30_RefSlice, mut _2: usize, mut _3: usize) -> () {
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: T30_RefSlice;
    let mut _11: T30_RefSlice;
    let mut _12: ();
    let mut _13: T30_RefSlice;
    let mut _14: ();
    let mut _15: bool;
    let mut _17: T30_RefSlice;
    let mut _18: T30_RefSlice;
    let mut _19: ();
    let mut _20: *mut u8;
    let mut _22: usize;
    _4 = f243_is_light();
    'b0: {
        'b1: {
            if _4 {
            } else {
                break 'b1;
            }
            _6 = _3 > 15usize;
            if _6 {
            } else {
                break 'b1;
            }
            _22 = _0.f1;
            _20 = _0.f0;
            _10 = T30_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
            _9 = f36_len(_10);
            _8 = rt::Int::sub(_9, _2);
            _7 = _8 > 16usize;
            if _7 {
            } else {
                break 'b1;
            }
            _22 = _0.f1;
            _20 = _0.f0;
            _11 = T30_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
            _12 = f359_raise_chunks(_11, _2);
            _22 = _1.f1;
            _20 = _1.f0;
            _13 = T30_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
            _14 = f360_raise_chunks(_13, _2);
            return ();
        }
    }
    'b2: {
        'b3: {
            if _4 {
            } else {
                break 'b3;
            }
            _15 = _3 <= 15usize;
            if _15 {
            } else {
                break 'b3;
            }
            _5 = 0usize;
            break 'b2;
        }
        _5 = _2;
    }
    _22 = _1.f1;
    _20 = _1.f0;
    _18 = T30_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
    _22 = _0.f1;
    _20 = _0.f0;
    _17 = T30_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
    _19 = f296_raise(_17, _18, _5, _2, _3);
    return ();
}

/// `std::collections::btree_map::search::follow<usize, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<usize, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>>>`
#[inline(always)]
pub unsafe fn f293_follow(mut _0: T30_RefSlice, mut _1: T11_Trend, mut _2: usize, mut _3: T7_Block) -> T60_Result {
    let mut _4: T60_Result;
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: u16;
    let mut _10: u16;
    let mut _11: usize;
    let mut _12: bool;
    let mut _13: u16;
    let mut _14: T79_Ordering;
    let mut _15: T30_RefSlice;
    let mut _17: bool;
    let mut _18: T60_Result;
    let mut _19: T60_Result;
    let mut _21: bool;
    let mut _22: usize;
    let mut _23: T60_Result;
    let mut _24: T30_RefSlice;
    let mut _25: *mut u8;
    let mut _27: usize;
    let mut _28: u32;
    _5 = f36_len(_0);
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _9 = _1.f0;
                    _6 = _9 == 21845u16;
                    if _6 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _10 = _1.f0;
                _7 = _10 == 43690u16;
                if _7 {
                } else {
                    break 'b1;
                }
            }
            _8 = _5 > 0usize;
            if _8 {
            } else {
                break 'b1;
            }
            _13 = _1.f0;
            _12 = _13 == 21845u16;
            if _12 {
                _11 = 0usize;
            } else {
                _11 = rt::Int::sub(_5, 1usize);
            }
            _27 = _0.f1;
            _25 = _0.f0;
            _15 = T30_RefSlice { f0: rt::non_null_field(_25), f1: _27 };
            _14 = f275_probe(_15, _11, _3);
            'b4: {
                _28 = rt::Enum::variant_of(&_14);
                match _28 as u32 {
                    0 => {
                        'b5: {
                            _17 = _11 == 0usize;
                            if _17 {
                            } else {
                                break 'b5;
                            }
                            _18 = T60_Result::v1(0usize);
                            return _18;
                        }
                    }
                    1 => {
                        'b6: {
                            _19 = T60_Result::v0(_11);
                            return _19;
                        }
                    }
                    2 => {
                        'b7: {
                            _22 = rt::Int::add(_11, 1usize);
                            _21 = _22 == _5;
                            if _21 {
                            } else {
                                break 'b7;
                            }
                            _23 = T60_Result::v1(_5);
                            return _23;
                        }
                    }
                    _ => {
                    }
                }
                'b8: {
                    break 'b4;
                }
            }
            break 'b0;
        }
    }
    _27 = _0.f1;
    _25 = _0.f0;
    _24 = T30_RefSlice { f0: rt::non_null_field(_25), f1: _27 };
    _4 = f230_search(_24, _2, _3);
    return _4;
}

/// `std::collections::btree_map::room::is_near_front<usize, demos_follower::Place>`
#[inline(always)]
pub unsafe fn f294_is_near_front(mut _0: usize, mut _1: usize) -> bool {
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: bool;
    _3 = f291_is_two_sided(_1);
    if _3 {
        _5 = rt::Int::div(_1, 2usize);
        _4 = _0 < _5;
        return _4;
    }
    'b0: {
        'b1: {
            _6 = _1 > 8usize;
            if _6 {
            } else {
                break 'b1;
            }
            _7 = _0 == 0usize;
            if _7 {
            } else {
                break 'b1;
            }
            _2 = true;
            break 'b0;
        }
        _2 = false;
    }
    return _2;
}

/// `std::collections::btree_map::shifting::close<usize, demos_follower::Place>`
#[inline(always)]
pub unsafe fn f295_close(mut _0: T30_RefSlice, mut _1: T30_RefSlice, mut _2: usize, mut _3: usize) -> () {
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: bool;
    let mut _10: bool;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: T30_RefSlice;
    let mut _14: T30_RefSlice;
    let mut _15: ();
    let mut _16: T30_RefSlice;
    let mut _17: ();
    let mut _18: bool;
    let mut _20: T30_RefSlice;
    let mut _21: T30_RefSlice;
    let mut _22: ();
    let mut _23: *mut u8;
    let mut _25: usize;
    'b0: {
        'b1: {
            _6 = f243_is_light();
            if _6 {
            } else {
                break 'b1;
            }
            'b2: {
                'b3: {
                    _7 = _3 <= 15usize;
                    if _7 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _8 = _2 < _3;
                if _8 {
                } else {
                    break 'b1;
                }
            }
            _4 = true;
            break 'b0;
        }
        _4 = false;
    }
    'b4: {
        'b5: {
            if _4 {
            } else {
                break 'b5;
            }
            _9 = _3 > 15usize;
            if _9 {
            } else {
                break 'b5;
            }
            _25 = _0.f1;
            _23 = _0.f0;
            _13 = T30_RefSlice { f0: rt::non_null_field(_23), f1: _25 };
            _12 = f36_len(_13);
            _11 = rt::Int::sub(_12, _2);
            _10 = _11 > 16usize;
            if _10 {
            } else {
                break 'b5;
            }
            _25 = _0.f1;
            _23 = _0.f0;
            _14 = T30_RefSlice { f0: rt::non_null_field(_23), f1: _25 };
            _15 = f361_lower_chunks(_14, _2);
            _25 = _1.f1;
            _23 = _1.f0;
            _16 = T30_RefSlice { f0: rt::non_null_field(_23), f1: _25 };
            _17 = f362_lower_chunks(_16, _2);
            return ();
        }
    }
    'b6: {
        'b7: {
            if _4 {
            } else {
                break 'b7;
            }
            _18 = _3 <= 15usize;
            if _18 {
            } else {
                break 'b7;
            }
            _5 = 0usize;
            break 'b6;
        }
        _5 = _2;
    }
    _25 = _1.f1;
    _23 = _1.f0;
    _21 = T30_RefSlice { f0: rt::non_null_field(_23), f1: _25 };
    _25 = _0.f1;
    _23 = _0.f0;
    _20 = T30_RefSlice { f0: rt::non_null_field(_23), f1: _25 };
    _22 = f357_lower(_20, _21, _5, _2, _3);
    return ();
}

/// `std::collections::btree_map::shifting::raise<usize, demos_follower::Place>`
#[inline(always)]
pub unsafe fn f296_raise(mut _0: T30_RefSlice, mut _1: T30_RefSlice, mut _2: usize, mut _3: usize, mut _4: usize) -> () {
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: bool;
    let mut _12: T30_RefSlice;
    let mut _13: usize;
    let mut _14: ();
    let mut _16: T30_RefSlice;
    let mut _17: usize;
    let mut _18: ();
    let mut _19: *mut u8;
    let mut _21: usize;
    _5 = _4;
    'b0: {
        'l1: loop {
            _6 = _5 > _2;
            if _6 {
                _8 = _5;
                _10 = _3 < _5;
                _9 = _10 as usize;
                _7 = rt::Int::sub(_8, _9);
                _13 = _5;
                _21 = _0.f1;
                _19 = _0.f0;
                _12 = T30_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
                _14 = f363_carry(_12, _7, _13, true);
                _17 = _5;
                _21 = _1.f1;
                _19 = _1.f0;
                _16 = T30_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
                _18 = f364_carry(_16, _7, _17, true);
                _5 = rt::Int::sub(_5, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `core::process::abort`
pub unsafe fn f297_abort() -> T71_generated_7f443bcd057b90f4 {
    rt::abort();
}

/// `alloc::vec::impl-Vec-T-A-2::as_mut_slice<std::collections::btree_map::node::Node<usize, demos_follower::Place>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::impl-Vec-T-A-2::as_mut_slice<std::collections::btree_map::node::Node<u64, usize>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f298_as_mut_slice(mut _0: *mut u8) -> T30_RefSlice {
    let mut _1: T30_RefSlice;
    let mut _2: T30_RefSlice;
    let mut _3: T30_RefSlice;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _7: usize;
    _4 = _0;
    _3 = f126_deref_mut(_4);
    _7 = _3.f1;
    _5 = _3.f0;
    _2 = T30_RefSlice { f0: rt::non_null_field(_5), f1: _7 };
    _7 = _2.f1;
    _5 = _2.f0;
    _1 = T30_RefSlice { f0: rt::non_null_field(_5), f1: _7 };
    return _1;
}

/// `core::slice::checked_index_mut<std::collections::btree_map::node::Node<usize, demos_follower::Place>>`
/// `core::slice::checked_index_mut<std::collections::btree_map::node::Node<u64, usize>>`
#[inline]
pub unsafe fn f299_checked_index_mut(mut _0: T30_RefSlice, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: T30_RefSlice;
    let mut _6: T89_RefStr;
    let mut _7: *mut u8;
    let mut _8: T30_RefSlice;
    let mut _9: T71_generated_7f443bcd057b90f4;
    let mut _10: T82_Location;
    let mut _11: T30_RefSlice;
    let mut _12: *mut u8;
    let mut _14: usize;
    _14 = _0.f1;
    _12 = _0.f0;
    _5 = T30_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
    _4 = f36_len(_5);
    _3 = _1 >= _4;
    if _3 {
        _7 = S2_string_0.get();
        _14 = 19usize;
        _8 = T30_RefSlice { f0: rt::non_null_field(_7), f1: _14 };
        _6 = T89_RefStr { f0: _8 };
        _10 = T82_Location::v0();
        _9 = f346_abort(_6, _10);
        rt::unreachable();
    }
    _14 = _0.f1;
    _12 = _0.f0;
    _11 = T30_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
    _2 = f365_index_mut(_11, _1);
    return _2;
}

/// `std::collections::btree_map::node::impl-Node-K-V-2::mend<usize, demos_follower::Place, impl core::ops::impl-Drop-for-T<usize>, impl demos_follower::Place::impl-Drop>`
#[inline]
pub unsafe fn f300_mend(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: bool;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: *mut u8;
    _3 = _0;
    _2 = f366_is_sparse(_3, _1);
    if _2 {
        _5 = _0;
        _4 = f367_refill(_5, _1);
    }
    return ();
}

/// `std::collections::btree_map::node::take_own<usize, demos_follower::Place, impl core::ops::impl-Drop-for-T<usize>, impl demos_follower::Place::impl-Drop>`
pub unsafe fn f301_take_own(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> T50_generated_5515cc7a453fbe40 {
    let mut _3: T50_generated_5515cc7a453fbe40;
    let mut _4: T50_generated_5515cc7a453fbe40;
    let mut _5: bool;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: T50_generated_5515cc7a453fbe40;
    let mut _9: *mut u8;
    let mut _10: T51_Option;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    _7 = _1;
    _6 = f88_len(_7);
    _5 = _6 == 0usize;
    if _5 {
        _9 = _0;
        _8 = f368_remove_seldom(_9, _2);
        return _8;
    }
    _12 = _1;
    _11 = f90_at(_12, _2);
    _13 = _11;
    _10 = f369_pop_last(_13);
    _4 = f345_unwrap_unchecked(_10);
    _14 = _0;
    _3 = f370_replace(_14, _2, _4);
    return _3;
}

/// `std::collections::btree_map::node::impl-Node-K-V-2::shrink<usize, demos_follower::Place, impl core::ops::impl-Drop-for-T<usize>, impl demos_follower::Place::impl-Drop>`
#[inline]
pub unsafe fn f302_shrink(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: T5_Node;
    let mut _9: *mut u8;
    let mut _10: T82_Location;
    let mut _11: *mut u8;
    let mut _15: ();
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _5 = _0;
                    _4 = f91_len(_5);
                    _2 = _4 > 0usize;
                    if _2 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _7 = _0.wrapping_add(const { rt::pick(12, 16) });
                _6 = f88_len(_7);
                _3 = _6 == 0usize;
                if _3 {
                } else {
                    break 'b1;
                }
            }
            return false;
        }
    }
    _9 = _0.wrapping_add(const { rt::pick(12, 16) });
    _10 = T82_Location::v0();
    _8 = f371_swap_remove(_9, 0usize, _10);
    _11 = _0;
    _15 = f98_drop(_11);
    _11.cast::<T5_Node>().write(_8);
    _1 = true;
    return _1;
}

/// `core::slice::impl-RefSlice-a-T::split_at<core::slot::Slot<u64>>`
/// `core::slice::impl-MutSlice-a-T::split_at_mut<core::slot::Slot<u64>>`
#[inline]
pub unsafe fn f303_split_at(mut _0: T30_RefSlice, mut _1: usize) -> T47_generated_5515cc7a453fbe40 {
    let mut _2: T47_generated_5515cc7a453fbe40;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: T30_RefSlice;
    let mut _7: T30_RefSlice;
    let mut _8: T30_RefSlice;
    let mut _9: T30_RefSlice;
    let mut _10: *mut u8;
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _14: usize;
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = f372_element(_3, _1);
    _7 = T30_RefSlice { f0: rt::non_null_field(_3), f1: _1 };
    _14 = _7.f1;
    _12 = _7.f0;
    _6 = T30_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
    _10 = _5;
    _11 = rt::Int::sub(_4, _1);
    _9 = T30_RefSlice { f0: rt::non_null_field(_10), f1: _11 };
    _14 = _9.f1;
    _12 = _9.f0;
    _8 = T30_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
    _2 = T47_generated_5515cc7a453fbe40 { f0: _6, f1: _8 };
    return _2;
}

/// `core::slice::slots::values<u64>`
#[inline]
pub unsafe fn f304_values(mut _0: T30_RefSlice) -> T30_RefSlice {
    let mut _1: T30_RefSlice;
    let mut _2: T30_RefSlice;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: T30_RefSlice;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _10: usize;
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = size_of::<T52_Slot>();
    _7 = _3;
    _6 = T30_RefSlice { f0: rt::non_null_field(_7), f1: _4 };
    _10 = _6.f1;
    _8 = _6.f0;
    _2 = T30_RefSlice { f0: rt::non_null_field(_8), f1: _10 };
    _10 = _2.f1;
    _8 = _2.f0;
    _1 = T30_RefSlice { f0: rt::non_null_field(_8), f1: _10 };
    return _1;
}

/// `std::collections::btree_map::search::probe<u64, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<u64, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<u64, impl core::cmp::scalars::impl-Ord-for-u64>>>`
#[inline(always)]
pub unsafe fn f306_probe(mut _0: T30_RefSlice, mut _1: usize, mut _2: T59_Key) -> T79_Ordering {
    let mut _3: T79_Ordering;
    let mut _4: T59_Key;
    let mut _5: *mut u8;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _9: usize;
    let mut _13: *mut u8;
    _4 = _2;
    _6 = _1;
    _9 = _0.f1;
    _7 = _0.f0;
    _9 = rt::Int::sub(_9, _6);
    _9 = rt::Int::sub(_9, 1usize);
    _13 = _7.cast::<u64>().wrapping_add(_6).cast::<u8>();
    _5 = _13;
    _3 = f373_against(_4, _5);
    return _3;
}

/// `std::collections::btree_map::search::search<u64, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<u64, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<u64, impl core::cmp::scalars::impl-Ord-for-u64>>>`
#[inline(always)]
pub unsafe fn f307_search(mut _0: T30_RefSlice, mut _1: usize, mut _2: T59_Key) -> T60_Result {
    let mut _3: T60_Result;
    let mut _4: bool;
    let mut _5: T60_Result;
    let mut _6: T30_RefSlice;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: bool;
    let mut _10: usize;
    let mut _11: T60_Result;
    let mut _12: T30_RefSlice;
    let mut _13: bool;
    let mut _14: bool;
    let mut _15: bool;
    let mut _16: usize;
    let mut _17: T79_Ordering;
    let mut _18: T30_RefSlice;
    let mut _19: *mut u8;
    let mut _20: T30_RefSlice;
    let mut _21: T78_Result;
    let mut _22: usize;
    let mut _23: T60_Result;
    let mut _24: usize;
    let mut _25: T60_Result;
    let mut _26: T30_RefSlice;
    let mut _27: *mut u8;
    let mut _29: usize;
    let mut _30: u32;
    _4 = f374_is_like_number();
    if _4 {
        _29 = _0.f1;
        _27 = _0.f0;
        _6 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _5 = f375_narrow(_6, _2);
        return _5;
    }
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _7 = f376_is_like_text();
                    if _7 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _10 = f36_len(_0);
                _8 = _10 >= 16usize;
                if _8 {
                } else {
                    break 'b1;
                }
                _9 = f377_is_spread(_1);
                if _9 {
                } else {
                    break 'b1;
                }
            }
            _29 = _0.f1;
            _27 = _0.f0;
            _12 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
            _11 = f378_scan(_12, _2);
            return _11;
        }
    }
    'b4: {
        'b5: {
            _13 = f379_is_plain();
            if _13 {
            } else {
                break 'b5;
            }
            _16 = f36_len(_0);
            _14 = _16 >= 16usize;
            if _14 {
            } else {
                break 'b5;
            }
            _29 = _0.f1;
            _27 = _0.f0;
            _18 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
            _17 = f306_probe(_18, 3usize, _2);
            _15 = f276_is_lt(_17);
            if _15 {
            } else {
                break 'b5;
            }
            {
                let mut storage = core::mem::MaybeUninit::<T78_Result>::uninit();
                _19 = (&raw mut storage).cast::<u8>();
                _29 = _0.f1;
                _27 = _0.f0;
                _20 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
                _21 = f380_stride(_20, 0usize, 3usize, 0usize, _2);
                _19.cast::<T78_Result>().write(_21);
                _30 = <T78_Result as rt::Enum>::variant(_19, true);
                match _30 as u32 {
                    0 => {
                        _22 = _19.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                        _23 = T60_Result::v0(_22);
                        return _23;
                    }
                    1 => {
                        _24 = _19.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                        _25 = T60_Result::v1(_24);
                        return _25;
                    }
                    _ => {
                        rt::unreachable();
                    }
                }
            }
        }
    }
    _29 = _0.f1;
    _27 = _0.f0;
    _26 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _3 = f381_halve(_26, _2);
    return _3;
}

/// `std::collections::btree_map::node::impl-Node-K-V::split<u64, usize>`
pub unsafe fn f308_split(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> T86_Option {
    let mut _3: T86_Option;
    let mut _4: usize;
    let mut _5: T6_Row;
    let mut _6: T8_Vec;
    let mut _7: T35_generated_5515cc7a453fbe40;
    let mut _8: bool;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _11: T86_Option;
    let mut _13: *mut u8;
    let mut _14: usize;
    let mut _15: *mut u8;
    let mut _16: usize;
    let mut _17: T36_Option;
    let mut _18: *mut u8;
    let mut _19: T87_generated_5515cc7a453fbe40;
    let mut _20: T35_generated_5515cc7a453fbe40;
    let mut _21: T5_Node;
    _10 = _0;
    _9 = f91_len(_10);
    _8 = _9 <= _1;
    if _8 {
        _11 = T86_Option::v0();
        return _11;
    }
    _4 = rt::Int::add(_2, 1usize);
    _14 = f341_room_after(_2);
    _13 = _0;
    _5 = f382_split_off(_13, _4, _14);
    _15 = _0.wrapping_add(const { rt::pick(12, 16) });
    _16 = rt::Int::add(63usize, 2usize);
    _6 = f343_tail(_15, _4, _16);
    _18 = _0;
    _17 = f384_pop_last(_18);
    _7 = f385_unwrap_unchecked(_17);
    _20 = _7;
    _21 = T5_Node { f0: _5, f1: _6 };
    _19 = T87_generated_5515cc7a453fbe40 { f0: _20, f1: _21 };
    _3 = T86_Option::v1(_19);
    return _3;
}

/// `core::mem::size_of<u64>`
#[inline]
pub unsafe fn f312_size_of() -> usize {
    let mut _0: usize;
    _0 = size_of::<u64>();
    return _0;
}

/// `std::collections::btree_map::room::try_make_room<u64, usize>`
#[inline(never)]
pub unsafe fn f313_try_make_room(mut _0: *mut u8, mut _1: *mut u8, mut _2: *mut u8, mut _3: *mut u8, mut _4: usize, mut _5: usize, mut _6: T84_Spare) -> bool {
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: *mut u8;
    let mut _12: u16;
    let mut _13: bool;
    let mut _14: bool;
    let mut _15: T90_generated_2ddfb47c19085556;
    let mut _16: u16;
    let mut _17: usize;
    let mut _18: usize;
    let mut _19: *mut u8;
    let mut _20: bool;
    let mut _21: T91_generated_5515cc7a453fbe40;
    let mut _22: T7_Block;
    let mut _23: T7_Block;
    let mut _24: u16;
    let mut _25: u16;
    let mut _26: usize;
    let mut _27: *mut u8;
    let mut _28: bool;
    let mut _29: usize;
    let mut _30: u16;
    let mut _31: usize;
    let mut _32: usize;
    let mut _33: usize;
    let mut _34: bool;
    let mut _35: bool;
    let mut _37: *mut u8;
    let mut _38: usize;
    let mut _39: usize;
    let mut _40: u16;
    let mut _41: u16;
    let mut _42: u16;
    let mut _43: u16;
    let mut _44: u16;
    let mut _45: usize;
    let mut _46: *mut u8;
    let mut _47: bool;
    let mut _48: *mut u8;
    let mut _51: u32;
    let mut _52: ();
    _8 = f387_size_of();
    'b0: {
        'b1: {
            {
                let mut storage = core::mem::MaybeUninit::<T90_generated_2ddfb47c19085556>::uninit();
                _11 = (&raw mut storage).cast::<u8>();
                _12 = _2.cast::<u16>().read();
                _15 = T90_generated_2ddfb47c19085556 { f0: _12, f1: _5, f2: _6 };
                _11.cast::<T90_generated_2ddfb47c19085556>().write(_15);
                _16 = _11.cast::<u16>().read();
                _13 = _16 == 0u16;
                if _13 {
                } else {
                    break 'b1;
                }
                _17 = _11.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                _14 = _17 == 1usize;
                if _14 {
                } else {
                    break 'b1;
                }
                _51 = <T84_Spare as rt::Enum>::variant(_11.wrapping_add(const { rt::pick(8, 16) }), true);
                match _51 as u32 {
                    0 => {
                    }
                    _ => {
                        break 'b1;
                    }
                }
                {
                    let mut storage = core::mem::MaybeUninit::<T7_Block>::uninit();
                    _19 = (&raw mut storage).cast::<u8>();
                    _47 = false;
                    _18 = f352_step_for(1usize, _8);
                    _21 = f388_try_new(_18);
                    _22 = _21.f0;
                    _19.cast::<T7_Block>().write(_22);
                    _47 = true;
                    _20 = _21.f1;
                    if _20 {
                        _23 = _19.cast::<T7_Block>().read();
                        _47 = false;
                        _48 = _0;
                        _52 = f35_drop(_48);
                        _48.cast::<T7_Block>().write(_23);
                        _24 = rt::exact!(_18, usize, u16);
                        _2.cast::<u16>().write(_24);
                        _27 = _0;
                        _26 = f180_shortcut(_27, 0usize, _18);
                        _25 = rt::exact!(_26, usize, u16);
                        _3.cast::<u16>().write(_25);
                    }
                    _28 = _20;
                    if _47 {
                        _48 = _19;
                        _52 = f35_drop(_48);
                    }
                    _47 = false;
                    return _28;
                }
            }
        }
    }
    _29 = rt::Int::add(_4, _5);
    _30 = _2.cast::<u16>().read();
    _9 = f354_capacity_for(_29, _30, _8);
    _51 = rt::Enum::variant_of(&_6);
    match _51 as u32 {
        0 => {
            _10 = 0usize;
        }
        1 => {
            _32 = rt::Int::sub(_9, _4);
            _31 = rt::Int::add(_32, 1usize);
            _10 = rt::Int::div(_31, 2usize);
        }
        2 => {
            _33 = rt::Int::sub(_9, _4);
            _10 = rt::Int::div(_33, 2usize);
        }
        _ => {
            rt::unreachable();
        }
    }
    _40 = _1.cast::<u16>().read();
    _38 = _40 as usize;
    _41 = _2.cast::<u16>().read();
    _39 = _41 as usize;
    _37 = _0;
    _35 = f389_relocate(_37, _38, _39, _10, _9, _4);
    _34 = !_35;
    if _34 {
        return false;
    }
    _42 = rt::exact!(_10, usize, u16);
    _1.cast::<u16>().write(_42);
    _43 = rt::exact!(_9, usize, u16);
    _2.cast::<u16>().write(_43);
    _46 = _0;
    _45 = f180_shortcut(_46, _10, _9);
    _44 = rt::exact!(_45, usize, u16);
    _3.cast::<u16>().write(_44);
    _7 = true;
    return _7;
}

/// `std::collections::btree_map::room::opens_front<u64, usize>`
#[inline(always)]
pub unsafe fn f314_opens_front(mut _0: usize, mut _1: usize, mut _2: usize, mut _3: usize) -> bool {
    let mut _4: bool;
    let mut _5: bool;
    let mut _6: bool;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: bool;
    let mut _10: usize;
    let mut _11: bool;
    let mut _12: bool;
    let mut _13: bool;
    let mut _14: bool;
    let mut _15: usize;
    let mut _16: bool;
    let mut _17: bool;
    let mut _18: bool;
    let mut _19: bool;
    let mut _20: usize;
    let mut _21: bool;
    _5 = f390_is_heavy();
    if _5 {
        'b0: {
            'b1: {
                _10 = f28_wrapping_add(_2, _3);
                _6 = _10 < 4usize;
                if _6 {
                } else {
                    break 'b1;
                }
                _11 = _2 == 0usize;
                _12 = _3 == 0usize;
                _7 = _11 != _12;
                if _7 {
                } else {
                    break 'b1;
                }
                'b2: {
                    'b3: {
                        _8 = _0 > 0usize;
                        if _8 {
                        } else {
                            break 'b3;
                        }
                        break 'b2;
                    }
                    _9 = _1 <= 11usize;
                    if _9 {
                    } else {
                        break 'b1;
                    }
                }
                _13 = _3 == 0usize;
                return _13;
            }
        }
        _15 = f28_wrapping_add(_1, 1usize);
        _14 = f319_is_near_front(_0, _15);
        return _14;
    }
    'b4: {
        'b5: {
            _16 = f316_is_two_sided(_1);
            if _16 {
            } else {
                break 'b5;
            }
            _20 = f28_wrapping_add(_2, _3);
            _17 = _20 < 4usize;
            if _17 {
            } else {
                break 'b5;
            }
            _18 = _2 != _3;
            if _18 {
            } else {
                break 'b5;
            }
            _19 = _0 > 0usize;
            if _19 {
            } else {
                break 'b5;
            }
            _21 = _2 > _3;
            return _21;
        }
    }
    _4 = f319_is_near_front(_0, _1);
    return _4;
}

/// `std::collections::btree_map::room::open_front<u64, usize>`
#[inline(always)]
pub unsafe fn f315_open_front(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: *mut u8, mut _4: usize, mut _5: usize) -> () {
    let mut _6: T30_RefSlice;
    let mut _7: T30_RefSlice;
    let mut _8: u16;
    let mut _9: u16;
    let mut _11: *mut u8;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: usize;
    let mut _15: ();
    let mut _16: u16;
    let mut _17: u16;
    let mut _18: u16;
    let mut _19: usize;
    let mut _20: *mut u8;
    let mut _21: usize;
    let mut _22: u16;
    let mut _23: T47_generated_5515cc7a453fbe40;
    let mut _25: *mut u8;
    let mut _26: usize;
    let mut _27: usize;
    let mut _28: u16;
    let mut _29: u16;
    let mut _31: T30_RefSlice;
    let mut _32: T30_RefSlice;
    let mut _33: ();
    let mut _34: *mut u8;
    let mut _36: usize;
    _8 = _1.cast::<u16>().read();
    _9 = rt::Int::sub(_8, 1u16);
    _1.cast::<u16>().write(_9);
    _16 = _1.cast::<u16>().read();
    _13 = _16 as usize;
    _12 = rt::Int::add(_13, 1usize);
    _17 = _1.cast::<u16>().read();
    _14 = _17 as usize;
    _11 = _0;
    _15 = f179_move_start(_11, _12, _14);
    _20 = _0;
    _22 = _1.cast::<u16>().read();
    _21 = _22 as usize;
    _19 = f180_shortcut(_20, _21, _2);
    _18 = rt::exact!(_19, usize, u16);
    _3.cast::<u16>().write(_18);
    _28 = _1.cast::<u16>().read();
    _26 = _28 as usize;
    _29 = _3.cast::<u16>().read();
    _27 = _29 as usize;
    _25 = _0;
    _23 = f177_slots_mut_by(_25, _26, _2, _27);
    _6 = _23.f0;
    _7 = _23.f1;
    _36 = _7.f1;
    _34 = _7.f0;
    _32 = T30_RefSlice { f0: rt::non_null_field(_34), f1: _36 };
    _36 = _6.f1;
    _34 = _6.f0;
    _31 = T30_RefSlice { f0: rt::non_null_field(_34), f1: _36 };
    _33 = f391_lower(_31, _32, 0usize, 0usize, _5);
    return ();
}

/// `std::collections::btree_map::room::is_two_sided<u64, usize>`
#[inline(always)]
pub unsafe fn f316_is_two_sided(mut _0: usize) -> bool {
    let mut _1: bool;
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: bool;
    let mut _6: bool;
    _2 = f390_is_heavy();
    if _2 {
        _3 = _0 > 4usize;
        return _3;
    }
    'b0: {
        'b1: {
            _6 = f258_is_light();
            _4 = !_6;
            if _4 {
            } else {
                break 'b1;
            }
            _5 = _0 > 11usize;
            if _5 {
            } else {
                break 'b1;
            }
            _1 = true;
            break 'b0;
        }
        _1 = false;
    }
    return _1;
}

/// `std::collections::btree_map::shifting::open<u64, usize>`
#[inline(always)]
pub unsafe fn f317_open(mut _0: T30_RefSlice, mut _1: T30_RefSlice, mut _2: usize, mut _3: usize) -> () {
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: T30_RefSlice;
    let mut _11: T30_RefSlice;
    let mut _12: ();
    let mut _13: T30_RefSlice;
    let mut _14: ();
    let mut _15: bool;
    let mut _17: T30_RefSlice;
    let mut _18: T30_RefSlice;
    let mut _19: ();
    let mut _20: *mut u8;
    let mut _22: usize;
    _4 = f258_is_light();
    'b0: {
        'b1: {
            if _4 {
            } else {
                break 'b1;
            }
            _6 = _3 > 15usize;
            if _6 {
            } else {
                break 'b1;
            }
            _22 = _0.f1;
            _20 = _0.f0;
            _10 = T30_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
            _9 = f36_len(_10);
            _8 = rt::Int::sub(_9, _2);
            _7 = _8 > 16usize;
            if _7 {
            } else {
                break 'b1;
            }
            _22 = _0.f1;
            _20 = _0.f0;
            _11 = T30_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
            _12 = f393_raise_chunks(_11, _2);
            _22 = _1.f1;
            _20 = _1.f0;
            _13 = T30_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
            _14 = f359_raise_chunks(_13, _2);
            return ();
        }
    }
    'b2: {
        'b3: {
            if _4 {
            } else {
                break 'b3;
            }
            _15 = _3 <= 15usize;
            if _15 {
            } else {
                break 'b3;
            }
            _5 = 0usize;
            break 'b2;
        }
        _5 = _2;
    }
    _22 = _1.f1;
    _20 = _1.f0;
    _18 = T30_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
    _22 = _0.f1;
    _20 = _0.f0;
    _17 = T30_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
    _19 = f321_raise(_17, _18, _5, _2, _3);
    return ();
}

/// `std::collections::btree_map::search::follow<u64, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<u64, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>>>`
#[inline(always)]
pub unsafe fn f318_follow(mut _0: T30_RefSlice, mut _1: T11_Trend, mut _2: usize, mut _3: T7_Block) -> T60_Result {
    let mut _4: T60_Result;
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: u16;
    let mut _10: u16;
    let mut _11: usize;
    let mut _12: bool;
    let mut _13: u16;
    let mut _14: T79_Ordering;
    let mut _15: T30_RefSlice;
    let mut _17: bool;
    let mut _18: T60_Result;
    let mut _19: T60_Result;
    let mut _21: bool;
    let mut _22: usize;
    let mut _23: T60_Result;
    let mut _24: T30_RefSlice;
    let mut _25: *mut u8;
    let mut _27: usize;
    let mut _28: u32;
    _5 = f36_len(_0);
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _9 = _1.f0;
                    _6 = _9 == 21845u16;
                    if _6 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _10 = _1.f0;
                _7 = _10 == 43690u16;
                if _7 {
                } else {
                    break 'b1;
                }
            }
            _8 = _5 > 0usize;
            if _8 {
            } else {
                break 'b1;
            }
            _13 = _1.f0;
            _12 = _13 == 21845u16;
            if _12 {
                _11 = 0usize;
            } else {
                _11 = rt::Int::sub(_5, 1usize);
            }
            _27 = _0.f1;
            _25 = _0.f0;
            _15 = T30_RefSlice { f0: rt::non_null_field(_25), f1: _27 };
            _14 = f394_probe(_15, _11, _3);
            'b4: {
                _28 = rt::Enum::variant_of(&_14);
                match _28 as u32 {
                    0 => {
                        'b5: {
                            _17 = _11 == 0usize;
                            if _17 {
                            } else {
                                break 'b5;
                            }
                            _18 = T60_Result::v1(0usize);
                            return _18;
                        }
                    }
                    1 => {
                        'b6: {
                            _19 = T60_Result::v0(_11);
                            return _19;
                        }
                    }
                    2 => {
                        'b7: {
                            _22 = rt::Int::add(_11, 1usize);
                            _21 = _22 == _5;
                            if _21 {
                            } else {
                                break 'b7;
                            }
                            _23 = T60_Result::v1(_5);
                            return _23;
                        }
                    }
                    _ => {
                    }
                }
                'b8: {
                    break 'b4;
                }
            }
            break 'b0;
        }
    }
    _27 = _0.f1;
    _25 = _0.f0;
    _24 = T30_RefSlice { f0: rt::non_null_field(_25), f1: _27 };
    _4 = f395_search(_24, _2, _3);
    return _4;
}

/// `std::collections::btree_map::room::is_near_front<u64, usize>`
#[inline(always)]
pub unsafe fn f319_is_near_front(mut _0: usize, mut _1: usize) -> bool {
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: bool;
    _3 = f316_is_two_sided(_1);
    if _3 {
        _5 = rt::Int::div(_1, 2usize);
        _4 = _0 < _5;
        return _4;
    }
    'b0: {
        'b1: {
            _6 = _1 > 8usize;
            if _6 {
            } else {
                break 'b1;
            }
            _7 = _0 == 0usize;
            if _7 {
            } else {
                break 'b1;
            }
            _2 = true;
            break 'b0;
        }
        _2 = false;
    }
    return _2;
}

/// `std::collections::btree_map::shifting::close<u64, usize>`
#[inline(always)]
pub unsafe fn f320_close(mut _0: T30_RefSlice, mut _1: T30_RefSlice, mut _2: usize, mut _3: usize) -> () {
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: bool;
    let mut _10: bool;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: T30_RefSlice;
    let mut _14: T30_RefSlice;
    let mut _15: ();
    let mut _16: T30_RefSlice;
    let mut _17: ();
    let mut _18: bool;
    let mut _20: T30_RefSlice;
    let mut _21: T30_RefSlice;
    let mut _22: ();
    let mut _23: *mut u8;
    let mut _25: usize;
    'b0: {
        'b1: {
            _6 = f258_is_light();
            if _6 {
            } else {
                break 'b1;
            }
            'b2: {
                'b3: {
                    _7 = _3 <= 15usize;
                    if _7 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _8 = _2 < _3;
                if _8 {
                } else {
                    break 'b1;
                }
            }
            _4 = true;
            break 'b0;
        }
        _4 = false;
    }
    'b4: {
        'b5: {
            if _4 {
            } else {
                break 'b5;
            }
            _9 = _3 > 15usize;
            if _9 {
            } else {
                break 'b5;
            }
            _25 = _0.f1;
            _23 = _0.f0;
            _13 = T30_RefSlice { f0: rt::non_null_field(_23), f1: _25 };
            _12 = f36_len(_13);
            _11 = rt::Int::sub(_12, _2);
            _10 = _11 > 16usize;
            if _10 {
            } else {
                break 'b5;
            }
            _25 = _0.f1;
            _23 = _0.f0;
            _14 = T30_RefSlice { f0: rt::non_null_field(_23), f1: _25 };
            _15 = f396_lower_chunks(_14, _2);
            _25 = _1.f1;
            _23 = _1.f0;
            _16 = T30_RefSlice { f0: rt::non_null_field(_23), f1: _25 };
            _17 = f361_lower_chunks(_16, _2);
            return ();
        }
    }
    'b6: {
        'b7: {
            if _4 {
            } else {
                break 'b7;
            }
            _18 = _3 <= 15usize;
            if _18 {
            } else {
                break 'b7;
            }
            _5 = 0usize;
            break 'b6;
        }
        _5 = _2;
    }
    _25 = _1.f1;
    _23 = _1.f0;
    _21 = T30_RefSlice { f0: rt::non_null_field(_23), f1: _25 };
    _25 = _0.f1;
    _23 = _0.f0;
    _20 = T30_RefSlice { f0: rt::non_null_field(_23), f1: _25 };
    _22 = f391_lower(_20, _21, _5, _2, _3);
    return ();
}

/// `std::collections::btree_map::shifting::raise<u64, usize>`
#[inline(always)]
pub unsafe fn f321_raise(mut _0: T30_RefSlice, mut _1: T30_RefSlice, mut _2: usize, mut _3: usize, mut _4: usize) -> () {
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: bool;
    let mut _12: T30_RefSlice;
    let mut _13: usize;
    let mut _14: ();
    let mut _16: T30_RefSlice;
    let mut _17: usize;
    let mut _18: ();
    let mut _19: *mut u8;
    let mut _21: usize;
    _5 = _4;
    'b0: {
        'l1: loop {
            _6 = _5 > _2;
            if _6 {
                _8 = _5;
                _10 = _3 < _5;
                _9 = _10 as usize;
                _7 = rt::Int::sub(_8, _9);
                _13 = _5;
                _21 = _0.f1;
                _19 = _0.f0;
                _12 = T30_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
                _14 = f397_carry(_12, _7, _13, true);
                _17 = _5;
                _21 = _1.f1;
                _19 = _1.f0;
                _16 = T30_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
                _18 = f363_carry(_16, _7, _17, true);
                _5 = rt::Int::sub(_5, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `std::collections::btree_map::node::impl-Node-K-V-2::mend<u64, usize, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>>`
#[inline]
pub unsafe fn f324_mend(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: bool;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: *mut u8;
    _3 = _0;
    _2 = f366_is_sparse(_3, _1);
    if _2 {
        _5 = _0;
        _4 = f400_refill(_5, _1);
    }
    return ();
}

/// `std::collections::btree_map::node::take_own<u64, usize, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>>`
pub unsafe fn f325_take_own(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> T35_generated_5515cc7a453fbe40 {
    let mut _3: T35_generated_5515cc7a453fbe40;
    let mut _4: T35_generated_5515cc7a453fbe40;
    let mut _5: bool;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: T35_generated_5515cc7a453fbe40;
    let mut _9: *mut u8;
    let mut _10: T36_Option;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    _7 = _1;
    _6 = f88_len(_7);
    _5 = _6 == 0usize;
    if _5 {
        _9 = _0;
        _8 = f401_remove_seldom(_9, _2);
        return _8;
    }
    _12 = _1;
    _11 = f90_at(_12, _2);
    _13 = _11;
    _10 = f402_pop_last(_13);
    _4 = f385_unwrap_unchecked(_10);
    _14 = _0;
    _3 = f403_replace(_14, _2, _4);
    return _3;
}

/// `std::collections::btree_map::node::impl-Node-K-V-2::shrink<u64, usize, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>>`
#[inline]
pub unsafe fn f326_shrink(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: T5_Node;
    let mut _9: *mut u8;
    let mut _10: T82_Location;
    let mut _11: *mut u8;
    let mut _15: ();
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _5 = _0;
                    _4 = f91_len(_5);
                    _2 = _4 > 0usize;
                    if _2 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _7 = _0.wrapping_add(const { rt::pick(12, 16) });
                _6 = f88_len(_7);
                _3 = _6 == 0usize;
                if _3 {
                } else {
                    break 'b1;
                }
            }
            return false;
        }
    }
    _9 = _0.wrapping_add(const { rt::pick(12, 16) });
    _10 = T82_Location::v0();
    _8 = f371_swap_remove(_9, 0usize, _10);
    _11 = _0;
    _15 = f101_drop(_11);
    _11.cast::<T5_Node>().write(_8);
    _1 = true;
    return _1;
}

/// `global::extern-deallocate`
#[inline(always)]
pub unsafe fn f327_extern_deallocate(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> () {
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: ();
    _4 = S3_HEAP.get();
    _3 = _4;
    _5 = f405_deallocate(_3, _0, _1, _2);
    return ();
}

/// `core::slice::element<core::slot::Slot<usize>>`
#[inline]
pub unsafe fn f328_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: *mut u8;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T43_Slot>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _8 = _3.with_addr(_4);
    _2 = _8;
    return _2;
}

#[cfg(target_pointer_width = "32")]
pub use self::f286_size_of as f329_align_of;
#[cfg(target_pointer_width = "64")]
/// `core::mem::align_of<usize>`
#[inline]
pub unsafe fn f329_align_of() -> usize {
    let mut _0: usize;
    _0 = align_of::<usize>();
    return _0;
}

/// `std::collections::btree_map::search::has_pointer<usize>`
#[inline(always)]
pub unsafe fn f330_has_pointer() -> bool {
    let mut _0: bool;
    let mut _1: bool;
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    'b0: {
        'b1: {
            _3 = f406_size_of();
            _4 = f286_size_of();
            _1 = _3 == _4;
            if _1 {
            } else {
                break 'b1;
            }
            _5 = f407_size_of();
            _6 = f286_size_of();
            _2 = _5 > _6;
            if _2 {
            } else {
                break 'b1;
            }
            _0 = true;
            break 'b0;
        }
        _0 = false;
    }
    return _0;
}

/// `std::collections::btree_map::search::quarter<usize, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<usize, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>>>`
#[inline(always)]
pub unsafe fn f331_quarter(mut _0: T30_RefSlice, mut _1: usize, mut _2: usize, mut _3: T7_Block) -> usize {
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: T30_RefSlice;
    let mut _8: usize;
    let mut _9: T30_RefSlice;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: T30_RefSlice;
    let mut _13: usize;
    let mut _14: usize;
    let mut _15: *mut u8;
    let mut _17: usize;
    _17 = _0.f1;
    _15 = _0.f0;
    _7 = T30_RefSlice { f0: rt::non_null_field(_15), f1: _17 };
    _8 = rt::Int::add(_1, _2);
    _5 = f332_pick(_7, _1, _8, _3);
    _17 = _0.f1;
    _15 = _0.f0;
    _9 = T30_RefSlice { f0: rt::non_null_field(_15), f1: _17 };
    _11 = rt::Int::mul(2usize, _2);
    _10 = rt::Int::add(_1, _11);
    _6 = f332_pick(_9, _5, _10, _3);
    _17 = _0.f1;
    _15 = _0.f0;
    _12 = T30_RefSlice { f0: rt::non_null_field(_15), f1: _17 };
    _14 = rt::Int::mul(3usize, _2);
    _13 = rt::Int::add(_1, _14);
    _4 = f332_pick(_12, _6, _13, _3);
    return _4;
}

/// `std::collections::btree_map::search::pick<usize, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<usize, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>>>`
#[inline(always)]
pub unsafe fn f332_pick(mut _0: T30_RefSlice, mut _1: usize, mut _2: usize, mut _3: T7_Block) -> usize {
    let mut _4: usize;
    let mut _5: bool;
    let mut _6: T79_Ordering;
    let mut _7: T30_RefSlice;
    let mut _8: *mut u8;
    let mut _10: usize;
    _10 = _0.f1;
    _8 = _0.f0;
    _7 = T30_RefSlice { f0: rt::non_null_field(_8), f1: _10 };
    _6 = f275_probe(_7, _2, _3);
    _5 = f276_is_lt(_6);
    if _5 {
        _4 = _1;
    } else {
        _4 = _2;
    }
    return _4;
}

/// `std::collections::ord_key::impl-Sought-K-for-Query-Q::against<usize, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>>`
#[inline(always)]
pub unsafe fn f333_against(mut _0: T7_Block, mut _1: *mut u8) -> T79_Ordering {
    let mut _2: T79_Ordering;
    let mut _3: *mut u8;
    _3 = _0.f0;
    _2 = f408_against(_3, _1);
    return _2;
}

/// `core::cmp::impl-Ordering::is_gt`
#[inline]
pub unsafe fn f334_is_gt(mut _0: T79_Ordering) -> bool {
    let mut _1: bool;
    let mut _5: u32;
    _5 = rt::Enum::variant_of(&_0);
    match _5 as u32 {
        2 => {
            _1 = true;
        }
        _ => {
            _1 = false;
        }
    }
    return _1;
}

/// `core::cmp::impl-Ordering::is_eq`
#[inline]
pub unsafe fn f335_is_eq(mut _0: T79_Ordering) -> bool {
    let mut _1: bool;
    let mut _5: u32;
    _5 = rt::Enum::variant_of(&_0);
    match _5 as u32 {
        1 => {
            _1 = true;
        }
        _ => {
            _1 = false;
        }
    }
    return _1;
}

/// `std::collections::ord_key::impl-Sought-K-for-Key-K-O::against<usize, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<usize, impl core::cmp::scalars::impl-Ord-for-usize>>`
#[inline(always)]
pub unsafe fn f336_against(mut _0: T59_Key, mut _1: *mut u8) -> T79_Ordering {
    let mut _2: T79_Ordering;
    let mut _3: T10_Global;
    let mut _4: *mut u8;
    _3 = _0.f1;
    _4 = _0.f0;
    _2 = f409_compare(_3, _4, _1);
    return _2;
}

/// `std::collections::btree_map::search::narrow<usize, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<usize, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<usize, impl core::cmp::scalars::impl-Ord-for-usize>>>`
#[inline(always)]
pub unsafe fn f337_narrow(mut _0: T30_RefSlice, mut _1: T59_Key) -> T60_Result {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: T75_generated_5515cc7a453fbe40;
    let mut _6: usize;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: T30_RefSlice;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: usize;
    let mut _15: usize;
    let mut _16: T30_RefSlice;
    let mut _17: usize;
    let mut _18: T30_RefSlice;
    let mut _19: bool;
    let mut _20: T60_Result;
    let mut _21: bool;
    let mut _22: usize;
    let mut _23: T30_RefSlice;
    let mut _24: usize;
    let mut _25: usize;
    let mut _26: usize;
    let mut _27: usize;
    let mut _28: usize;
    let mut _29: T79_Ordering;
    let mut _30: T30_RefSlice;
    let mut _31: T60_Result;
    let mut _32: T60_Result;
    let mut _33: T60_Result;
    let mut _34: usize;
    let mut _35: *mut u8;
    let mut _37: usize;
    let mut _38: u32;
    _6 = f36_len(_0);
    _5 = T75_generated_5515cc7a453fbe40 { f0: 0usize, f1: _6 };
    _3 = _5.f0;
    _4 = _5.f1;
    'b0: {
        'b1: {
            _7 = 16usize <= _4;
            if _7 {
            } else {
                break 'b1;
            }
            _8 = _4 <= 64usize;
            if _8 {
            } else {
                break 'b1;
            }
            _37 = _0.f1;
            _35 = _0.f0;
            _11 = T30_RefSlice { f0: rt::non_null_field(_35), f1: _37 };
            _13 = rt::Int::add(_4, 3usize);
            _12 = rt::Int::div(_13, 4usize);
            _10 = f410_quarter(_11, 0usize, _12, _1);
            _14 = rt::Int::sub(_4, 16usize);
            _9 = f233_min(_10, _14);
            _3 = _9;
            _37 = _0.f1;
            _35 = _0.f0;
            _16 = T30_RefSlice { f0: rt::non_null_field(_35), f1: _37 };
            _15 = f410_quarter(_16, _3, 4usize, _1);
            _3 = _15;
            _37 = _0.f1;
            _35 = _0.f0;
            _18 = T30_RefSlice { f0: rt::non_null_field(_35), f1: _37 };
            _17 = f410_quarter(_18, _3, 1usize, _1);
            _3 = _17;
            break 'b0;
        }
        _19 = _4 == 0usize;
        if _19 {
            _20 = T60_Result::v1(0usize);
            return _20;
        } else {
            'b2: {
                'l3: loop {
                    _21 = _4 > 1usize;
                    if _21 {
                        _37 = _0.f1;
                        _35 = _0.f0;
                        _23 = T30_RefSlice { f0: rt::non_null_field(_35), f1: _37 };
                        _24 = _3;
                        _26 = _3;
                        _27 = rt::Int::div(_4, 2usize);
                        _25 = rt::Int::add(_26, _27);
                        _22 = f411_pick(_23, _24, _25, _1);
                        _3 = _22;
                        _28 = rt::Int::div(_4, 2usize);
                        _4 = rt::Int::sub(_4, _28);
                    } else {
                        break 'b2;
                    }
                }
            }
        }
    }
    _37 = _0.f1;
    _35 = _0.f0;
    _30 = T30_RefSlice { f0: rt::non_null_field(_35), f1: _37 };
    _29 = f279_probe(_30, _3, _1);
    _38 = rt::Enum::variant_of(&_29);
    match _38 as u32 {
        0 => {
            _31 = T60_Result::v1(_3);
            return _31;
        }
        1 => {
            _32 = T60_Result::v0(_3);
            return _32;
        }
        2 => {
            _34 = rt::Int::add(_3, 1usize);
            _33 = T60_Result::v1(_34);
            return _33;
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `std::collections::btree_map::search::scan<usize, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<usize, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<usize, impl core::cmp::scalars::impl-Ord-for-usize>>>`
#[inline(always)]
pub unsafe fn f338_scan(mut _0: T30_RefSlice, mut _1: T59_Key) -> T60_Result {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: T75_generated_5515cc7a453fbe40;
    let mut _8: T78_Result;
    let mut _9: T30_RefSlice;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: T60_Result;
    let mut _13: T75_generated_5515cc7a453fbe40;
    let mut _14: T75_generated_5515cc7a453fbe40;
    let mut _15: T78_Result;
    let mut _16: T30_RefSlice;
    let mut _17: usize;
    let mut _18: T60_Result;
    let mut _19: T75_generated_5515cc7a453fbe40;
    let mut _20: *mut u8;
    let mut _21: T30_RefSlice;
    let mut _22: T78_Result;
    let mut _23: usize;
    let mut _24: T60_Result;
    let mut _25: usize;
    let mut _26: T60_Result;
    let mut _27: *mut u8;
    let mut _29: usize;
    let mut _30: u32;
    _29 = _0.f1;
    _27 = _0.f0;
    _9 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _10 = f36_len(_0);
    _8 = f339_stride(_9, 0usize, _10, 15usize, _1);
    _30 = rt::Enum::variant_of(&_8);
    match _30 as u32 {
        0 => {
            _11 = rt::field::<_, usize>(&_8, 0, const { rt::pick(4, 8) });
            _12 = T60_Result::v0(_11);
            return _12;
        }
        1 => {
            _13 = rt::field::<_, T75_generated_5515cc7a453fbe40>(&_8, 1, const { rt::pick(4, 8) });
            _7 = _13;
        }
        _ => {
            rt::unreachable();
        }
    }
    _3 = _7.f0;
    _4 = _7.f1;
    _29 = _0.f1;
    _27 = _0.f0;
    _16 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _15 = f339_stride(_16, _3, _4, 3usize, _1);
    _30 = rt::Enum::variant_of(&_15);
    match _30 as u32 {
        0 => {
            _17 = rt::field::<_, usize>(&_15, 0, const { rt::pick(4, 8) });
            _18 = T60_Result::v0(_17);
            return _18;
        }
        1 => {
            _19 = rt::field::<_, T75_generated_5515cc7a453fbe40>(&_15, 1, const { rt::pick(4, 8) });
            _14 = _19;
        }
        _ => {
            rt::unreachable();
        }
    }
    _5 = _14.f0;
    _6 = _14.f1;
    {
        let mut storage = core::mem::MaybeUninit::<T78_Result>::uninit();
        _20 = (&raw mut storage).cast::<u8>();
        _29 = _0.f1;
        _27 = _0.f0;
        _21 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _22 = f339_stride(_21, _5, _6, 0usize, _1);
        _20.cast::<T78_Result>().write(_22);
        _30 = <T78_Result as rt::Enum>::variant(_20, true);
        match _30 as u32 {
            0 => {
                _23 = _20.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                _24 = T60_Result::v0(_23);
                return _24;
            }
            1 => {
                _25 = _20.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                _26 = T60_Result::v1(_25);
                return _26;
            }
            _ => {
                rt::unreachable();
            }
        }
    }
    rt::unreachable()
}

/// `std::collections::btree_map::search::stride<usize, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<usize, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<usize, impl core::cmp::scalars::impl-Ord-for-usize>>>`
#[inline(always)]
pub unsafe fn f339_stride(mut _0: T30_RefSlice, mut _1: usize, mut _2: usize, mut _3: usize, mut _4: T59_Key) -> T78_Result {
    let mut _5: T78_Result;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: T79_Ordering;
    let mut _10: T30_RefSlice;
    let mut _11: bool;
    let mut _12: bool;
    let mut _13: bool;
    let mut _14: T78_Result;
    let mut _15: T78_Result;
    let mut _16: T75_generated_5515cc7a453fbe40;
    let mut _17: T75_generated_5515cc7a453fbe40;
    let mut _18: *mut u8;
    let mut _20: usize;
    'b0: {
        'l1: loop {
            _7 = rt::Int::sub(_2, _1);
            _6 = _3 < _7;
            if _6 {
                _8 = rt::Int::add(_1, _3);
                _20 = _0.f1;
                _18 = _0.f0;
                _10 = T30_RefSlice { f0: rt::non_null_field(_18), f1: _20 };
                _9 = f279_probe(_10, _8, _4);
                _12 = f334_is_gt(_9);
                _11 = !_12;
                if _11 {
                    _13 = f335_is_eq(_9);
                    if _13 {
                        _14 = T78_Result::v0(_8);
                        return _14;
                    }
                    _16 = T75_generated_5515cc7a453fbe40 { f0: _1, f1: _8 };
                    _15 = T78_Result::v1(_16);
                    return _15;
                }
                _1 = rt::Int::add(_8, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    _17 = T75_generated_5515cc7a453fbe40 { f0: _1, f1: _2 };
    _5 = T78_Result::v1(_17);
    return _5;
}

/// `std::collections::btree_map::search::halve<usize, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<usize, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<usize, impl core::cmp::scalars::impl-Ord-for-usize>>>`
#[inline(always)]
pub unsafe fn f340_halve(mut _0: T30_RefSlice, mut _1: T59_Key) -> T60_Result {
    let mut _2: T60_Result;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: T75_generated_5515cc7a453fbe40;
    let mut _6: usize;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: T79_Ordering;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: T30_RefSlice;
    let mut _15: usize;
    let mut _16: bool;
    let mut _17: T60_Result;
    let mut _18: usize;
    let mut _19: bool;
    let mut _20: *mut u8;
    let mut _22: usize;
    _6 = f36_len(_0);
    _5 = T75_generated_5515cc7a453fbe40 { f0: 0usize, f1: _6 };
    _3 = _5.f0;
    _4 = _5.f1;
    'b0: {
        'l1: loop {
            _7 = _4 > 0usize;
            if _7 {
                _10 = _3;
                _12 = _4;
                _13 = rt::Int::div(_4, 2usize);
                _11 = rt::Int::sub(_12, _13);
                _8 = rt::Int::add(_10, _11);
                _22 = _0.f1;
                _20 = _0.f0;
                _14 = T30_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                _15 = rt::Int::sub(_8, 1usize);
                _9 = f279_probe(_14, _15, _1);
                _16 = f335_is_eq(_9);
                if _16 {
                    _18 = rt::Int::sub(_8, 1usize);
                    _17 = T60_Result::v0(_18);
                    return _17;
                }
                _19 = f334_is_gt(_9);
                if _19 {
                    _3 = _8;
                }
                _4 = rt::Int::div(_4, 2usize);
            } else {
                break 'b0;
            }
        }
    }
    _2 = T60_Result::v1(_3);
    return _2;
}

/// `std::collections::btree_map::node::room_after`
#[inline]
pub unsafe fn f341_room_after(mut _0: usize) -> usize {
    let mut _1: usize;
    let mut _2: bool;
    let mut _3: usize;
    _2 = _0 > 32usize;
    if _2 {
        _1 = rt::Int::add(63usize, 1usize);
    } else {
        _3 = rt::Int::div(32usize, 2usize);
        _1 = rt::Int::add(32usize, _3);
    }
    return _1;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::split_off<usize, demos_follower::Place>`
pub unsafe fn f342_split_off(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> T6_Row {
    let mut _3: T6_Row;
    let mut _4: *mut u8;
    let mut _5: T6_Row;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: ();
    {
        let mut storage = core::mem::MaybeUninit::<T6_Row>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _5 = f412_with_capacity(_2);
        _4.cast::<T6_Row>().write(_5);
        _8 = _4;
        _7 = _0;
        _9 = f413_move_tail(_7, _1, _8);
        _3 = _4.cast::<T6_Row>().read();
    }
    return _3;
}

/// `std::collections::btree_map::node::tail<std::collections::btree_map::node::Node<usize, demos_follower::Place>>`
/// `std::collections::btree_map::node::tail<std::collections::btree_map::node::Node<u64, usize>>`
pub unsafe fn f343_tail(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> T8_Vec {
    let mut _3: T8_Vec;
    let mut _4: *mut u8;
    let mut _5: bool;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: T8_Vec;
    let mut _9: T8_Vec;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: ();
    {
        let mut storage = core::mem::MaybeUninit::<T8_Vec>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _7 = _0;
        _6 = f88_len(_7);
        _5 = _6 <= _1;
        if _5 {
            _8 = f77_new();
            return _8;
        }
        _9 = f414_with_capacity(_2);
        _4.cast::<T8_Vec>().write(_9);
        _12 = _4;
        _11 = _0;
        _13 = f415_move_tail(_11, _1, _12);
        _3 = _4.cast::<T8_Vec>().read();
    }
    return _3;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::pop_last<usize, demos_follower::Place>`
#[inline]
pub unsafe fn f344_pop_last(mut _0: *mut u8) -> T51_Option {
    let mut _1: T51_Option;
    let mut _2: usize;
    let mut _3: T30_RefSlice;
    let mut _4: T30_RefSlice;
    let mut _5: bool;
    let mut _6: u16;
    let mut _7: T51_Option;
    let mut _8: u16;
    let mut _9: u16;
    let mut _10: u16;
    let mut _11: T47_generated_5515cc7a453fbe40;
    let mut _13: *mut u8;
    let mut _14: usize;
    let mut _15: usize;
    let mut _16: usize;
    let mut _17: u16;
    let mut _18: u16;
    let mut _19: u16;
    let mut _20: T50_generated_5515cc7a453fbe40;
    let mut _21: usize;
    let mut _22: usize;
    let mut _23: *mut u8;
    let mut _24: T33_Place;
    let mut _25: usize;
    let mut _26: *mut u8;
    let mut _27: *mut u8;
    let mut _29: usize;
    let mut _33: *mut u8;
    _6 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
    _5 = _6 == 0u16;
    if _5 {
        _7 = T51_Option::v0();
        return _7;
    }
    _8 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
    _9 = rt::Int::sub(_8, 1u16);
    _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().write(_9);
    _10 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
    _2 = _10 as usize;
    _17 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _14 = _17 as usize;
    _18 = _0.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _15 = _18 as usize;
    _19 = _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _16 = _19 as usize;
    _13 = _0;
    _11 = f161_slots_mut_by(_13, _14, _15, _16);
    _3 = _11.f0;
    _4 = _11.f1;
    _22 = _2;
    _29 = _3.f1;
    _27 = _3.f0;
    _29 = rt::Int::sub(_29, _22);
    _29 = rt::Int::sub(_29, 1usize);
    _33 = _27.cast::<T43_Slot>().wrapping_add(_22).cast::<u8>();
    _23 = _33;
    _21 = f162_take(_23);
    _25 = _2;
    _29 = _4.f1;
    _27 = _4.f0;
    _29 = rt::Int::sub(_29, _25);
    _29 = rt::Int::sub(_29, 1usize);
    _33 = _27.cast::<T44_Slot>().wrapping_add(_25).cast::<u8>();
    _26 = _33;
    _24 = f163_take(_26);
    _20 = T50_generated_5515cc7a453fbe40 { f0: _21, f1: _24 };
    _1 = T51_Option::v1(_20);
    return _1;
}

/// `core::option::unchecked::impl-Option-T::unwrap_unchecked<generated_5515cc7a453fbe40<usize, demos_follower::Place>>`
#[inline]
pub unsafe fn f345_unwrap_unchecked(mut _0: T51_Option) -> T50_generated_5515cc7a453fbe40 {
    let mut _1: T50_generated_5515cc7a453fbe40;
    let mut _2: T50_generated_5515cc7a453fbe40;
    let mut _3: T71_generated_7f443bcd057b90f4;
    let mut _7: u32;
    _7 = rt::Enum::variant_of(&_0);
    match _7 as u32 {
        1 => {
            _2 = rt::field::<_, T50_generated_5515cc7a453fbe40>(&_0, 1, 0);
            _1 = _2;
        }
        0 => {
            _3 = f416_unreachable_unchecked();
            rt::unreachable();
        }
        _ => {
            rt::unreachable();
        }
    }
    return _1;
}

/// `alloc::vec::editing::impl-Vec-T-A::insert::string-0`
pub static S1_string_0: rt::Static<[u8; 19]> = rt::Static::new(unsafe { *b"index out of bounds" });

/// `core::panicking::abort`
#[inline(never)]
pub unsafe fn f346_abort(mut _0: T89_RefStr, mut _1: T82_Location) -> T71_generated_7f443bcd057b90f4 {
    let mut _2: T71_generated_7f443bcd057b90f4;
    let mut _3: T89_RefStr;
    let mut _4: T30_RefSlice;
    let mut _5: T30_RefSlice;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T82_Location;
    let mut _11: T93_LocationText;
    let mut _12: *mut u8;
    let mut _14: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T93_LocationText>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T82_Location>::uninit();
            _9 = (&raw mut storage).cast::<u8>();
            _3 = _0;
            _10 = f417_aborting_caller(_1);
            _9.cast::<T82_Location>().write(_10);
            _8 = _9;
            _11 = f418_text(_8);
            _7.cast::<T93_LocationText>().write(_11);
            _6 = _7;
            _5 = f419_as_bytes(_6);
            _14 = _5.f1;
            _12 = _5.f0;
            _4 = T30_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _2 = f420_abort_at(_3, _4);
        }
    }
    return _2;
}

/// `alloc::vec::shifting::impl-Vec-T-A::insert_at<std::collections::btree_map::node::Node<usize, demos_follower::Place>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::shifting::impl-Vec-T-A::insert_at<std::collections::btree_map::node::Node<u64, usize>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f347_insert_at(mut _0: *mut u8, mut _1: usize, mut _2: T5_Node) -> () {
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: ();
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: usize;
    let mut _14: usize;
    let mut _15: ();
    let mut _16: ();
    let mut _17: usize;
    _4 = _0;
    _3 = _4;
    _7 = _0.wrapping_add(const { rt::pick(12, 24) });
    _8 = f421_make_room(_3, _7, 1usize);
    _5 = _3.wrapping_add(const { rt::pick(8, 16) }).cast::<usize>().read();
    _9 = rt::non_null(_3.cast::<*mut u8>().read());
    _6 = f118_slot(_9, _1);
    _10 = _6;
    _12 = rt::non_null(_3.cast::<*mut u8>().read());
    _13 = rt::Int::add(_1, 1usize);
    _11 = f118_slot(_12, _13);
    _14 = rt::Int::sub(_5, _1);
    _15 = f422_copy(_10, _11, _14);
    _6.cast::<T5_Node>().write(_2);
    _16 = ();
    _17 = rt::Int::add(_5, 1usize);
    _3.wrapping_add(const { rt::pick(8, 16) }).cast::<usize>().write(_17);
    return ();
}

/// `alloc::vec::buffer::least_capacity`
#[inline]
pub unsafe fn f348_least_capacity(mut _0: usize) -> usize {
    let mut _1: usize;
    let mut _2: bool;
    let mut _3: bool;
    _2 = _0 == 1usize;
    if _2 {
        _1 = 8usize;
    } else {
        _3 = _0 <= 1024usize;
        if _3 {
            _1 = 4usize;
        } else {
            _1 = 1usize;
        }
    }
    return _1;
}

/// `core::cmp::impl-usize::max`
#[inline]
pub unsafe fn f349_max(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize;
    _2 = Ord::max(_0, _1);
    return _2;
}

/// `alloc::vec::buffer::resize_or_abort<alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline(never)]
pub unsafe fn f350_resize_or_abort(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize, mut _4: usize, mut _5: usize) -> *mut u8 {
    let mut _6: *mut u8;
    let mut _7: T94_Result;
    let mut _8: *mut u8;
    let mut _9: T71_generated_7f443bcd057b90f4;
    let mut _13: u32;
    _7 = f423_resize(_0, _1, _2, _3, _4, _5);
    _13 = rt::Enum::variant_of(&_7);
    match _13 as u32 {
        0 => {
            _8 = rt::field::<_, *mut u8>(&_7, 0, const { rt::pick(4, 8) });
            _6 = _8;
        }
        1 => {
            _9 = f201_out_of_memory();
            rt::unreachable();
        }
        _ => {
            rt::unreachable();
        }
    }
    return _6;
}

/// `core::mem::size_of<generated_5515cc7a453fbe40<usize, demos_follower::Place>>`
#[inline]
pub unsafe fn f351_size_of() -> usize {
    let mut _0: usize;
    _0 = size_of::<T50_generated_5515cc7a453fbe40>();
    return _0;
}

/// `std::collections::btree_map::room::step_for`
#[inline]
pub unsafe fn f352_step_for(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize;
    let mut _3: bool;
    let mut _5: bool;
    let mut _6: bool;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: bool;
    let mut _11: bool;
    let mut _12: bool;
    let mut _14: bool;
    let mut _15: bool;
    let mut _17: bool;
    'b0: {
        'b1: {
            _3 = _0 == 1usize;
            if _3 {
            } else {
                break 'b1;
            }
            _5 = _1 > 1024usize;
            if _5 {
            } else {
                break 'b1;
            }
            _2 = 1usize;
            break 'b0;
        }
        'b2: {
            _6 = _0 <= 4usize;
            if _6 {
            } else {
                break 'b2;
            }
            _2 = 4usize;
            break 'b0;
        }
        'b3: {
            _7 = _0 <= 8usize;
            if _7 {
            } else {
                break 'b3;
            }
            _2 = 8usize;
            break 'b0;
        }
        'b4: {
            _8 = _0 <= 11usize;
            if _8 {
            } else {
                break 'b4;
            }
            _2 = 11usize;
            break 'b0;
        }
        'b5: {
            _9 = _0 <= 24usize;
            if _9 {
            } else {
                break 'b5;
            }
            _11 = _1 > 32usize;
            if _11 {
            } else {
                break 'b5;
            }
            _2 = 24usize;
            break 'b0;
        }
        'b6: {
            _12 = _0 <= 40usize;
            if _12 {
            } else {
                break 'b6;
            }
            _14 = _1 > 32usize;
            if _14 {
            } else {
                break 'b6;
            }
            _2 = 40usize;
            break 'b0;
        }
        'b7: {
            _15 = _0 <= 63usize;
            if _15 {
            } else {
                break 'b7;
            }
            _17 = _1 > 32usize;
            if _17 {
            } else {
                break 'b7;
            }
            _2 = rt::Int::add(63usize, 1usize);
            break 'b0;
        }
        'b8: {
            _2 = f424_rounded(_0, 16usize);
            break 'b0;
        }
    }
    return _2;
}

/// `std::collections::btree_map::block::impl-Block-K-V::try_new<usize, demos_follower::Place>`
#[inline]
pub unsafe fn f353_try_new(mut _0: usize) -> T91_generated_5515cc7a453fbe40 {
    let mut _1: T91_generated_5515cc7a453fbe40;
    let mut _2: usize;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: T91_generated_5515cc7a453fbe40;
    let mut _13: T7_Block;
    let mut _14: usize;
    let mut _15: usize;
    let mut _16: usize;
    let mut _17: usize;
    let mut _18: usize;
    let mut _19: usize;
    let mut _20: bool;
    let mut _21: usize;
    let mut _22: *mut u8;
    let mut _23: T91_generated_5515cc7a453fbe40;
    let mut _24: T7_Block;
    let mut _25: T7_Block;
    _5 = size_of::<T43_Slot>();
    _6 = size_of::<T44_Slot>();
    _9 = size_of::<usize>();
    _10 = size_of::<T33_Place>();
    _11 = align_of::<T33_Place>();
    _8 = f425_is_possible(_0, _9, _10, _11);
    _7 = !_8;
    if _7 {
        _13 = f102_empty();
        _12 = T91_generated_5515cc7a453fbe40 { f0: _13, f1: false };
        return _12;
    }
    _14 = size_of::<usize>();
    _15 = size_of::<T33_Place>();
    _16 = align_of::<T33_Place>();
    _2 = f225_block_size(_0, _14, _15, _16);
    _18 = align_of::<usize>();
    _19 = align_of::<T33_Place>();
    _17 = f119_alignment(_18, _19);
    _3 = f426_try_allocate_bytes(_2, _17);
    _22 = _3;
    _21 = _22.addr();
    _20 = _21 == 0usize;
    if _20 {
        _24 = f102_empty();
        _23 = T91_generated_5515cc7a453fbe40 { f0: _24, f1: false };
        return _23;
    }
    _4 = _3;
    _25 = T7_Block { f0: rt::non_null_field(_4) };
    _1 = T91_generated_5515cc7a453fbe40 { f0: _25, f1: true };
    return _1;
}

/// `std::collections::btree_map::room::capacity_for`
#[inline]
pub unsafe fn f354_capacity_for(mut _0: usize, mut _1: u16, mut _2: usize) -> usize {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: bool;
    let mut _6: bool;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: usize;
    _4 = _1 as usize;
    _5 = _0 <= _4;
    if _5 {
        'b0: {
            'b1: {
                'b2: {
                    'b3: {
                        'b4: {
                            'b5: {
                                _9 = rt::Int::add(_4, 1usize);
                                _11 = _0;
                                _10 = rt::Int::add(_11, 4usize);
                                _6 = _9 >= _10;
                                if _6 {
                                } else {
                                    break 'b5;
                                }
                                break 'b4;
                            }
                            _12 = _0;
                            _7 = _12 <= 11usize;
                            if _7 {
                            } else {
                                break 'b3;
                            }
                        }
                        break 'b2;
                    }
                    _8 = _4 > 63usize;
                    if _8 {
                    } else {
                        break 'b1;
                    }
                }
                _13 = _4;
                return _13;
            }
        }
        _0 = rt::Int::add(_4, 1usize);
    }
    _3 = f352_step_for(_0, _2);
    return _3;
}

/// `std::collections::btree_map::room::relocate<usize, demos_follower::Place>`
#[inline(always)]
pub unsafe fn f355_relocate(mut _0: *mut u8, mut _1: usize, mut _2: usize, mut _3: usize, mut _4: usize, mut _5: usize) -> bool {
    let mut _6: bool;
    let mut _7: *mut u8;
    let mut _8: bool;
    let mut _9: *mut u8;
    let mut _10: bool;
    let mut _11: *mut u8;
    let mut _12: ();
    let mut _13: bool;
    let mut _14: usize;
    let mut _15: T91_generated_5515cc7a453fbe40;
    let mut _16: T7_Block;
    let mut _17: bool;
    let mut _18: *mut u8;
    let mut _19: T7_Block;
    let mut _20: T7_Block;
    let mut _21: *mut u8;
    let mut _22: ();
    let mut _23: bool;
    let mut _24: T30_RefSlice;
    let mut _25: T30_RefSlice;
    let mut _26: T30_RefSlice;
    let mut _27: T30_RefSlice;
    let mut _28: T47_generated_5515cc7a453fbe40;
    let mut _29: *mut u8;
    let mut _30: T47_generated_5515cc7a453fbe40;
    let mut _31: *mut u8;
    let mut _33: T30_RefSlice;
    let mut _34: T30_RefSlice;
    let mut _35: ();
    let mut _37: T30_RefSlice;
    let mut _38: T30_RefSlice;
    let mut _39: ();
    let mut _40: ();
    let mut _41: T7_Block;
    let mut _42: *mut u8;
    let mut _44: usize;
    let mut _46: ();
    {
        let mut storage = core::mem::MaybeUninit::<T7_Block>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T7_Block>::uninit();
            _9 = (&raw mut storage).cast::<u8>();
            _10 = _4 == _2;
            if _10 {
                _11 = _0;
                _12 = f427_slide(_11, _1, _3, _2, _5);
                return true;
            }
            _14 = 65535u16 as usize;
            _13 = _4 > _14;
            if _13 {
                return false;
            }
            _15 = f353_try_new(_4);
            _16 = _15.f0;
            _7.cast::<T7_Block>().write(_16);
            _8 = _15.f1;
            _17 = !_8;
            if _17 {
                _42 = _7;
                _46 = f35_drop(_42);
                return false;
            }
            _18 = _0;
            _19 = _7.cast::<T7_Block>().read();
            _20 = f168_replace(_18, _19);
            _9.cast::<T7_Block>().write(_20);
            _21 = _0;
            _22 = f164_move_start(_21, 0usize, _3);
            _23 = _5 > 0usize;
            if _23 {
                _29 = _9;
                _28 = f169_slots_mut(_29, _1, _2);
                _24 = _28.f0;
                _25 = _28.f1;
                _31 = _0;
                _30 = f169_slots_mut(_31, _3, _4);
                _26 = _30.f0;
                _27 = _30.f1;
                _44 = _26.f1;
                _42 = _26.f0;
                _34 = T30_RefSlice { f0: rt::non_null_field(_42), f1: _44 };
                _44 = _24.f1;
                _42 = _24.f0;
                _33 = T30_RefSlice { f0: rt::non_null_field(_42), f1: _44 };
                _35 = f428_transfer(_33, 0usize, _34, 0usize, _5);
                _44 = _27.f1;
                _42 = _27.f0;
                _38 = T30_RefSlice { f0: rt::non_null_field(_42), f1: _44 };
                _44 = _25.f1;
                _42 = _25.f0;
                _37 = T30_RefSlice { f0: rt::non_null_field(_42), f1: _44 };
                _39 = f429_transfer(_37, 0usize, _38, 0usize, _5);
            }
            _41 = _9.cast::<T7_Block>().read();
            _40 = f172_free(_41, _1, _2);
            _6 = true;
        }
    }
    return _6;
}

/// `std::collections::btree_map::room::is_heavy<usize, demos_follower::Place>`
#[inline(always)]
pub unsafe fn f356_is_heavy() -> bool {
    let mut _0: bool;
    let mut _1: usize;
    _1 = f351_size_of();
    _0 = _1 > 128usize;
    return _0;
}

/// `std::collections::btree_map::shifting::lower<usize, demos_follower::Place>`
#[inline(always)]
pub unsafe fn f357_lower(mut _0: T30_RefSlice, mut _1: T30_RefSlice, mut _2: usize, mut _3: usize, mut _4: usize) -> () {
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: bool;
    let mut _12: T30_RefSlice;
    let mut _13: usize;
    let mut _14: ();
    let mut _16: T30_RefSlice;
    let mut _17: usize;
    let mut _18: ();
    let mut _19: *mut u8;
    let mut _21: usize;
    _5 = _2;
    'b0: {
        'l1: loop {
            _6 = _5 < _4;
            if _6 {
                _8 = _5;
                _10 = _3 <= _5;
                _9 = _10 as usize;
                _7 = rt::Int::add(_8, _9);
                _13 = _5;
                _21 = _0.f1;
                _19 = _0.f0;
                _12 = T30_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
                _14 = f363_carry(_12, _7, _13, false);
                _17 = _5;
                _21 = _1.f1;
                _19 = _1.f0;
                _16 = T30_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
                _18 = f364_carry(_16, _7, _17, false);
                _5 = rt::Int::add(_5, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `std::collections::btree_map::shifting::raise_chunks<usize>`
#[inline(never)]
pub unsafe fn f359_raise_chunks(mut _0: T30_RefSlice, mut _1: usize) -> () {
    let mut _2: usize;
    let mut _3: [T43_Slot; 16];
    let mut _4: T30_RefSlice;
    let mut _5: T30_RefSlice;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: [T43_Slot; 16];
    let mut _10: T30_RefSlice;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: bool;
    let mut _15: T30_RefSlice;
    let mut _16: ();
    let mut _18: T30_RefSlice;
    let mut _19: usize;
    let mut _20: [T43_Slot; 16];
    let mut _21: ();
    let mut _22: *mut u8;
    let mut _24: usize;
    _24 = _0.f1;
    _22 = _0.f0;
    _4 = T30_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _2 = f36_len(_4);
    _24 = _0.f1;
    _22 = _0.f0;
    _5 = T30_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _3 = f430_take(_5, _1);
    'b0: {
        'l1: loop {
            _7 = _2;
            _6 = _7 > 16usize;
            if _6 {
                _2 = rt::Int::sub(_2, 16usize);
                _12 = _2;
                _14 = _1 < _2;
                _13 = _14 as usize;
                _11 = rt::Int::sub(_12, _13);
                _24 = _0.f1;
                _22 = _0.f0;
                _10 = T30_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
                _8 = f430_take(_10, _11);
                _24 = _0.f1;
                _22 = _0.f0;
                _15 = T30_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
                _16 = f431_put(_15, _2, _8);
            } else {
                break 'b0;
            }
        }
    }
    _19 = rt::Int::add(_1, 1usize);
    _20 = _3;
    _24 = _0.f1;
    _22 = _0.f0;
    _18 = T30_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _21 = f431_put(_18, _19, _20);
    return ();
}

/// `std::collections::btree_map::shifting::raise_chunks<demos_follower::Place>`
#[inline(never)]
pub unsafe fn f360_raise_chunks(mut _0: T30_RefSlice, mut _1: usize) -> () {
    let mut _2: usize;
    let mut _3: [T44_Slot; 16];
    let mut _4: T30_RefSlice;
    let mut _5: T30_RefSlice;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: [T44_Slot; 16];
    let mut _10: T30_RefSlice;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: bool;
    let mut _15: T30_RefSlice;
    let mut _16: ();
    let mut _18: T30_RefSlice;
    let mut _19: usize;
    let mut _20: [T44_Slot; 16];
    let mut _21: ();
    let mut _22: *mut u8;
    let mut _24: usize;
    _24 = _0.f1;
    _22 = _0.f0;
    _4 = T30_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _2 = f36_len(_4);
    _24 = _0.f1;
    _22 = _0.f0;
    _5 = T30_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _3 = f433_take(_5, _1);
    'b0: {
        'l1: loop {
            _7 = _2;
            _6 = _7 > 16usize;
            if _6 {
                _2 = rt::Int::sub(_2, 16usize);
                _12 = _2;
                _14 = _1 < _2;
                _13 = _14 as usize;
                _11 = rt::Int::sub(_12, _13);
                _24 = _0.f1;
                _22 = _0.f0;
                _10 = T30_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
                _8 = f433_take(_10, _11);
                _24 = _0.f1;
                _22 = _0.f0;
                _15 = T30_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
                _16 = f434_put(_15, _2, _8);
            } else {
                break 'b0;
            }
        }
    }
    _19 = rt::Int::add(_1, 1usize);
    _20 = _3;
    _24 = _0.f1;
    _22 = _0.f0;
    _18 = T30_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _21 = f434_put(_18, _19, _20);
    return ();
}

/// `std::collections::btree_map::shifting::lower_chunks<usize>`
#[inline(never)]
pub unsafe fn f361_lower_chunks(mut _0: T30_RefSlice, mut _1: usize) -> () {
    let mut _2: usize;
    let mut _3: [T43_Slot; 16];
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: T30_RefSlice;
    let mut _8: T30_RefSlice;
    let mut _9: usize;
    let mut _10: bool;
    let mut _11: [T43_Slot; 16];
    let mut _13: T30_RefSlice;
    let mut _14: usize;
    let mut _15: usize;
    let mut _16: usize;
    let mut _17: bool;
    let mut _18: T30_RefSlice;
    let mut _19: ();
    let mut _20: T30_RefSlice;
    let mut _21: ();
    let mut _22: *mut u8;
    let mut _24: usize;
    _24 = _0.f1;
    _22 = _0.f0;
    _6 = T30_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _5 = f36_len(_6);
    _2 = rt::Int::sub(_5, 1usize);
    _9 = rt::Int::add(_1, 1usize);
    _24 = _0.f1;
    _22 = _0.f0;
    _8 = T30_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _3 = f430_take(_8, _9);
    _4 = rt::Int::rem(_2, 16usize);
    'b0: {
        'l1: loop {
            _10 = _4 < _2;
            if _10 {
                _15 = _4;
                _17 = _1 <= _4;
                _16 = _17 as usize;
                _14 = rt::Int::add(_15, _16);
                _24 = _0.f1;
                _22 = _0.f0;
                _13 = T30_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
                _11 = f430_take(_13, _14);
                _24 = _0.f1;
                _22 = _0.f0;
                _18 = T30_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
                _19 = f431_put(_18, _4, _11);
                _4 = rt::Int::add(_4, 16usize);
            } else {
                break 'b0;
            }
        }
    }
    _24 = _0.f1;
    _22 = _0.f0;
    _20 = T30_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _21 = f431_put(_20, _1, _3);
    return ();
}

/// `std::collections::btree_map::shifting::lower_chunks<demos_follower::Place>`
#[inline(never)]
pub unsafe fn f362_lower_chunks(mut _0: T30_RefSlice, mut _1: usize) -> () {
    let mut _2: usize;
    let mut _3: [T44_Slot; 16];
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: T30_RefSlice;
    let mut _8: T30_RefSlice;
    let mut _9: usize;
    let mut _10: bool;
    let mut _11: [T44_Slot; 16];
    let mut _13: T30_RefSlice;
    let mut _14: usize;
    let mut _15: usize;
    let mut _16: usize;
    let mut _17: bool;
    let mut _18: T30_RefSlice;
    let mut _19: ();
    let mut _20: T30_RefSlice;
    let mut _21: ();
    let mut _22: *mut u8;
    let mut _24: usize;
    _24 = _0.f1;
    _22 = _0.f0;
    _6 = T30_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _5 = f36_len(_6);
    _2 = rt::Int::sub(_5, 1usize);
    _9 = rt::Int::add(_1, 1usize);
    _24 = _0.f1;
    _22 = _0.f0;
    _8 = T30_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _3 = f433_take(_8, _9);
    _4 = rt::Int::rem(_2, 16usize);
    'b0: {
        'l1: loop {
            _10 = _4 < _2;
            if _10 {
                _15 = _4;
                _17 = _1 <= _4;
                _16 = _17 as usize;
                _14 = rt::Int::add(_15, _16);
                _24 = _0.f1;
                _22 = _0.f0;
                _13 = T30_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
                _11 = f433_take(_13, _14);
                _24 = _0.f1;
                _22 = _0.f0;
                _18 = T30_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
                _19 = f434_put(_18, _4, _11);
                _4 = rt::Int::add(_4, 16usize);
            } else {
                break 'b0;
            }
        }
    }
    _24 = _0.f1;
    _22 = _0.f0;
    _20 = T30_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _21 = f434_put(_20, _1, _3);
    return ();
}

/// `std::collections::btree_map::shifting::carry<usize>`
#[inline(always)]
pub unsafe fn f363_carry(mut _0: T30_RefSlice, mut _1: usize, mut _2: usize, mut _3: bool) -> () {
    let mut _4: T30_RefSlice;
    let mut _5: T30_RefSlice;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: [T43_Slot; 1];
    let mut _9: T30_RefSlice;
    let mut _10: T30_RefSlice;
    let mut _11: ();
    let mut _12: bool;
    let mut _13: T30_RefSlice;
    let mut _14: T30_RefSlice;
    let mut _15: T47_generated_5515cc7a453fbe40;
    let mut _16: T30_RefSlice;
    let mut _18: T30_RefSlice;
    let mut _19: T30_RefSlice;
    let mut _20: ();
    let mut _21: T47_generated_5515cc7a453fbe40;
    let mut _22: T30_RefSlice;
    let mut _24: T30_RefSlice;
    let mut _25: T30_RefSlice;
    let mut _26: ();
    let mut _27: *mut u8;
    let mut _29: usize;
    _7 = f286_size_of();
    _6 = _7 <= 64usize;
    if _6 {
        _29 = _0.f1;
        _27 = _0.f0;
        _9 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _8 = f435_take(_9, _1);
        _29 = _0.f1;
        _27 = _0.f0;
        _10 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _11 = f436_put(_10, _2, _8);
        return ();
    }
    _12 = _1 == _2;
    if _12 {
        return ();
    }
    if _3 {
        _29 = _0.f1;
        _27 = _0.f0;
        _16 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _15 = f266_split_at(_16, _2);
        _13 = _15.f0;
        _14 = _15.f1;
        _29 = _14.f1;
        _27 = _14.f0;
        _19 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _29 = _13.f1;
        _27 = _13.f0;
        _18 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _20 = f438_carry_across(_18, _1, _19, 0usize);
        return ();
    }
    _29 = _0.f1;
    _27 = _0.f0;
    _22 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _21 = f266_split_at(_22, _1);
    _4 = _21.f0;
    _5 = _21.f1;
    _29 = _4.f1;
    _27 = _4.f0;
    _25 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _29 = _5.f1;
    _27 = _5.f0;
    _24 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _26 = f438_carry_across(_24, 0usize, _25, _2);
    return ();
}

/// `std::collections::btree_map::shifting::carry<demos_follower::Place>`
#[inline(always)]
pub unsafe fn f364_carry(mut _0: T30_RefSlice, mut _1: usize, mut _2: usize, mut _3: bool) -> () {
    let mut _4: T30_RefSlice;
    let mut _5: T30_RefSlice;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: [T44_Slot; 1];
    let mut _9: T30_RefSlice;
    let mut _10: T30_RefSlice;
    let mut _11: ();
    let mut _12: bool;
    let mut _13: T30_RefSlice;
    let mut _14: T30_RefSlice;
    let mut _15: T47_generated_5515cc7a453fbe40;
    let mut _16: T30_RefSlice;
    let mut _18: T30_RefSlice;
    let mut _19: T30_RefSlice;
    let mut _20: ();
    let mut _21: T47_generated_5515cc7a453fbe40;
    let mut _22: T30_RefSlice;
    let mut _24: T30_RefSlice;
    let mut _25: T30_RefSlice;
    let mut _26: ();
    let mut _27: *mut u8;
    let mut _29: usize;
    _7 = f287_size_of();
    _6 = _7 <= 64usize;
    if _6 {
        _29 = _0.f1;
        _27 = _0.f0;
        _9 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _8 = f439_take(_9, _1);
        _29 = _0.f1;
        _27 = _0.f0;
        _10 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _11 = f440_put(_10, _2, _8);
        return ();
    }
    _12 = _1 == _2;
    if _12 {
        return ();
    }
    if _3 {
        _29 = _0.f1;
        _27 = _0.f0;
        _16 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _15 = f441_split_at_mut(_16, _2);
        _13 = _15.f0;
        _14 = _15.f1;
        _29 = _14.f1;
        _27 = _14.f0;
        _19 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _29 = _13.f1;
        _27 = _13.f0;
        _18 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _20 = f442_carry_across(_18, _1, _19, 0usize);
        return ();
    }
    _29 = _0.f1;
    _27 = _0.f0;
    _22 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _21 = f441_split_at_mut(_22, _1);
    _4 = _21.f0;
    _5 = _21.f1;
    _29 = _4.f1;
    _27 = _4.f0;
    _25 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _29 = _5.f1;
    _27 = _5.f0;
    _24 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _26 = f442_carry_across(_24, 0usize, _25, _2);
    return ();
}

/// `core::slice::checked_index_mut::string-0`
pub static S2_string_0: rt::Static<[u8; 19]> = rt::Static::new(unsafe { *b"index out of bounds" });

/// `core::slice::impl-MutSlice-a-T-3::index_mut<std::collections::btree_map::node::Node<usize, demos_follower::Place>>`
/// `core::slice::impl-MutSlice-a-T-3::index_mut<std::collections::btree_map::node::Node<u64, usize>>`
#[inline]
pub unsafe fn f365_index_mut(mut _0: T30_RefSlice, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    _3 = _0.f0;
    _4 = f443_element(_3, _1);
    _2 = _4;
    return _2;
}

/// `std::collections::btree_map::node::impl-Node-K-V-2::is_sparse<usize, demos_follower::Place, impl core::ops::impl-Drop-for-T<usize>, impl demos_follower::Place::impl-Drop>`
/// `std::collections::btree_map::node::impl-Node-K-V-2::is_sparse<u64, usize, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>>`
#[inline]
pub unsafe fn f366_is_sparse(mut _0: *mut u8, mut _1: usize) -> bool {
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    'b0: {
        'b1: {
            _6 = _0.wrapping_add(const { rt::pick(12, 16) });
            _5 = f88_len(_6);
            _3 = _1 < _5;
            if _3 {
            } else {
                break 'b1;
            }
            _10 = _0.wrapping_add(const { rt::pick(12, 16) });
            _9 = f90_at(_10, _1);
            _8 = _9;
            _7 = f91_len(_8);
            _4 = _7 < 15usize;
            if _4 {
            } else {
                break 'b1;
            }
            _2 = true;
            break 'b0;
        }
        _2 = false;
    }
    return _2;
}

/// `std::collections::btree_map::node::impl-Node-K-V-2::refill<usize, demos_follower::Place, impl core::ops::impl-Drop-for-T<usize>, impl demos_follower::Place::impl-Drop>`
#[inline(never)]
pub unsafe fn f367_refill(mut _0: *mut u8, mut _1: usize) -> usize {
    let mut _2: usize;
    let mut _3: bool;
    let mut _4: usize;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: bool;
    let mut _9: usize;
    let mut _10: bool;
    let mut _11: *mut u8;
    let mut _12: ();
    _8 = _1 == 0usize;
    if _8 {
        _7 = 1usize;
    } else {
        _7 = rt::Int::sub(_1, 1usize);
    }
    _9 = rt::Int::sub(63usize, 15usize);
    _6 = _0;
    _3 = f237_split_child(_6, _7, _9, 32usize);
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _10 = _1 == 0usize;
                    if _10 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                if _3 {
                } else {
                    break 'b1;
                }
            }
            _4 = _1;
            break 'b0;
        }
        _4 = rt::Int::sub(_1, 1usize);
    }
    _11 = _0;
    _12 = f444_merge_children(_11, _4);
    _2 = _4;
    return _2;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::remove_seldom<usize, demos_follower::Place>`
#[inline(never)]
pub unsafe fn f368_remove_seldom(mut _0: *mut u8, mut _1: usize) -> T50_generated_5515cc7a453fbe40 {
    let mut _2: T50_generated_5515cc7a453fbe40;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = f207_remove(_3, _1);
    return _2;
}

/// `std::collections::btree_map::node::impl-Node-K-V-2::pop_last<usize, demos_follower::Place, impl core::ops::impl-Drop-for-T<usize>, impl demos_follower::Place::impl-Drop>`
pub unsafe fn f369_pop_last(mut _0: *mut u8) -> T51_Option {
    let mut _1: T51_Option;
    let mut _2: usize;
    let mut _3: T50_generated_5515cc7a453fbe40;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: T51_Option;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T51_Option;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: T50_generated_5515cc7a453fbe40;
    let mut _15: T51_Option;
    let mut _16: bool;
    let mut _17: *mut u8;
    let mut _18: ();
    let mut _22: u32;
    _6 = _0.wrapping_add(const { rt::pick(12, 16) });
    _5 = f88_len(_6);
    _4 = _5 == 0usize;
    if _4 {
        _8 = _0;
        _7 = f344_pop_last(_8);
        return _7;
    }
    _9 = _0;
    _2 = f91_len(_9);
    _12 = _0.wrapping_add(const { rt::pick(12, 16) });
    _11 = f90_at(_12, _2);
    _13 = _11;
    _10 = f369_pop_last(_13);
    _22 = rt::Enum::variant_of(&_10);
    match _22 as u32 {
        1 => {
            _14 = rt::field::<_, T50_generated_5515cc7a453fbe40>(&_10, 1, 0);
            _3 = _14;
        }
        0 => {
            _15 = T51_Option::v0();
            return _15;
        }
        _ => {
            rt::unreachable();
        }
    }
    _16 = _2 > 0usize;
    if _16 {
        _17 = _0;
        _18 = f300_mend(_17, _2);
    }
    _1 = T51_Option::v1(_3);
    return _1;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::replace<usize, demos_follower::Place>`
#[inline]
pub unsafe fn f370_replace(mut _0: *mut u8, mut _1: usize, mut _2: T50_generated_5515cc7a453fbe40) -> T50_generated_5515cc7a453fbe40 {
    let mut _3: T50_generated_5515cc7a453fbe40;
    let mut _4: usize;
    let mut _5: T33_Place;
    let mut _6: T30_RefSlice;
    let mut _7: T30_RefSlice;
    let mut _8: T47_generated_5515cc7a453fbe40;
    let mut _10: *mut u8;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: u16;
    let mut _15: u16;
    let mut _16: u16;
    let mut _17: usize;
    let mut _18: *mut u8;
    let mut _19: usize;
    let mut _20: *mut u8;
    let mut _21: T33_Place;
    let mut _22: *mut u8;
    let mut _23: usize;
    let mut _24: *mut u8;
    let mut _25: *mut u8;
    let mut _27: usize;
    let mut _31: *mut u8;
    _4 = _2.f0;
    _5 = _2.f1;
    _14 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _11 = _14 as usize;
    _15 = _0.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _12 = _15 as usize;
    _16 = _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _13 = _16 as usize;
    _10 = _0;
    _8 = f161_slots_mut_by(_10, _11, _12, _13);
    _6 = _8.f0;
    _7 = _8.f1;
    _19 = _1;
    _27 = _6.f1;
    _25 = _6.f0;
    _27 = rt::Int::sub(_27, _19);
    _27 = rt::Int::sub(_27, 1usize);
    _31 = _25.cast::<T43_Slot>().wrapping_add(_19).cast::<u8>();
    _20 = _31;
    _18 = f93_get(_20);
    _17 = f152_replace(_18, _4);
    _23 = _1;
    _27 = _7.f1;
    _25 = _7.f0;
    _27 = rt::Int::sub(_27, _23);
    _27 = rt::Int::sub(_27, 1usize);
    _31 = _25.cast::<T44_Slot>().wrapping_add(_23).cast::<u8>();
    _24 = _31;
    _22 = f93_get(_24);
    _21 = f144_replace(_22, _5);
    _3 = T50_generated_5515cc7a453fbe40 { f0: _17, f1: _21 };
    return _3;
}

/// `alloc::vec::editing::impl-Vec-T-A::swap_remove<std::collections::btree_map::node::Node<usize, demos_follower::Place>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::editing::impl-Vec-T-A::swap_remove<std::collections::btree_map::node::Node<u64, usize>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f371_swap_remove(mut _0: *mut u8, mut _1: usize, mut _2: T82_Location) -> T5_Node {
    let mut _3: T5_Node;
    let mut _4: usize;
    let mut _5: T5_Node;
    let mut _6: *mut u8;
    let mut _7: bool;
    let mut _8: T89_RefStr;
    let mut _9: *mut u8;
    let mut _10: T30_RefSlice;
    let mut _11: T71_generated_7f443bcd057b90f4;
    let mut _12: *mut u8;
    let mut _13: bool;
    let mut _14: usize;
    let mut _15: T5_Node;
    let mut _16: *mut u8;
    let mut _19: usize;
    _6 = _0;
    _4 = f88_len(_6);
    _7 = _4 <= _1;
    if _7 {
        _9 = S4_string_0.get();
        _19 = 19usize;
        _10 = T30_RefSlice { f0: rt::non_null_field(_9), f1: _19 };
        _8 = T89_RefStr { f0: _10 };
        _11 = f346_abort(_8, _2);
        rt::unreachable();
    }
    _12 = _0;
    _5 = f445_remove_last(_12);
    _14 = rt::Int::sub(_4, 1usize);
    _13 = _1 == _14;
    if _13 {
        _15 = _5;
        return _15;
    }
    _16 = _0;
    _3 = f446_replace(_16, _1, _5);
    return _3;
}

/// `core::slice::element<core::slot::Slot<u64>>`
#[inline]
pub unsafe fn f372_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: *mut u8;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T52_Slot>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _8 = _3.with_addr(_4);
    _2 = _8;
    return _2;
}

/// `std::collections::ord_key::impl-Sought-K-for-Key-K-O::against<u64, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<u64, impl core::cmp::scalars::impl-Ord-for-u64>>`
#[inline(always)]
pub unsafe fn f373_against(mut _0: T59_Key, mut _1: *mut u8) -> T79_Ordering {
    let mut _2: T79_Ordering;
    let mut _3: T10_Global;
    let mut _4: *mut u8;
    _3 = _0.f1;
    _4 = _0.f0;
    _2 = f447_compare(_3, _4, _1);
    return _2;
}

/// `std::collections::btree_map::search::is_like_number<u64>`
#[inline(always)]
pub unsafe fn f374_is_like_number() -> bool {
    let mut _0: bool;
    let mut _1: bool;
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: bool;
    'b0: {
        'b1: {
            _4 = f312_size_of();
            _1 = _4 <= 8usize;
            if _1 {
            } else {
                break 'b1;
            }
            _5 = f312_size_of();
            _6 = f448_align_of();
            _2 = _5 == _6;
            if _2 {
            } else {
                break 'b1;
            }
            _7 = f449_has_pointer();
            _3 = !_7;
            if _3 {
            } else {
                break 'b1;
            }
            _0 = true;
            break 'b0;
        }
        _0 = false;
    }
    return _0;
}

/// `std::collections::btree_map::search::narrow<u64, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<u64, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<u64, impl core::cmp::scalars::impl-Ord-for-u64>>>`
#[inline(always)]
pub unsafe fn f375_narrow(mut _0: T30_RefSlice, mut _1: T59_Key) -> T60_Result {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: T75_generated_5515cc7a453fbe40;
    let mut _6: usize;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: T30_RefSlice;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: usize;
    let mut _15: usize;
    let mut _16: T30_RefSlice;
    let mut _17: usize;
    let mut _18: T30_RefSlice;
    let mut _19: bool;
    let mut _20: T60_Result;
    let mut _21: bool;
    let mut _22: usize;
    let mut _23: T30_RefSlice;
    let mut _24: usize;
    let mut _25: usize;
    let mut _26: usize;
    let mut _27: usize;
    let mut _28: usize;
    let mut _29: T79_Ordering;
    let mut _30: T30_RefSlice;
    let mut _31: T60_Result;
    let mut _32: T60_Result;
    let mut _33: T60_Result;
    let mut _34: usize;
    let mut _35: *mut u8;
    let mut _37: usize;
    let mut _38: u32;
    _6 = f36_len(_0);
    _5 = T75_generated_5515cc7a453fbe40 { f0: 0usize, f1: _6 };
    _3 = _5.f0;
    _4 = _5.f1;
    'b0: {
        'b1: {
            _7 = 16usize <= _4;
            if _7 {
            } else {
                break 'b1;
            }
            _8 = _4 <= 64usize;
            if _8 {
            } else {
                break 'b1;
            }
            _37 = _0.f1;
            _35 = _0.f0;
            _11 = T30_RefSlice { f0: rt::non_null_field(_35), f1: _37 };
            _13 = rt::Int::add(_4, 3usize);
            _12 = rt::Int::div(_13, 4usize);
            _10 = f450_quarter(_11, 0usize, _12, _1);
            _14 = rt::Int::sub(_4, 16usize);
            _9 = f233_min(_10, _14);
            _3 = _9;
            _37 = _0.f1;
            _35 = _0.f0;
            _16 = T30_RefSlice { f0: rt::non_null_field(_35), f1: _37 };
            _15 = f450_quarter(_16, _3, 4usize, _1);
            _3 = _15;
            _37 = _0.f1;
            _35 = _0.f0;
            _18 = T30_RefSlice { f0: rt::non_null_field(_35), f1: _37 };
            _17 = f450_quarter(_18, _3, 1usize, _1);
            _3 = _17;
            break 'b0;
        }
        _19 = _4 == 0usize;
        if _19 {
            _20 = T60_Result::v1(0usize);
            return _20;
        } else {
            'b2: {
                'l3: loop {
                    _21 = _4 > 1usize;
                    if _21 {
                        _37 = _0.f1;
                        _35 = _0.f0;
                        _23 = T30_RefSlice { f0: rt::non_null_field(_35), f1: _37 };
                        _24 = _3;
                        _26 = _3;
                        _27 = rt::Int::div(_4, 2usize);
                        _25 = rt::Int::add(_26, _27);
                        _22 = f451_pick(_23, _24, _25, _1);
                        _3 = _22;
                        _28 = rt::Int::div(_4, 2usize);
                        _4 = rt::Int::sub(_4, _28);
                    } else {
                        break 'b2;
                    }
                }
            }
        }
    }
    _37 = _0.f1;
    _35 = _0.f0;
    _30 = T30_RefSlice { f0: rt::non_null_field(_35), f1: _37 };
    _29 = f306_probe(_30, _3, _1);
    _38 = rt::Enum::variant_of(&_29);
    match _38 as u32 {
        0 => {
            _31 = T60_Result::v1(_3);
            return _31;
        }
        1 => {
            _32 = T60_Result::v0(_3);
            return _32;
        }
        2 => {
            _34 = rt::Int::add(_3, 1usize);
            _33 = T60_Result::v1(_34);
            return _33;
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `std::collections::btree_map::search::is_like_text<u64>`
#[inline(always)]
pub unsafe fn f376_is_like_text() -> bool {
    let mut _0: bool;
    let mut _1: bool;
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: usize;
    'b0: {
        'b1: {
            _4 = f312_size_of();
            _1 = 8usize < _4;
            if _1 {
            } else {
                break 'b1;
            }
            _5 = f312_size_of();
            _2 = _5 <= 24usize;
            if _2 {
            } else {
                break 'b1;
            }
            _3 = f449_has_pointer();
            if _3 {
            } else {
                break 'b1;
            }
            _0 = true;
            break 'b0;
        }
        _0 = false;
    }
    return _0;
}

/// `std::collections::btree_map::search::is_spread<u64>`
#[inline(always)]
pub unsafe fn f377_is_spread(mut _0: usize) -> bool {
    let mut _1: bool;
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: usize;
    'b0: {
        'b1: {
            _2 = _0 > 131072usize;
            if _2 {
            } else {
                break 'b1;
            }
            'b2: {
                'b3: {
                    _5 = f312_size_of();
                    _3 = _5 > 8usize;
                    if _3 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _4 = f449_has_pointer();
                if _4 {
                } else {
                    break 'b1;
                }
            }
            _1 = true;
            break 'b0;
        }
        _1 = false;
    }
    return _1;
}

/// `std::collections::btree_map::search::scan<u64, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<u64, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<u64, impl core::cmp::scalars::impl-Ord-for-u64>>>`
#[inline(always)]
pub unsafe fn f378_scan(mut _0: T30_RefSlice, mut _1: T59_Key) -> T60_Result {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: T75_generated_5515cc7a453fbe40;
    let mut _8: T78_Result;
    let mut _9: T30_RefSlice;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: T60_Result;
    let mut _13: T75_generated_5515cc7a453fbe40;
    let mut _14: T75_generated_5515cc7a453fbe40;
    let mut _15: T78_Result;
    let mut _16: T30_RefSlice;
    let mut _17: usize;
    let mut _18: T60_Result;
    let mut _19: T75_generated_5515cc7a453fbe40;
    let mut _20: *mut u8;
    let mut _21: T30_RefSlice;
    let mut _22: T78_Result;
    let mut _23: usize;
    let mut _24: T60_Result;
    let mut _25: usize;
    let mut _26: T60_Result;
    let mut _27: *mut u8;
    let mut _29: usize;
    let mut _30: u32;
    _29 = _0.f1;
    _27 = _0.f0;
    _9 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _10 = f36_len(_0);
    _8 = f380_stride(_9, 0usize, _10, 15usize, _1);
    _30 = rt::Enum::variant_of(&_8);
    match _30 as u32 {
        0 => {
            _11 = rt::field::<_, usize>(&_8, 0, const { rt::pick(4, 8) });
            _12 = T60_Result::v0(_11);
            return _12;
        }
        1 => {
            _13 = rt::field::<_, T75_generated_5515cc7a453fbe40>(&_8, 1, const { rt::pick(4, 8) });
            _7 = _13;
        }
        _ => {
            rt::unreachable();
        }
    }
    _3 = _7.f0;
    _4 = _7.f1;
    _29 = _0.f1;
    _27 = _0.f0;
    _16 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _15 = f380_stride(_16, _3, _4, 3usize, _1);
    _30 = rt::Enum::variant_of(&_15);
    match _30 as u32 {
        0 => {
            _17 = rt::field::<_, usize>(&_15, 0, const { rt::pick(4, 8) });
            _18 = T60_Result::v0(_17);
            return _18;
        }
        1 => {
            _19 = rt::field::<_, T75_generated_5515cc7a453fbe40>(&_15, 1, const { rt::pick(4, 8) });
            _14 = _19;
        }
        _ => {
            rt::unreachable();
        }
    }
    _5 = _14.f0;
    _6 = _14.f1;
    {
        let mut storage = core::mem::MaybeUninit::<T78_Result>::uninit();
        _20 = (&raw mut storage).cast::<u8>();
        _29 = _0.f1;
        _27 = _0.f0;
        _21 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _22 = f380_stride(_21, _5, _6, 0usize, _1);
        _20.cast::<T78_Result>().write(_22);
        _30 = <T78_Result as rt::Enum>::variant(_20, true);
        match _30 as u32 {
            0 => {
                _23 = _20.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                _24 = T60_Result::v0(_23);
                return _24;
            }
            1 => {
                _25 = _20.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                _26 = T60_Result::v1(_25);
                return _26;
            }
            _ => {
                rt::unreachable();
            }
        }
    }
    rt::unreachable()
}

/// `std::collections::btree_map::search::is_plain<u64>`
#[inline(always)]
pub unsafe fn f379_is_plain() -> bool {
    let mut _0: bool;
    let mut _1: bool;
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: bool;
    'b0: {
        'b1: {
            _3 = f312_size_of();
            _1 = _3 <= 24usize;
            if _1 {
            } else {
                break 'b1;
            }
            _4 = f449_has_pointer();
            _2 = !_4;
            if _2 {
            } else {
                break 'b1;
            }
            _0 = true;
            break 'b0;
        }
        _0 = false;
    }
    return _0;
}

/// `std::collections::btree_map::search::stride<u64, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<u64, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<u64, impl core::cmp::scalars::impl-Ord-for-u64>>>`
#[inline(always)]
pub unsafe fn f380_stride(mut _0: T30_RefSlice, mut _1: usize, mut _2: usize, mut _3: usize, mut _4: T59_Key) -> T78_Result {
    let mut _5: T78_Result;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: T79_Ordering;
    let mut _10: T30_RefSlice;
    let mut _11: bool;
    let mut _12: bool;
    let mut _13: bool;
    let mut _14: T78_Result;
    let mut _15: T78_Result;
    let mut _16: T75_generated_5515cc7a453fbe40;
    let mut _17: T75_generated_5515cc7a453fbe40;
    let mut _18: *mut u8;
    let mut _20: usize;
    'b0: {
        'l1: loop {
            _7 = rt::Int::sub(_2, _1);
            _6 = _3 < _7;
            if _6 {
                _8 = rt::Int::add(_1, _3);
                _20 = _0.f1;
                _18 = _0.f0;
                _10 = T30_RefSlice { f0: rt::non_null_field(_18), f1: _20 };
                _9 = f306_probe(_10, _8, _4);
                _12 = f334_is_gt(_9);
                _11 = !_12;
                if _11 {
                    _13 = f335_is_eq(_9);
                    if _13 {
                        _14 = T78_Result::v0(_8);
                        return _14;
                    }
                    _16 = T75_generated_5515cc7a453fbe40 { f0: _1, f1: _8 };
                    _15 = T78_Result::v1(_16);
                    return _15;
                }
                _1 = rt::Int::add(_8, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    _17 = T75_generated_5515cc7a453fbe40 { f0: _1, f1: _2 };
    _5 = T78_Result::v1(_17);
    return _5;
}

/// `std::collections::btree_map::search::halve<u64, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<u64, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<u64, impl core::cmp::scalars::impl-Ord-for-u64>>>`
#[inline(always)]
pub unsafe fn f381_halve(mut _0: T30_RefSlice, mut _1: T59_Key) -> T60_Result {
    let mut _2: T60_Result;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: T75_generated_5515cc7a453fbe40;
    let mut _6: usize;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: T79_Ordering;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: T30_RefSlice;
    let mut _15: usize;
    let mut _16: bool;
    let mut _17: T60_Result;
    let mut _18: usize;
    let mut _19: bool;
    let mut _20: *mut u8;
    let mut _22: usize;
    _6 = f36_len(_0);
    _5 = T75_generated_5515cc7a453fbe40 { f0: 0usize, f1: _6 };
    _3 = _5.f0;
    _4 = _5.f1;
    'b0: {
        'l1: loop {
            _7 = _4 > 0usize;
            if _7 {
                _10 = _3;
                _12 = _4;
                _13 = rt::Int::div(_4, 2usize);
                _11 = rt::Int::sub(_12, _13);
                _8 = rt::Int::add(_10, _11);
                _22 = _0.f1;
                _20 = _0.f0;
                _14 = T30_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                _15 = rt::Int::sub(_8, 1usize);
                _9 = f306_probe(_14, _15, _1);
                _16 = f335_is_eq(_9);
                if _16 {
                    _18 = rt::Int::sub(_8, 1usize);
                    _17 = T60_Result::v0(_18);
                    return _17;
                }
                _19 = f334_is_gt(_9);
                if _19 {
                    _3 = _8;
                }
                _4 = rt::Int::div(_4, 2usize);
            } else {
                break 'b0;
            }
        }
    }
    _2 = T60_Result::v1(_3);
    return _2;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::split_off<u64, usize>`
pub unsafe fn f382_split_off(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> T6_Row {
    let mut _3: T6_Row;
    let mut _4: *mut u8;
    let mut _5: T6_Row;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: ();
    {
        let mut storage = core::mem::MaybeUninit::<T6_Row>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _5 = f452_with_capacity(_2);
        _4.cast::<T6_Row>().write(_5);
        _8 = _4;
        _7 = _0;
        _9 = f453_move_tail(_7, _1, _8);
        _3 = _4.cast::<T6_Row>().read();
    }
    return _3;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::pop_last<u64, usize>`
#[inline]
pub unsafe fn f384_pop_last(mut _0: *mut u8) -> T36_Option {
    let mut _1: T36_Option;
    let mut _2: usize;
    let mut _3: T30_RefSlice;
    let mut _4: T30_RefSlice;
    let mut _5: bool;
    let mut _6: u16;
    let mut _7: T36_Option;
    let mut _8: u16;
    let mut _9: u16;
    let mut _10: u16;
    let mut _11: T47_generated_5515cc7a453fbe40;
    let mut _13: *mut u8;
    let mut _14: usize;
    let mut _15: usize;
    let mut _16: usize;
    let mut _17: u16;
    let mut _18: u16;
    let mut _19: u16;
    let mut _20: T35_generated_5515cc7a453fbe40;
    let mut _21: u64;
    let mut _22: usize;
    let mut _23: *mut u8;
    let mut _24: usize;
    let mut _25: usize;
    let mut _26: *mut u8;
    let mut _27: *mut u8;
    let mut _29: usize;
    let mut _33: *mut u8;
    _6 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
    _5 = _6 == 0u16;
    if _5 {
        _7 = T36_Option::v0();
        return _7;
    }
    _8 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
    _9 = rt::Int::sub(_8, 1u16);
    _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().write(_9);
    _10 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
    _2 = _10 as usize;
    _17 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _14 = _17 as usize;
    _18 = _0.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _15 = _18 as usize;
    _19 = _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _16 = _19 as usize;
    _13 = _0;
    _11 = f177_slots_mut_by(_13, _14, _15, _16);
    _3 = _11.f0;
    _4 = _11.f1;
    _22 = _2;
    _29 = _3.f1;
    _27 = _3.f0;
    _29 = rt::Int::sub(_29, _22);
    _29 = rt::Int::sub(_29, 1usize);
    _33 = _27.cast::<T52_Slot>().wrapping_add(_22).cast::<u8>();
    _23 = _33;
    _21 = f178_take(_23);
    _25 = _2;
    _29 = _4.f1;
    _27 = _4.f0;
    _29 = rt::Int::sub(_29, _25);
    _29 = rt::Int::sub(_29, 1usize);
    _33 = _27.cast::<T43_Slot>().wrapping_add(_25).cast::<u8>();
    _26 = _33;
    _24 = f162_take(_26);
    _20 = T35_generated_5515cc7a453fbe40 { f0: _21, f1: _24 };
    _1 = T36_Option::v1(_20);
    return _1;
}

/// `core::option::unchecked::impl-Option-T::unwrap_unchecked<generated_5515cc7a453fbe40<u64, usize>>`
#[inline]
pub unsafe fn f385_unwrap_unchecked(mut _0: T36_Option) -> T35_generated_5515cc7a453fbe40 {
    let mut _1: T35_generated_5515cc7a453fbe40;
    let mut _2: T35_generated_5515cc7a453fbe40;
    let mut _3: T71_generated_7f443bcd057b90f4;
    let mut _7: u32;
    _7 = rt::Enum::variant_of(&_0);
    match _7 as u32 {
        1 => {
            _2 = rt::field::<_, T35_generated_5515cc7a453fbe40>(&_0, 1, const { rt::pick_layout(4, 8, 8) });
            _1 = _2;
        }
        0 => {
            _3 = f416_unreachable_unchecked();
            rt::unreachable();
        }
        _ => {
            rt::unreachable();
        }
    }
    return _1;
}

#[cfg(target_pointer_width = "32")]
pub use self::f287_size_of as f387_size_of;
#[cfg(target_pointer_width = "64")]
/// `core::mem::size_of<generated_5515cc7a453fbe40<u64, usize>>`
#[inline]
pub unsafe fn f387_size_of() -> usize {
    let mut _0: usize;
    _0 = size_of::<T35_generated_5515cc7a453fbe40>();
    return _0;
}

/// `std::collections::btree_map::block::impl-Block-K-V::try_new<u64, usize>`
#[inline]
pub unsafe fn f388_try_new(mut _0: usize) -> T91_generated_5515cc7a453fbe40 {
    let mut _1: T91_generated_5515cc7a453fbe40;
    let mut _2: usize;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: T91_generated_5515cc7a453fbe40;
    let mut _13: T7_Block;
    let mut _14: usize;
    let mut _15: usize;
    let mut _16: usize;
    let mut _17: usize;
    let mut _18: usize;
    let mut _19: usize;
    let mut _20: bool;
    let mut _21: usize;
    let mut _22: *mut u8;
    let mut _23: T91_generated_5515cc7a453fbe40;
    let mut _24: T7_Block;
    let mut _25: T7_Block;
    _5 = size_of::<T52_Slot>();
    _6 = size_of::<T43_Slot>();
    _9 = size_of::<u64>();
    _10 = size_of::<usize>();
    _11 = align_of::<usize>();
    _8 = f425_is_possible(_0, _9, _10, _11);
    _7 = !_8;
    if _7 {
        _13 = f102_empty();
        _12 = T91_generated_5515cc7a453fbe40 { f0: _13, f1: false };
        return _12;
    }
    _14 = size_of::<u64>();
    _15 = size_of::<usize>();
    _16 = align_of::<usize>();
    _2 = f225_block_size(_0, _14, _15, _16);
    _18 = align_of::<u64>();
    _19 = align_of::<usize>();
    _17 = f119_alignment(_18, _19);
    _3 = f426_try_allocate_bytes(_2, _17);
    _22 = _3;
    _21 = _22.addr();
    _20 = _21 == 0usize;
    if _20 {
        _24 = f102_empty();
        _23 = T91_generated_5515cc7a453fbe40 { f0: _24, f1: false };
        return _23;
    }
    _4 = _3;
    _25 = T7_Block { f0: rt::non_null_field(_4) };
    _1 = T91_generated_5515cc7a453fbe40 { f0: _25, f1: true };
    return _1;
}

/// `std::collections::btree_map::room::relocate<u64, usize>`
#[inline(always)]
pub unsafe fn f389_relocate(mut _0: *mut u8, mut _1: usize, mut _2: usize, mut _3: usize, mut _4: usize, mut _5: usize) -> bool {
    let mut _6: bool;
    let mut _7: *mut u8;
    let mut _8: bool;
    let mut _9: *mut u8;
    let mut _10: bool;
    let mut _11: *mut u8;
    let mut _12: ();
    let mut _13: bool;
    let mut _14: usize;
    let mut _15: T91_generated_5515cc7a453fbe40;
    let mut _16: T7_Block;
    let mut _17: bool;
    let mut _18: *mut u8;
    let mut _19: T7_Block;
    let mut _20: T7_Block;
    let mut _21: *mut u8;
    let mut _22: ();
    let mut _23: bool;
    let mut _24: T30_RefSlice;
    let mut _25: T30_RefSlice;
    let mut _26: T30_RefSlice;
    let mut _27: T30_RefSlice;
    let mut _28: T47_generated_5515cc7a453fbe40;
    let mut _29: *mut u8;
    let mut _30: T47_generated_5515cc7a453fbe40;
    let mut _31: *mut u8;
    let mut _33: T30_RefSlice;
    let mut _34: T30_RefSlice;
    let mut _35: ();
    let mut _37: T30_RefSlice;
    let mut _38: T30_RefSlice;
    let mut _39: ();
    let mut _40: ();
    let mut _41: T7_Block;
    let mut _42: *mut u8;
    let mut _44: usize;
    let mut _46: ();
    {
        let mut storage = core::mem::MaybeUninit::<T7_Block>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T7_Block>::uninit();
            _9 = (&raw mut storage).cast::<u8>();
            _10 = _4 == _2;
            if _10 {
                _11 = _0;
                _12 = f458_slide(_11, _1, _3, _2, _5);
                return true;
            }
            _14 = 65535u16 as usize;
            _13 = _4 > _14;
            if _13 {
                return false;
            }
            _15 = f388_try_new(_4);
            _16 = _15.f0;
            _7.cast::<T7_Block>().write(_16);
            _8 = _15.f1;
            _17 = !_8;
            if _17 {
                _42 = _7;
                _46 = f35_drop(_42);
                return false;
            }
            _18 = _0;
            _19 = _7.cast::<T7_Block>().read();
            _20 = f168_replace(_18, _19);
            _9.cast::<T7_Block>().write(_20);
            _21 = _0;
            _22 = f179_move_start(_21, 0usize, _3);
            _23 = _5 > 0usize;
            if _23 {
                _29 = _9;
                _28 = f183_slots_mut(_29, _1, _2);
                _24 = _28.f0;
                _25 = _28.f1;
                _31 = _0;
                _30 = f183_slots_mut(_31, _3, _4);
                _26 = _30.f0;
                _27 = _30.f1;
                _44 = _26.f1;
                _42 = _26.f0;
                _34 = T30_RefSlice { f0: rt::non_null_field(_42), f1: _44 };
                _44 = _24.f1;
                _42 = _24.f0;
                _33 = T30_RefSlice { f0: rt::non_null_field(_42), f1: _44 };
                _35 = f459_transfer(_33, 0usize, _34, 0usize, _5);
                _44 = _27.f1;
                _42 = _27.f0;
                _38 = T30_RefSlice { f0: rt::non_null_field(_42), f1: _44 };
                _44 = _25.f1;
                _42 = _25.f0;
                _37 = T30_RefSlice { f0: rt::non_null_field(_42), f1: _44 };
                _39 = f428_transfer(_37, 0usize, _38, 0usize, _5);
            }
            _41 = _9.cast::<T7_Block>().read();
            _40 = f185_free(_41, _1, _2);
            _6 = true;
        }
    }
    return _6;
}

/// `std::collections::btree_map::room::is_heavy<u64, usize>`
#[inline(always)]
pub unsafe fn f390_is_heavy() -> bool {
    let mut _0: bool;
    let mut _1: usize;
    _1 = f387_size_of();
    _0 = _1 > 128usize;
    return _0;
}

/// `std::collections::btree_map::shifting::lower<u64, usize>`
#[inline(always)]
pub unsafe fn f391_lower(mut _0: T30_RefSlice, mut _1: T30_RefSlice, mut _2: usize, mut _3: usize, mut _4: usize) -> () {
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: bool;
    let mut _12: T30_RefSlice;
    let mut _13: usize;
    let mut _14: ();
    let mut _16: T30_RefSlice;
    let mut _17: usize;
    let mut _18: ();
    let mut _19: *mut u8;
    let mut _21: usize;
    _5 = _2;
    'b0: {
        'l1: loop {
            _6 = _5 < _4;
            if _6 {
                _8 = _5;
                _10 = _3 <= _5;
                _9 = _10 as usize;
                _7 = rt::Int::add(_8, _9);
                _13 = _5;
                _21 = _0.f1;
                _19 = _0.f0;
                _12 = T30_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
                _14 = f397_carry(_12, _7, _13, false);
                _17 = _5;
                _21 = _1.f1;
                _19 = _1.f0;
                _16 = T30_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
                _18 = f363_carry(_16, _7, _17, false);
                _5 = rt::Int::add(_5, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `std::collections::btree_map::shifting::raise_chunks<u64>`
#[inline(never)]
pub unsafe fn f393_raise_chunks(mut _0: T30_RefSlice, mut _1: usize) -> () {
    let mut _2: usize;
    let mut _3: [T52_Slot; 16];
    let mut _4: T30_RefSlice;
    let mut _5: T30_RefSlice;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: [T52_Slot; 16];
    let mut _10: T30_RefSlice;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: bool;
    let mut _15: T30_RefSlice;
    let mut _16: ();
    let mut _18: T30_RefSlice;
    let mut _19: usize;
    let mut _20: [T52_Slot; 16];
    let mut _21: ();
    let mut _22: *mut u8;
    let mut _24: usize;
    _24 = _0.f1;
    _22 = _0.f0;
    _4 = T30_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _2 = f36_len(_4);
    _24 = _0.f1;
    _22 = _0.f0;
    _5 = T30_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _3 = f460_take(_5, _1);
    'b0: {
        'l1: loop {
            _7 = _2;
            _6 = _7 > 16usize;
            if _6 {
                _2 = rt::Int::sub(_2, 16usize);
                _12 = _2;
                _14 = _1 < _2;
                _13 = _14 as usize;
                _11 = rt::Int::sub(_12, _13);
                _24 = _0.f1;
                _22 = _0.f0;
                _10 = T30_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
                _8 = f460_take(_10, _11);
                _24 = _0.f1;
                _22 = _0.f0;
                _15 = T30_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
                _16 = f461_put(_15, _2, _8);
            } else {
                break 'b0;
            }
        }
    }
    _19 = rt::Int::add(_1, 1usize);
    _20 = _3;
    _24 = _0.f1;
    _22 = _0.f0;
    _18 = T30_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _21 = f461_put(_18, _19, _20);
    return ();
}

/// `std::collections::btree_map::search::probe<u64, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<u64, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>>>`
#[inline(always)]
pub unsafe fn f394_probe(mut _0: T30_RefSlice, mut _1: usize, mut _2: T7_Block) -> T79_Ordering {
    let mut _3: T79_Ordering;
    let mut _4: T7_Block;
    let mut _5: *mut u8;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _9: usize;
    let mut _13: *mut u8;
    _4 = _2;
    _6 = _1;
    _9 = _0.f1;
    _7 = _0.f0;
    _9 = rt::Int::sub(_9, _6);
    _9 = rt::Int::sub(_9, 1usize);
    _13 = _7.cast::<u64>().wrapping_add(_6).cast::<u8>();
    _5 = _13;
    _3 = f462_against(_4, _5);
    return _3;
}

/// `std::collections::btree_map::search::search<u64, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<u64, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>>>`
#[inline(always)]
pub unsafe fn f395_search(mut _0: T30_RefSlice, mut _1: usize, mut _2: T7_Block) -> T60_Result {
    let mut _3: T60_Result;
    let mut _4: bool;
    let mut _5: T60_Result;
    let mut _6: T30_RefSlice;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: bool;
    let mut _10: usize;
    let mut _11: T60_Result;
    let mut _12: T30_RefSlice;
    let mut _13: bool;
    let mut _14: bool;
    let mut _15: bool;
    let mut _16: usize;
    let mut _17: T79_Ordering;
    let mut _18: T30_RefSlice;
    let mut _19: *mut u8;
    let mut _20: T30_RefSlice;
    let mut _21: T78_Result;
    let mut _22: usize;
    let mut _23: T60_Result;
    let mut _24: usize;
    let mut _25: T60_Result;
    let mut _26: T30_RefSlice;
    let mut _27: *mut u8;
    let mut _29: usize;
    let mut _30: u32;
    _4 = f374_is_like_number();
    if _4 {
        _29 = _0.f1;
        _27 = _0.f0;
        _6 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _5 = f463_narrow(_6, _2);
        return _5;
    }
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _7 = f376_is_like_text();
                    if _7 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _10 = f36_len(_0);
                _8 = _10 >= 16usize;
                if _8 {
                } else {
                    break 'b1;
                }
                _9 = f377_is_spread(_1);
                if _9 {
                } else {
                    break 'b1;
                }
            }
            _29 = _0.f1;
            _27 = _0.f0;
            _12 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
            _11 = f464_scan(_12, _2);
            return _11;
        }
    }
    'b4: {
        'b5: {
            _13 = f379_is_plain();
            if _13 {
            } else {
                break 'b5;
            }
            _16 = f36_len(_0);
            _14 = _16 >= 16usize;
            if _14 {
            } else {
                break 'b5;
            }
            _29 = _0.f1;
            _27 = _0.f0;
            _18 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
            _17 = f394_probe(_18, 3usize, _2);
            _15 = f276_is_lt(_17);
            if _15 {
            } else {
                break 'b5;
            }
            {
                let mut storage = core::mem::MaybeUninit::<T78_Result>::uninit();
                _19 = (&raw mut storage).cast::<u8>();
                _29 = _0.f1;
                _27 = _0.f0;
                _20 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
                _21 = f465_stride(_20, 0usize, 3usize, 0usize, _2);
                _19.cast::<T78_Result>().write(_21);
                _30 = <T78_Result as rt::Enum>::variant(_19, true);
                match _30 as u32 {
                    0 => {
                        _22 = _19.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                        _23 = T60_Result::v0(_22);
                        return _23;
                    }
                    1 => {
                        _24 = _19.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                        _25 = T60_Result::v1(_24);
                        return _25;
                    }
                    _ => {
                        rt::unreachable();
                    }
                }
            }
        }
    }
    _29 = _0.f1;
    _27 = _0.f0;
    _26 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _3 = f466_halve(_26, _2);
    return _3;
}

/// `std::collections::btree_map::shifting::lower_chunks<u64>`
#[inline(never)]
pub unsafe fn f396_lower_chunks(mut _0: T30_RefSlice, mut _1: usize) -> () {
    let mut _2: usize;
    let mut _3: [T52_Slot; 16];
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: T30_RefSlice;
    let mut _8: T30_RefSlice;
    let mut _9: usize;
    let mut _10: bool;
    let mut _11: [T52_Slot; 16];
    let mut _13: T30_RefSlice;
    let mut _14: usize;
    let mut _15: usize;
    let mut _16: usize;
    let mut _17: bool;
    let mut _18: T30_RefSlice;
    let mut _19: ();
    let mut _20: T30_RefSlice;
    let mut _21: ();
    let mut _22: *mut u8;
    let mut _24: usize;
    _24 = _0.f1;
    _22 = _0.f0;
    _6 = T30_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _5 = f36_len(_6);
    _2 = rt::Int::sub(_5, 1usize);
    _9 = rt::Int::add(_1, 1usize);
    _24 = _0.f1;
    _22 = _0.f0;
    _8 = T30_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _3 = f460_take(_8, _9);
    _4 = rt::Int::rem(_2, 16usize);
    'b0: {
        'l1: loop {
            _10 = _4 < _2;
            if _10 {
                _15 = _4;
                _17 = _1 <= _4;
                _16 = _17 as usize;
                _14 = rt::Int::add(_15, _16);
                _24 = _0.f1;
                _22 = _0.f0;
                _13 = T30_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
                _11 = f460_take(_13, _14);
                _24 = _0.f1;
                _22 = _0.f0;
                _18 = T30_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
                _19 = f461_put(_18, _4, _11);
                _4 = rt::Int::add(_4, 16usize);
            } else {
                break 'b0;
            }
        }
    }
    _24 = _0.f1;
    _22 = _0.f0;
    _20 = T30_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _21 = f461_put(_20, _1, _3);
    return ();
}

/// `std::collections::btree_map::shifting::carry<u64>`
#[inline(always)]
pub unsafe fn f397_carry(mut _0: T30_RefSlice, mut _1: usize, mut _2: usize, mut _3: bool) -> () {
    let mut _4: T30_RefSlice;
    let mut _5: T30_RefSlice;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: [T52_Slot; 1];
    let mut _9: T30_RefSlice;
    let mut _10: T30_RefSlice;
    let mut _11: ();
    let mut _12: bool;
    let mut _13: T30_RefSlice;
    let mut _14: T30_RefSlice;
    let mut _15: T47_generated_5515cc7a453fbe40;
    let mut _16: T30_RefSlice;
    let mut _18: T30_RefSlice;
    let mut _19: T30_RefSlice;
    let mut _20: ();
    let mut _21: T47_generated_5515cc7a453fbe40;
    let mut _22: T30_RefSlice;
    let mut _24: T30_RefSlice;
    let mut _25: T30_RefSlice;
    let mut _26: ();
    let mut _27: *mut u8;
    let mut _29: usize;
    _7 = f312_size_of();
    _6 = _7 <= 64usize;
    if _6 {
        _29 = _0.f1;
        _27 = _0.f0;
        _9 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _8 = f467_take(_9, _1);
        _29 = _0.f1;
        _27 = _0.f0;
        _10 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _11 = f468_put(_10, _2, _8);
        return ();
    }
    _12 = _1 == _2;
    if _12 {
        return ();
    }
    if _3 {
        _29 = _0.f1;
        _27 = _0.f0;
        _16 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _15 = f303_split_at(_16, _2);
        _13 = _15.f0;
        _14 = _15.f1;
        _29 = _14.f1;
        _27 = _14.f0;
        _19 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _29 = _13.f1;
        _27 = _13.f0;
        _18 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _20 = f470_carry_across(_18, _1, _19, 0usize);
        return ();
    }
    _29 = _0.f1;
    _27 = _0.f0;
    _22 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _21 = f303_split_at(_22, _1);
    _4 = _21.f0;
    _5 = _21.f1;
    _29 = _4.f1;
    _27 = _4.f0;
    _25 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _29 = _5.f1;
    _27 = _5.f0;
    _24 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _26 = f470_carry_across(_24, 0usize, _25, _2);
    return ();
}

/// `std::collections::btree_map::node::impl-Node-K-V-2::refill<u64, usize, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>>`
#[inline(never)]
pub unsafe fn f400_refill(mut _0: *mut u8, mut _1: usize) -> usize {
    let mut _2: usize;
    let mut _3: bool;
    let mut _4: usize;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: bool;
    let mut _9: usize;
    let mut _10: bool;
    let mut _11: *mut u8;
    let mut _12: ();
    _8 = _1 == 0usize;
    if _8 {
        _7 = 1usize;
    } else {
        _7 = rt::Int::sub(_1, 1usize);
    }
    _9 = rt::Int::sub(63usize, 15usize);
    _6 = _0;
    _3 = f253_split_child(_6, _7, _9, 32usize);
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _10 = _1 == 0usize;
                    if _10 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                if _3 {
                } else {
                    break 'b1;
                }
            }
            _4 = _1;
            break 'b0;
        }
        _4 = rt::Int::sub(_1, 1usize);
    }
    _11 = _0;
    _12 = f472_merge_children(_11, _4);
    _2 = _4;
    return _2;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::remove_seldom<u64, usize>`
#[inline(never)]
pub unsafe fn f401_remove_seldom(mut _0: *mut u8, mut _1: usize) -> T35_generated_5515cc7a453fbe40 {
    let mut _2: T35_generated_5515cc7a453fbe40;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = f219_remove(_3, _1);
    return _2;
}

/// `std::collections::btree_map::node::impl-Node-K-V-2::pop_last<u64, usize, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>>`
pub unsafe fn f402_pop_last(mut _0: *mut u8) -> T36_Option {
    let mut _1: T36_Option;
    let mut _2: usize;
    let mut _3: T35_generated_5515cc7a453fbe40;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: T36_Option;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T36_Option;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: T35_generated_5515cc7a453fbe40;
    let mut _15: T36_Option;
    let mut _16: bool;
    let mut _17: *mut u8;
    let mut _18: ();
    let mut _22: u32;
    _6 = _0.wrapping_add(const { rt::pick(12, 16) });
    _5 = f88_len(_6);
    _4 = _5 == 0usize;
    if _4 {
        _8 = _0;
        _7 = f384_pop_last(_8);
        return _7;
    }
    _9 = _0;
    _2 = f91_len(_9);
    _12 = _0.wrapping_add(const { rt::pick(12, 16) });
    _11 = f90_at(_12, _2);
    _13 = _11;
    _10 = f402_pop_last(_13);
    _22 = rt::Enum::variant_of(&_10);
    match _22 as u32 {
        1 => {
            _14 = rt::field::<_, T35_generated_5515cc7a453fbe40>(&_10, 1, const { rt::pick_layout(4, 8, 8) });
            _3 = _14;
        }
        0 => {
            _15 = T36_Option::v0();
            return _15;
        }
        _ => {
            rt::unreachable();
        }
    }
    _16 = _2 > 0usize;
    if _16 {
        _17 = _0;
        _18 = f324_mend(_17, _2);
    }
    _1 = T36_Option::v1(_3);
    return _1;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::replace<u64, usize>`
#[inline]
pub unsafe fn f403_replace(mut _0: *mut u8, mut _1: usize, mut _2: T35_generated_5515cc7a453fbe40) -> T35_generated_5515cc7a453fbe40 {
    let mut _3: T35_generated_5515cc7a453fbe40;
    let mut _4: u64;
    let mut _5: usize;
    let mut _6: T30_RefSlice;
    let mut _7: T30_RefSlice;
    let mut _8: T47_generated_5515cc7a453fbe40;
    let mut _10: *mut u8;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: u16;
    let mut _15: u16;
    let mut _16: u16;
    let mut _17: u64;
    let mut _18: *mut u8;
    let mut _19: usize;
    let mut _20: *mut u8;
    let mut _21: usize;
    let mut _22: *mut u8;
    let mut _23: usize;
    let mut _24: *mut u8;
    let mut _25: *mut u8;
    let mut _27: usize;
    let mut _31: *mut u8;
    _4 = _2.f0;
    _5 = _2.f1;
    _14 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _11 = _14 as usize;
    _15 = _0.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _12 = _15 as usize;
    _16 = _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _13 = _16 as usize;
    _10 = _0;
    _8 = f177_slots_mut_by(_10, _11, _12, _13);
    _6 = _8.f0;
    _7 = _8.f1;
    _19 = _1;
    _27 = _6.f1;
    _25 = _6.f0;
    _27 = rt::Int::sub(_27, _19);
    _27 = rt::Int::sub(_27, 1usize);
    _31 = _25.cast::<T52_Slot>().wrapping_add(_19).cast::<u8>();
    _20 = _31;
    _18 = f93_get(_20);
    _17 = f474_replace(_18, _4);
    _23 = _1;
    _27 = _7.f1;
    _25 = _7.f0;
    _27 = rt::Int::sub(_27, _23);
    _27 = rt::Int::sub(_27, 1usize);
    _31 = _25.cast::<T43_Slot>().wrapping_add(_23).cast::<u8>();
    _24 = _31;
    _22 = f93_get(_24);
    _21 = f152_replace(_22, _5);
    _3 = T35_generated_5515cc7a453fbe40 { f0: _17, f1: _21 };
    return _3;
}

/// `demos_follower::__default_allocator::HEAP`
pub static S3_HEAP: rt::Static<T10_Global> = rt::Static::new(unsafe { T10_Global {  } });

/// `heap::alloc::impl-Allocator-for-Heap::deallocate`
pub unsafe fn f405_deallocate(_: *mut u8, a: *mut u8, b: usize, c: usize) {
    rt::deallocate(a, b, c)
}

/// `core::mem::size_of<core::option::Option<usize>>`
#[inline]
pub unsafe fn f406_size_of() -> usize {
    let mut _0: usize;
    _0 = size_of::<T0_Option>();
    return _0;
}

#[cfg(target_pointer_width = "32")]
pub use self::f406_size_of as f407_size_of;
#[cfg(target_pointer_width = "64")]
/// `core::mem::size_of<core::option::Option<core::option::Option<usize>>>`
#[inline]
pub unsafe fn f407_size_of() -> usize {
    let mut _0: usize;
    _0 = size_of::<T100_Option>();
    return _0;
}

/// `std::collections::ord_key::against<usize, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>>`
#[inline]
pub unsafe fn f408_against(mut _0: *mut u8, mut _1: *mut u8) -> T79_Ordering {
    let mut _2: T79_Ordering;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    _3 = _0;
    _4 = f93_get(_1);
    _2 = f478_cmp_at(_3, _4);
    return _2;
}

/// `std::collections::ord_key::impl-Order-K-for-ByOrd::compare<usize, impl core::cmp::scalars::impl-Ord-for-usize>`
#[inline(always)]
pub unsafe fn f409_compare(mut _0: T10_Global, mut _1: *mut u8, mut _2: *mut u8) -> T79_Ordering {
    let mut _3: T79_Ordering;
    _3 = f479_cmp(_1, _2);
    return _3;
}

/// `std::collections::btree_map::search::quarter<usize, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<usize, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<usize, impl core::cmp::scalars::impl-Ord-for-usize>>>`
#[inline(always)]
pub unsafe fn f410_quarter(mut _0: T30_RefSlice, mut _1: usize, mut _2: usize, mut _3: T59_Key) -> usize {
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: T30_RefSlice;
    let mut _8: usize;
    let mut _9: T30_RefSlice;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: T30_RefSlice;
    let mut _13: usize;
    let mut _14: usize;
    let mut _15: *mut u8;
    let mut _17: usize;
    _17 = _0.f1;
    _15 = _0.f0;
    _7 = T30_RefSlice { f0: rt::non_null_field(_15), f1: _17 };
    _8 = rt::Int::add(_1, _2);
    _5 = f411_pick(_7, _1, _8, _3);
    _17 = _0.f1;
    _15 = _0.f0;
    _9 = T30_RefSlice { f0: rt::non_null_field(_15), f1: _17 };
    _11 = rt::Int::mul(2usize, _2);
    _10 = rt::Int::add(_1, _11);
    _6 = f411_pick(_9, _5, _10, _3);
    _17 = _0.f1;
    _15 = _0.f0;
    _12 = T30_RefSlice { f0: rt::non_null_field(_15), f1: _17 };
    _14 = rt::Int::mul(3usize, _2);
    _13 = rt::Int::add(_1, _14);
    _4 = f411_pick(_12, _6, _13, _3);
    return _4;
}

/// `std::collections::btree_map::search::pick<usize, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<usize, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<usize, impl core::cmp::scalars::impl-Ord-for-usize>>>`
#[inline(always)]
pub unsafe fn f411_pick(mut _0: T30_RefSlice, mut _1: usize, mut _2: usize, mut _3: T59_Key) -> usize {
    let mut _4: usize;
    let mut _5: bool;
    let mut _6: T79_Ordering;
    let mut _7: T30_RefSlice;
    let mut _8: *mut u8;
    let mut _10: usize;
    _10 = _0.f1;
    _8 = _0.f0;
    _7 = T30_RefSlice { f0: rt::non_null_field(_8), f1: _10 };
    _6 = f279_probe(_7, _2, _3);
    _5 = f276_is_lt(_6);
    if _5 {
        _4 = _1;
    } else {
        _4 = _2;
    }
    return _4;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::with_capacity<usize, demos_follower::Place>`
#[inline]
pub unsafe fn f412_with_capacity(mut _0: usize) -> T6_Row {
    let mut _1: T6_Row;
    let mut _2: u16;
    let mut _3: *mut u8;
    let mut _4: T7_Block;
    let mut _5: u16;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: T7_Block;
    {
        let mut storage = core::mem::MaybeUninit::<T7_Block>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        _2 = f480_checked(_0);
        _4 = f481_new(_0);
        _3.cast::<T7_Block>().write(_4);
        _7 = _3;
        _6 = f165_shortcut(_7, 0usize, _0);
        _5 = rt::exact!(_6, usize, u16);
        _8 = _3.cast::<T7_Block>().read();
        _1 = T6_Row { f0: _8, f1: 0u16, f2: 0u16, f3: _2, f4: _5 };
    }
    return _1;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::move_tail<usize, demos_follower::Place>`
#[inline(never)]
pub unsafe fn f413_move_tail(mut _0: *mut u8, mut _1: usize, mut _2: *mut u8) -> () {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: T30_RefSlice;
    let mut _6: T30_RefSlice;
    let mut _7: T30_RefSlice;
    let mut _8: T30_RefSlice;
    let mut _9: T75_generated_5515cc7a453fbe40;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: u16;
    let mut _14: u16;
    let mut _15: *mut u8;
    let mut _16: *mut u8;
    let mut _17: *mut u8;
    let mut _18: *mut u8;
    let mut _19: ();
    let mut _20: T47_generated_5515cc7a453fbe40;
    let mut _22: *mut u8;
    let mut _23: usize;
    let mut _24: usize;
    let mut _25: usize;
    let mut _26: u16;
    let mut _27: u16;
    let mut _28: u16;
    let mut _29: T47_generated_5515cc7a453fbe40;
    let mut _31: *mut u8;
    let mut _32: usize;
    let mut _33: usize;
    let mut _34: usize;
    let mut _35: u16;
    let mut _36: u16;
    let mut _37: u16;
    let mut _39: T30_RefSlice;
    let mut _40: T30_RefSlice;
    let mut _41: ();
    let mut _43: T30_RefSlice;
    let mut _44: T30_RefSlice;
    let mut _45: ();
    let mut _46: u16;
    let mut _47: u16;
    let mut _48: usize;
    let mut _49: *mut u8;
    let mut _51: usize;
    _13 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
    _11 = _13 as usize;
    _10 = rt::Int::sub(_11, _1);
    _14 = _2.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
    _12 = _14 as usize;
    _9 = T75_generated_5515cc7a453fbe40 { f0: _10, f1: _12 };
    _3 = _9.f0;
    _4 = _9.f1;
    _15 = _2;
    _16 = _2.wrapping_add(const { rt::pick(6, 10) });
    _17 = _2.wrapping_add(const { rt::pick(8, 12) });
    _18 = _2.wrapping_add(const { rt::pick(10, 14) });
    _19 = f482_reserve(_15, _16, _17, _18, _4, _3);
    _26 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _23 = _26 as usize;
    _27 = _0.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _24 = _27 as usize;
    _28 = _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _25 = _28 as usize;
    _22 = _0;
    _20 = f161_slots_mut_by(_22, _23, _24, _25);
    _5 = _20.f0;
    _6 = _20.f1;
    _35 = _2.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _32 = _35 as usize;
    _36 = _2.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _33 = _36 as usize;
    _37 = _2.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _34 = _37 as usize;
    _31 = _2;
    _29 = f161_slots_mut_by(_31, _32, _33, _34);
    _7 = _29.f0;
    _8 = _29.f1;
    _51 = _7.f1;
    _49 = _7.f0;
    _40 = T30_RefSlice { f0: rt::non_null_field(_49), f1: _51 };
    _51 = _5.f1;
    _49 = _5.f0;
    _39 = T30_RefSlice { f0: rt::non_null_field(_49), f1: _51 };
    _41 = f428_transfer(_39, _1, _40, _4, _3);
    _51 = _8.f1;
    _49 = _8.f0;
    _44 = T30_RefSlice { f0: rt::non_null_field(_49), f1: _51 };
    _51 = _6.f1;
    _49 = _6.f0;
    _43 = T30_RefSlice { f0: rt::non_null_field(_49), f1: _51 };
    _45 = f429_transfer(_43, _1, _44, _4, _3);
    _46 = rt::exact!(_1, usize, u16);
    _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().write(_46);
    _48 = rt::Int::add(_4, _3);
    _47 = rt::exact!(_48, usize, u16);
    _2.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().write(_47);
    return ();
}

/// `alloc::vec::impl-Vec-T::with_capacity<std::collections::btree_map::node::Node<usize, demos_follower::Place>>`
/// `alloc::vec::impl-Vec-T::with_capacity<std::collections::btree_map::node::Node<u64, usize>>`
#[inline]
pub unsafe fn f414_with_capacity(mut _0: usize) -> T8_Vec {
    let mut _1: T8_Vec;
    let mut _2: T9_Header;
    let mut _3: *mut u8;
    let mut _4: T10_Global;
    _3 = f483_allocate(_0);
    _2 = T9_Header { f0: rt::non_null_field(_3), f1: _0, f2: 0usize };
    _4 = T10_Global {  };
    _1 = T8_Vec { f0: _2, f1: _4 };
    return _1;
}

/// `alloc::vec::editing::impl-Vec-T-A::move_tail<std::collections::btree_map::node::Node<usize, demos_follower::Place>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::editing::impl-Vec-T-A::move_tail<std::collections::btree_map::node::Node<u64, usize>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f415_move_tail(mut _0: *mut u8, mut _1: usize, mut _2: *mut u8) -> () {
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: ();
    _5 = _2;
    _4 = _0;
    _6 = f484_move_tail_to(_4, _1, _5);
    return ();
}

/// `core::hint::unreachable_unchecked`
#[inline]
pub unsafe fn f416_unreachable_unchecked() -> T71_generated_7f443bcd057b90f4 {
    let mut _1: *mut u8;
    let mut _2: T71_generated_7f443bcd057b90f4;
    _1 = core::ptr::without_provenance_mut::<u8>(0usize);
    _2 = _1.cast::<T71_generated_7f443bcd057b90f4>().read();
    rt::unreachable();
}

/// `core::panicking::aborting_caller`
#[inline]
pub unsafe fn f417_aborting_caller(mut _0: T82_Location) -> T82_Location {
    let mut _1: T82_Location;
    _1 = _0;
    return _1;
}

/// `core::panicking::impl-Location::text`
pub unsafe fn f418_text(mut _0: *mut u8) -> T93_LocationText {
    let mut _1: T93_LocationText;
    let mut _2: *mut u8;
    let mut _3: usize;
    let mut _4: T101_generated_5515cc7a453fbe40;
    let mut _5: [u8; 277];
    let mut _6: [u8; 277];
    let mut _7: *mut u8;
    let mut _8: u64;
    let mut _9: *mut u8;
    let mut _10: T30_RefSlice;
    let mut _11: T30_RefSlice;
    let mut _12: [u8; 256];
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    let mut _15: T47_generated_5515cc7a453fbe40;
    let mut _16: T30_RefSlice;
    let mut _17: T47_generated_5515cc7a453fbe40;
    let mut _18: usize;
    let mut _19: usize;
    let mut _20: u8;
    let mut _21: usize;
    let mut _22: T30_RefSlice;
    let mut _23: *mut u8;
    let mut _24: *mut u8;
    let mut _25: usize;
    let mut _26: T30_RefSlice;
    let mut _27: usize;
    let mut _28: T30_RefSlice;
    let mut _29: *mut u8;
    let mut _30: *mut u8;
    let mut _31: usize;
    let mut _32: u64;
    let mut _33: u64;
    let mut _34: usize;
    let mut _35: T30_RefSlice;
    let mut _36: *mut u8;
    let mut _37: *mut u8;
    let mut _38: usize;
    let mut _39: u64;
    let mut _40: u64;
    let mut _41: [u8; 277];
    let mut _42: *mut u8;
    let mut _44: usize;
    let mut _45: u32;
    let mut _48: *mut u8;
    {
        let mut storage = core::mem::MaybeUninit::<[u8; 277]>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _5 = [0u8; 277];
        _4 = T101_generated_5515cc7a453fbe40 { f0: _5, f1: 0usize };
        _6 = _4.f0;
        _2.cast::<[u8; 277]>().write(_6);
        _3 = _4.f1;
        'b0: {
            'b1: {
                _45 = <T82_Location as rt::Enum>::variant(_0, true);
                match _45 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b1;
                    }
                }
                _7 = rt::non_null(_0.wrapping_add(const { rt::pick_layout(0, 4, 0) }).cast::<*mut u8>().read());
                _8 = _0.wrapping_add(const { rt::pick_layout(4, 8, 8) }).cast::<u64>().read();
                {
                    let mut storage = core::mem::MaybeUninit::<[u8; 256]>::uninit();
                    _9 = (&raw mut storage).cast::<u8>();
                    _12 = f485_bytes_of(_7);
                    _9.cast::<[u8; 256]>().write(_12);
                    _14 = _9;
                    _13 = _14;
                    _44 = 256usize;
                    _10 = T30_RefSlice { f0: rt::non_null_field(_13), f1: _44 };
                    _17 = f486_split_at(_10, 1usize);
                    _16 = _17.f1;
                    _19 = 0usize;
                    _48 = _9.wrapping_add(_19);
                    _20 = _48.read();
                    _18 = _20 as usize;
                    _15 = f486_split_at(_16, _18);
                    _11 = _15.f0;
                    _24 = _2;
                    _23 = _24;
                    _44 = 277usize;
                    _22 = T30_RefSlice { f0: rt::non_null_field(_23), f1: _44 };
                    _25 = _3;
                    _44 = _11.f1;
                    _42 = _11.f0;
                    _26 = T30_RefSlice { f0: rt::non_null_field(_42), f1: _44 };
                    _21 = f487_append(_22, _25, _26);
                    _3 = _21;
                    _30 = _2;
                    _29 = _30;
                    _44 = 277usize;
                    _28 = T30_RefSlice { f0: rt::non_null_field(_29), f1: _44 };
                    _31 = _3;
                    _33 = rt::Int::shr(_8, 32i32 as u64);
                    _32 = rt::Int::add(_33, 1u64);
                    _27 = f488_append_number(_28, _31, _32);
                    _3 = _27;
                    _37 = _2;
                    _36 = _37;
                    _44 = 277usize;
                    _35 = T30_RefSlice { f0: rt::non_null_field(_36), f1: _44 };
                    _38 = _3;
                    _40 = _8 & 4294967295u64;
                    _39 = rt::Int::add(_40, 1u64);
                    _34 = f488_append_number(_35, _38, _39);
                    _3 = _34;
                }
                break 'b0;
            }
        }
        _41 = _2.cast::<[u8; 277]>().read();
        _1 = T93_LocationText { f0: _41, f1: _3 };
    }
    return _1;
}

/// `core::panicking::impl-LocationText::as_bytes`
pub unsafe fn f419_as_bytes(mut _0: *mut u8) -> T30_RefSlice {
    let mut _1: T30_RefSlice;
    let mut _2: T30_RefSlice;
    let mut _3: T30_RefSlice;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: T30_RefSlice;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: T30_RefSlice;
    let mut _11: *mut u8;
    let mut _12: T30_RefSlice;
    let mut _13: usize;
    let mut _14: T47_generated_5515cc7a453fbe40;
    let mut _15: T30_RefSlice;
    let mut _16: *mut u8;
    let mut _18: usize;
    _5 = _0.wrapping_add(const { rt::pick(4, 8) });
    _4 = _5;
    _18 = 277usize;
    _3 = T30_RefSlice { f0: rt::non_null_field(_4), f1: _18 };
    _8 = _0.cast::<usize>().read();
    _9 = f36_len(_3);
    _7 = _8 <= _9;
    if _7 {
        {
            let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
            _11 = (&raw mut storage).cast::<u8>();
            _12 = _3;
            _13 = _0.cast::<usize>().read();
            _14 = f486_split_at(_12, _13);
            _11.cast::<T47_generated_5515cc7a453fbe40>().write(_14);
            _18 = _11.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
            _16 = rt::non_null(_11.cast::<*mut u8>().read());
            _10 = T30_RefSlice { f0: rt::non_null_field(_16), f1: _18 };
        }
        _18 = _10.f1;
        _16 = _10.f0;
        _6 = T30_RefSlice { f0: rt::non_null_field(_16), f1: _18 };
    } else {
        _18 = _3.f1;
        _16 = _3.f0;
        _15 = T30_RefSlice { f0: rt::non_null_field(_16), f1: _18 };
        _18 = _15.f1;
        _16 = _15.f0;
        _6 = T30_RefSlice { f0: rt::non_null_field(_16), f1: _18 };
    }
    _18 = _6.f1;
    _16 = _6.f0;
    _2 = T30_RefSlice { f0: rt::non_null_field(_16), f1: _18 };
    _18 = _2.f1;
    _16 = _2.f0;
    _1 = T30_RefSlice { f0: rt::non_null_field(_16), f1: _18 };
    return _1;
}

/// `core::panicking::abort_at`
#[inline(never)]
pub unsafe fn f420_abort_at(mut _0: T89_RefStr, mut _1: T30_RefSlice) -> T71_generated_7f443bcd057b90f4 {
    let mut _2: T71_generated_7f443bcd057b90f4;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: T30_RefSlice;
    let mut _6: [u8; 1024];
    let mut _7: T30_RefSlice;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T30_RefSlice;
    let mut _11: T30_RefSlice;
    let mut _12: T89_RefStr;
    let mut _13: *mut u8;
    let mut _14: T30_RefSlice;
    let mut _15: bool;
    let mut _16: usize;
    let mut _17: usize;
    let mut _18: T30_RefSlice;
    let mut _19: *mut u8;
    let mut _20: *mut u8;
    let mut _21: usize;
    let mut _22: T30_RefSlice;
    let mut _23: T30_RefSlice;
    let mut _24: T89_RefStr;
    let mut _25: *mut u8;
    let mut _26: T30_RefSlice;
    let mut _27: usize;
    let mut _28: T30_RefSlice;
    let mut _29: *mut u8;
    let mut _30: *mut u8;
    let mut _31: usize;
    let mut _32: T30_RefSlice;
    let mut _33: T30_RefSlice;
    let mut _34: T89_RefStr;
    let mut _35: *mut u8;
    let mut _36: T30_RefSlice;
    let mut _37: usize;
    let mut _38: T30_RefSlice;
    let mut _39: *mut u8;
    let mut _40: *mut u8;
    let mut _41: usize;
    let mut _42: T30_RefSlice;
    let mut _43: usize;
    let mut _44: T30_RefSlice;
    let mut _45: *mut u8;
    let mut _46: *mut u8;
    let mut _47: usize;
    let mut _48: T30_RefSlice;
    let mut _49: T30_RefSlice;
    let mut _50: T89_RefStr;
    let mut _51: *mut u8;
    let mut _52: T30_RefSlice;
    let mut _53: usize;
    let mut _54: T30_RefSlice;
    let mut _55: *mut u8;
    let mut _56: *mut u8;
    let mut _57: usize;
    let mut _58: T30_RefSlice;
    let mut _59: T30_RefSlice;
    let mut _60: usize;
    let mut _61: T30_RefSlice;
    let mut _62: *mut u8;
    let mut _63: *mut u8;
    let mut _64: usize;
    let mut _65: T30_RefSlice;
    let mut _66: T30_RefSlice;
    let mut _67: T89_RefStr;
    let mut _68: *mut u8;
    let mut _69: T30_RefSlice;
    let mut _70: *mut u8;
    let mut _71: *mut u8;
    let mut _72: bool;
    let mut _73: bool;
    let mut _74: usize;
    let mut _75: usize;
    let mut _76: T30_RefSlice;
    let mut _77: *mut u8;
    let mut _78: T71_generated_7f443bcd057b90f4;
    let mut _79: T47_generated_5515cc7a453fbe40;
    let mut _80: *mut u8;
    let mut _82: usize;
    {
        let mut storage = core::mem::MaybeUninit::<[u8; 1024]>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        _6 = [0u8; 1024];
        _3.cast::<[u8; 1024]>().write(_6);
        _9 = _3;
        _8 = _9;
        _82 = 1024usize;
        _7 = T30_RefSlice { f0: rt::non_null_field(_8), f1: _82 };
        _13 = S5_string_0.get();
        _82 = 8usize;
        _14 = T30_RefSlice { f0: rt::non_null_field(_13), f1: _82 };
        _12 = T89_RefStr { f0: _14 };
        _11 = f489_as_bytes(_12);
        _82 = _11.f1;
        _80 = _11.f0;
        _10 = T30_RefSlice { f0: rt::non_null_field(_80), f1: _82 };
        _4 = f487_append(_7, 0usize, _10);
        _16 = f36_len(_1);
        _15 = _16 == 0usize;
        if _15 {
            _20 = _3;
            _19 = _20;
            _82 = 1024usize;
            _18 = T30_RefSlice { f0: rt::non_null_field(_19), f1: _82 };
            _21 = _4;
            _25 = S6_string_1.get();
            _82 = 2usize;
            _26 = T30_RefSlice { f0: rt::non_null_field(_25), f1: _82 };
            _24 = T89_RefStr { f0: _26 };
            _23 = f489_as_bytes(_24);
            _82 = _23.f1;
            _80 = _23.f0;
            _22 = T30_RefSlice { f0: rt::non_null_field(_80), f1: _82 };
            _17 = f487_append(_18, _21, _22);
            _4 = _17;
        } else {
            _30 = _3;
            _29 = _30;
            _82 = 1024usize;
            _28 = T30_RefSlice { f0: rt::non_null_field(_29), f1: _82 };
            _31 = _4;
            _35 = S7_string_2.get();
            _82 = 4usize;
            _36 = T30_RefSlice { f0: rt::non_null_field(_35), f1: _82 };
            _34 = T89_RefStr { f0: _36 };
            _33 = f489_as_bytes(_34);
            _82 = _33.f1;
            _80 = _33.f0;
            _32 = T30_RefSlice { f0: rt::non_null_field(_80), f1: _82 };
            _27 = f487_append(_28, _31, _32);
            _4 = _27;
            _40 = _3;
            _39 = _40;
            _82 = 1024usize;
            _38 = T30_RefSlice { f0: rt::non_null_field(_39), f1: _82 };
            _41 = _4;
            _82 = _1.f1;
            _80 = _1.f0;
            _42 = T30_RefSlice { f0: rt::non_null_field(_80), f1: _82 };
            _37 = f487_append(_38, _41, _42);
            _4 = _37;
            _46 = _3;
            _45 = _46;
            _82 = 1024usize;
            _44 = T30_RefSlice { f0: rt::non_null_field(_45), f1: _82 };
            _47 = _4;
            _51 = S8_string_3.get();
            _82 = 2usize;
            _52 = T30_RefSlice { f0: rt::non_null_field(_51), f1: _82 };
            _50 = T89_RefStr { f0: _52 };
            _49 = f489_as_bytes(_50);
            _82 = _49.f1;
            _80 = _49.f0;
            _48 = T30_RefSlice { f0: rt::non_null_field(_80), f1: _82 };
            _43 = f487_append(_44, _47, _48);
            _4 = _43;
        }
        _56 = _3;
        _55 = _56;
        _82 = 1024usize;
        _54 = T30_RefSlice { f0: rt::non_null_field(_55), f1: _82 };
        _57 = _4;
        _59 = f489_as_bytes(_0);
        _82 = _59.f1;
        _80 = _59.f0;
        _58 = T30_RefSlice { f0: rt::non_null_field(_80), f1: _82 };
        _53 = f487_append(_54, _57, _58);
        _4 = _53;
        _63 = _3;
        _62 = _63;
        _82 = 1024usize;
        _61 = T30_RefSlice { f0: rt::non_null_field(_62), f1: _82 };
        _64 = _4;
        _68 = S9_string_4.get();
        _82 = 1usize;
        _69 = T30_RefSlice { f0: rt::non_null_field(_68), f1: _82 };
        _67 = T89_RefStr { f0: _69 };
        _66 = f489_as_bytes(_67);
        _82 = _66.f1;
        _80 = _66.f0;
        _65 = T30_RefSlice { f0: rt::non_null_field(_80), f1: _82 };
        _60 = f487_append(_61, _64, _65);
        _4 = _60;
        _71 = _3;
        _70 = _71;
        _82 = 1024usize;
        _5 = T30_RefSlice { f0: rt::non_null_field(_70), f1: _82 };
        'b0: {
            'b1: {
                _72 = 0usize < _4;
                if _72 {
                } else {
                    break 'b1;
                }
                _74 = _4;
                _75 = f36_len(_5);
                _73 = _74 <= _75;
                if _73 {
                } else {
                    break 'b1;
                }
                {
                    let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
                    _77 = (&raw mut storage).cast::<u8>();
                    _79 = f486_split_at(_5, _4);
                    _77.cast::<T47_generated_5515cc7a453fbe40>().write(_79);
                    _82 = _77.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                    _80 = rt::non_null(_77.cast::<*mut u8>().read());
                    _76 = T30_RefSlice { f0: rt::non_null_field(_80), f1: _82 };
                    _78 = f490_report(_76);
                }
                rt::unreachable();
            }
        }
        _2 = f297_abort();
    }
    return _2;
}

/// `alloc::vec::buffer::make_room<std::collections::btree_map::node::Node<usize, demos_follower::Place>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::buffer::make_room<std::collections::btree_map::node::Node<u64, usize>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f421_make_room(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: bool;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    _3 = _0.wrapping_add(const { rt::pick(8, 16) }).cast::<usize>().read();
    _4 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
    _6 = rt::Int::sub(_4, _3);
    _5 = _6 < _2;
    if _5 {
        _8 = size_of::<T5_Node>();
        _7 = f491_larger_capacity(_3, _4, _2, _8);
        _10 = rt::non_null(_0.cast::<*mut u8>().read());
        _9 = f285_grow_to(_1, _10, _4, _7);
        _0.cast::<*mut u8>().write(_9);
        _0.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().write(_7);
    }
    return ();
}

/// `core::ptr::copy<std::collections::btree_map::node::Node<usize, demos_follower::Place>>`
/// `core::ptr::copy<std::collections::btree_map::node::Node<u64, usize>>`
pub unsafe fn f422_copy(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: ();
    _4 = size_of::<T5_Node>();
    _3 = rt::Int::mul(_2, _4);
    _5 = rt::copy_bytes(_0, _1, _3);
    return ();
}

/// `alloc::vec::buffer::resize<alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline(never)]
pub unsafe fn f423_resize(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize, mut _4: usize, mut _5: usize) -> T94_Result {
    let mut _6: T94_Result;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: bool;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: bool;
    let mut _13: T94_Result;
    let mut _14: T10_Global;
    let mut _15: bool;
    let mut _16: bool;
    let mut _17: usize;
    let mut _18: T94_Result;
    let mut _19: T10_Global;
    let mut _20: bool;
    let mut _21: T94_Result;
    let mut _22: usize;
    let mut _23: usize;
    let mut _24: usize;
    _8 = _3 > 32768usize;
    _9 = _4 > 32768usize;
    _7 = _8 | _9;
    if _7 {
        _11 = !0usize;
        _10 = rt::Int::shr(_11, 1i32 as u64);
        _12 = _3 > _10;
        if _12 {
            _14 = T10_Global {  };
            _13 = T94_Result::v1(_14);
            return _13;
        }
        _15 = _4 != 0usize;
        if _15 {
            _17 = rt::Int::div(_10, _4);
            _16 = _3 > _17;
            if _16 {
                _19 = T10_Global {  };
                _18 = T94_Result::v1(_19);
                return _18;
            }
        }
    }
    _20 = _2 == 0usize;
    if _20 {
        _22 = rt::Int::mul(_3, _4);
        _21 = f492_allocate(_0, _22, _5);
        return _21;
    }
    _23 = rt::Int::mul(_2, _4);
    _24 = rt::Int::mul(_3, _4);
    _6 = f493_reallocate(_0, _1, _23, _24, _5);
    return _6;
}

/// `std::collections::btree_map::room::rounded`
#[inline(always)]
pub unsafe fn f424_rounded(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    _4 = rt::Int::sub(_1, 1usize);
    _6 = rt::Int::sub(_0, 1usize);
    _5 = rt::Int::rem(_6, _1);
    _3 = rt::Int::sub(_4, _5);
    _2 = rt::Int::add(_0, _3);
    return _2;
}

/// `std::collections::btree_map::block::is_possible`
#[inline(always)]
pub unsafe fn f425_is_possible(mut _0: usize, mut _1: usize, mut _2: usize, mut _3: usize) -> bool {
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: *mut u8;
    let mut _10: T0_Option;
    let mut _11: T0_Option;
    let mut _12: T104_generated_5515cc7a453fbe40;
    let mut _13: bool;
    let mut _14: usize;
    let mut _15: bool;
    let mut _16: bool;
    let mut _17: bool;
    let mut _18: usize;
    let mut _19: usize;
    let mut _20: usize;
    let mut _24: u32;
    'b0: {
        'b1: {
            {
                let mut storage = core::mem::MaybeUninit::<T104_generated_5515cc7a453fbe40>::uninit();
                _9 = (&raw mut storage).cast::<u8>();
                _10 = f494_checked_mul(_0, _1);
                _11 = f494_checked_mul(_0, _2);
                _12 = T104_generated_5515cc7a453fbe40 { f0: _10, f1: _11 };
                _9.cast::<T104_generated_5515cc7a453fbe40>().write(_12);
                _24 = <T0_Option as rt::Enum>::variant(_9, true);
                match _24 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b1;
                    }
                }
                _24 = <T0_Option as rt::Enum>::variant(_9.wrapping_add(const { rt::pick(8, 16) }), true);
                match _24 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b1;
                    }
                }
                _5 = _9.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                _6 = _9.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
            }
            break 'b0;
        }
        return false;
    }
    _13 = f158_has_shortcut(_1, _2);
    if _13 {
        _7 = 65535u16 as usize;
    } else {
        _14 = !0usize;
        _7 = rt::Int::div(_14, 2usize);
    }
    _8 = f221_padding(_0, _1, _3);
    'b2: {
        'b3: {
            _15 = _5 <= _7;
            if _15 {
            } else {
                break 'b3;
            }
            _18 = rt::Int::sub(_7, _5);
            _16 = _8 <= _18;
            if _16 {
            } else {
                break 'b3;
            }
            _20 = rt::Int::sub(_7, _5);
            _19 = rt::Int::sub(_20, _8);
            _17 = _6 <= _19;
            if _17 {
            } else {
                break 'b3;
            }
            _4 = true;
            break 'b2;
        }
        _4 = false;
    }
    return _4;
}

/// `alloc::alloc::try_allocate_bytes`
#[inline]
pub unsafe fn f426_try_allocate_bytes(mut _0: usize, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T94_Result;
    let mut _6: *mut u8;
    let mut _10: u32;
    _4 = S0_LEDGER.get();
    _3 = _4;
    _5 = f495_take(_0, _1);
    _10 = rt::Enum::variant_of(&_5);
    match _10 as u32 {
        0 => {
            _6 = rt::field::<_, *mut u8>(&_5, 0, const { rt::pick(4, 8) });
            _2 = _6;
        }
        1 => {
            _2 = core::ptr::without_provenance_mut::<u8>(0usize);
        }
        _ => {
            rt::unreachable();
        }
    }
    return _2;
}

/// `std::collections::btree_map::room::slide<usize, demos_follower::Place>`
#[inline(always)]
pub unsafe fn f427_slide(mut _0: *mut u8, mut _1: usize, mut _2: usize, mut _3: usize, mut _4: usize) -> () {
    let mut _5: T30_RefSlice;
    let mut _6: T30_RefSlice;
    let mut _7: *mut u8;
    let mut _8: ();
    let mut _9: T47_generated_5515cc7a453fbe40;
    let mut _10: *mut u8;
    let mut _11: T30_RefSlice;
    let mut _12: ();
    let mut _13: T30_RefSlice;
    let mut _14: ();
    let mut _15: *mut u8;
    let mut _16: ();
    let mut _17: *mut u8;
    let mut _19: usize;
    _7 = _0;
    _8 = f164_move_start(_7, _1, 0usize);
    _10 = _0;
    _9 = f169_slots_mut(_10, 0usize, _3);
    _5 = _9.f0;
    _6 = _9.f1;
    _19 = _5.f1;
    _17 = _5.f0;
    _11 = T30_RefSlice { f0: rt::non_null_field(_17), f1: _19 };
    _12 = f496_slide_column(_11, _1, _2, _4);
    _19 = _6.f1;
    _17 = _6.f0;
    _13 = T30_RefSlice { f0: rt::non_null_field(_17), f1: _19 };
    _14 = f497_slide_column(_13, _1, _2, _4);
    _15 = _0;
    _16 = f164_move_start(_15, 0usize, _2);
    return ();
}

/// `std::collections::btree_map::room::transfer<usize>`
#[inline(always)]
pub unsafe fn f428_transfer(mut _0: T30_RefSlice, mut _1: usize, mut _2: T30_RefSlice, mut _3: usize, mut _4: usize) -> () {
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T30_RefSlice;
    let mut _8: T30_RefSlice;
    let mut _10: T30_RefSlice;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: T30_RefSlice;
    let mut _14: T30_RefSlice;
    let mut _15: T30_RefSlice;
    let mut _16: ();
    let mut _17: T47_generated_5515cc7a453fbe40;
    let mut _18: T47_generated_5515cc7a453fbe40;
    let mut _19: T47_generated_5515cc7a453fbe40;
    let mut _20: T47_generated_5515cc7a453fbe40;
    let mut _21: *mut u8;
    let mut _23: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
            _6 = (&raw mut storage).cast::<u8>();
            {
                let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
                _11 = (&raw mut storage).cast::<u8>();
                {
                    let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
                    _12 = (&raw mut storage).cast::<u8>();
                    _23 = _2.f1;
                    _21 = _2.f0;
                    _7 = T30_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _17 = f266_split_at(_7, _3);
                    _6.cast::<T47_generated_5515cc7a453fbe40>().write(_17);
                    _23 = _6.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
                    _21 = rt::non_null(_6.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
                    _8 = T30_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _18 = f266_split_at(_8, _4);
                    _5.cast::<T47_generated_5515cc7a453fbe40>().write(_18);
                    _23 = _0.f1;
                    _21 = _0.f0;
                    _13 = T30_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _19 = f266_split_at(_13, _1);
                    _12.cast::<T47_generated_5515cc7a453fbe40>().write(_19);
                    _23 = _12.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
                    _21 = rt::non_null(_12.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
                    _14 = T30_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _20 = f266_split_at(_14, _4);
                    _11.cast::<T47_generated_5515cc7a453fbe40>().write(_20);
                    _23 = _11.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                    _21 = rt::non_null(_11.cast::<*mut u8>().read());
                    _15 = T30_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _23 = _5.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                    _21 = rt::non_null(_5.cast::<*mut u8>().read());
                    _10 = T30_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _16 = f498_move_column(_10, _15);
                }
            }
        }
    }
    return ();
}

/// `std::collections::btree_map::room::transfer<demos_follower::Place>`
#[inline(always)]
pub unsafe fn f429_transfer(mut _0: T30_RefSlice, mut _1: usize, mut _2: T30_RefSlice, mut _3: usize, mut _4: usize) -> () {
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T30_RefSlice;
    let mut _8: T30_RefSlice;
    let mut _10: T30_RefSlice;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: T30_RefSlice;
    let mut _14: T30_RefSlice;
    let mut _15: T30_RefSlice;
    let mut _16: ();
    let mut _17: T47_generated_5515cc7a453fbe40;
    let mut _18: T47_generated_5515cc7a453fbe40;
    let mut _19: T47_generated_5515cc7a453fbe40;
    let mut _20: T47_generated_5515cc7a453fbe40;
    let mut _21: *mut u8;
    let mut _23: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
            _6 = (&raw mut storage).cast::<u8>();
            {
                let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
                _11 = (&raw mut storage).cast::<u8>();
                {
                    let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
                    _12 = (&raw mut storage).cast::<u8>();
                    _23 = _2.f1;
                    _21 = _2.f0;
                    _7 = T30_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _17 = f441_split_at_mut(_7, _3);
                    _6.cast::<T47_generated_5515cc7a453fbe40>().write(_17);
                    _23 = _6.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
                    _21 = rt::non_null(_6.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
                    _8 = T30_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _18 = f441_split_at_mut(_8, _4);
                    _5.cast::<T47_generated_5515cc7a453fbe40>().write(_18);
                    _23 = _0.f1;
                    _21 = _0.f0;
                    _13 = T30_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _19 = f441_split_at_mut(_13, _1);
                    _12.cast::<T47_generated_5515cc7a453fbe40>().write(_19);
                    _23 = _12.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
                    _21 = rt::non_null(_12.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
                    _14 = T30_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _20 = f441_split_at_mut(_14, _4);
                    _11.cast::<T47_generated_5515cc7a453fbe40>().write(_20);
                    _23 = _11.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                    _21 = rt::non_null(_11.cast::<*mut u8>().read());
                    _15 = T30_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _23 = _5.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                    _21 = rt::non_null(_5.cast::<*mut u8>().read());
                    _10 = T30_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _16 = f499_move_column(_10, _15);
                }
            }
        }
    }
    return ();
}

/// `std::collections::btree_map::shifting::take<usize, 16>`
#[inline(always)]
pub unsafe fn f430_take(mut _0: T30_RefSlice, mut _1: usize) -> [T43_Slot; 16] {
    let mut _2: [T43_Slot; 16];
    let mut _3: *mut u8;
    let mut _4: T30_RefSlice;
    let mut _5: *mut u8;
    let mut _7: usize;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T30_RefSlice { f0: rt::non_null_field(_5), f1: _7 };
    _3 = f500_chunk_at_mut(_4, _1);
    _2 = f501_take_all(_3);
    return _2;
}

/// `std::collections::btree_map::shifting::put<usize, 16>`
#[inline(always)]
pub unsafe fn f431_put(mut _0: T30_RefSlice, mut _1: usize, mut _2: [T43_Slot; 16]) -> () {
    let mut _3: [T43_Slot; 16];
    let mut _4: *mut u8;
    let mut _5: T30_RefSlice;
    let mut _6: *mut u8;
    let mut _8: usize;
    let mut _10: ();
    _3 = _2;
    _8 = _0.f1;
    _6 = _0.f0;
    _5 = T30_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _4 = f500_chunk_at_mut(_5, _1);
    _6 = _4;
    _10 = f502_drop(_6);
    _6.cast::<[T43_Slot; 16]>().write(_3);
    return ();
}

/// `std::collections::btree_map::shifting::take<demos_follower::Place, 16>`
#[inline(always)]
pub unsafe fn f433_take(mut _0: T30_RefSlice, mut _1: usize) -> [T44_Slot; 16] {
    let mut _2: [T44_Slot; 16];
    let mut _3: *mut u8;
    let mut _4: T30_RefSlice;
    let mut _5: *mut u8;
    let mut _7: usize;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T30_RefSlice { f0: rt::non_null_field(_5), f1: _7 };
    _3 = f503_chunk_at_mut(_4, _1);
    _2 = f504_take_all(_3);
    return _2;
}

/// `std::collections::btree_map::shifting::put<demos_follower::Place, 16>`
#[inline(always)]
pub unsafe fn f434_put(mut _0: T30_RefSlice, mut _1: usize, mut _2: [T44_Slot; 16]) -> () {
    let mut _3: [T44_Slot; 16];
    let mut _4: *mut u8;
    let mut _5: T30_RefSlice;
    let mut _6: *mut u8;
    let mut _8: usize;
    let mut _10: ();
    _3 = _2;
    _8 = _0.f1;
    _6 = _0.f0;
    _5 = T30_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _4 = f503_chunk_at_mut(_5, _1);
    _6 = _4;
    _10 = f505_drop(_6);
    _6.cast::<[T44_Slot; 16]>().write(_3);
    return ();
}

/// `std::collections::btree_map::shifting::take<usize, 1>`
#[inline(always)]
pub unsafe fn f435_take(mut _0: T30_RefSlice, mut _1: usize) -> [T43_Slot; 1] {
    let mut _2: [T43_Slot; 1];
    let mut _3: *mut u8;
    let mut _4: T30_RefSlice;
    let mut _5: *mut u8;
    let mut _7: usize;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T30_RefSlice { f0: rt::non_null_field(_5), f1: _7 };
    _3 = f506_chunk_at_mut(_4, _1);
    _2 = f507_take_all(_3);
    return _2;
}

/// `std::collections::btree_map::shifting::put<usize, 1>`
#[inline(always)]
pub unsafe fn f436_put(mut _0: T30_RefSlice, mut _1: usize, mut _2: [T43_Slot; 1]) -> () {
    let mut _3: [T43_Slot; 1];
    let mut _4: *mut u8;
    let mut _5: T30_RefSlice;
    let mut _6: *mut u8;
    let mut _8: usize;
    let mut _10: ();
    _3 = _2;
    _8 = _0.f1;
    _6 = _0.f0;
    _5 = T30_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _4 = f506_chunk_at_mut(_5, _1);
    _6 = _4;
    _10 = f508_drop(_6);
    _6.cast::<[T43_Slot; 1]>().write(_3);
    return ();
}

/// `std::collections::btree_map::shifting::carry_across<usize>`
#[inline(always)]
pub unsafe fn f438_carry_across(mut _0: T30_RefSlice, mut _1: usize, mut _2: T30_RefSlice, mut _3: usize) -> () {
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: T30_RefSlice;
    let mut _7: T30_RefSlice;
    let mut _9: T30_RefSlice;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: T30_RefSlice;
    let mut _13: T30_RefSlice;
    let mut _14: T30_RefSlice;
    let mut _15: ();
    let mut _16: T47_generated_5515cc7a453fbe40;
    let mut _17: T47_generated_5515cc7a453fbe40;
    let mut _18: T47_generated_5515cc7a453fbe40;
    let mut _19: T47_generated_5515cc7a453fbe40;
    let mut _20: *mut u8;
    let mut _22: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
            _5 = (&raw mut storage).cast::<u8>();
            {
                let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
                _10 = (&raw mut storage).cast::<u8>();
                {
                    let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
                    _11 = (&raw mut storage).cast::<u8>();
                    _22 = _2.f1;
                    _20 = _2.f0;
                    _6 = T30_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _16 = f266_split_at(_6, _3);
                    _5.cast::<T47_generated_5515cc7a453fbe40>().write(_16);
                    _22 = _5.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
                    _20 = rt::non_null(_5.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
                    _7 = T30_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _17 = f266_split_at(_7, 1usize);
                    _4.cast::<T47_generated_5515cc7a453fbe40>().write(_17);
                    _22 = _0.f1;
                    _20 = _0.f0;
                    _12 = T30_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _18 = f266_split_at(_12, _1);
                    _11.cast::<T47_generated_5515cc7a453fbe40>().write(_18);
                    _22 = _11.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
                    _20 = rt::non_null(_11.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
                    _13 = T30_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _19 = f266_split_at(_13, 1usize);
                    _10.cast::<T47_generated_5515cc7a453fbe40>().write(_19);
                    _22 = _10.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                    _20 = rt::non_null(_10.cast::<*mut u8>().read());
                    _14 = T30_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _22 = _4.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                    _20 = rt::non_null(_4.cast::<*mut u8>().read());
                    _9 = T30_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _15 = f509_move_from(_9, _14);
                }
            }
        }
    }
    return ();
}

/// `std::collections::btree_map::shifting::take<demos_follower::Place, 1>`
#[inline(always)]
pub unsafe fn f439_take(mut _0: T30_RefSlice, mut _1: usize) -> [T44_Slot; 1] {
    let mut _2: [T44_Slot; 1];
    let mut _3: *mut u8;
    let mut _4: T30_RefSlice;
    let mut _5: *mut u8;
    let mut _7: usize;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T30_RefSlice { f0: rt::non_null_field(_5), f1: _7 };
    _3 = f510_chunk_at_mut(_4, _1);
    _2 = f511_take_all(_3);
    return _2;
}

/// `std::collections::btree_map::shifting::put<demos_follower::Place, 1>`
#[inline(always)]
pub unsafe fn f440_put(mut _0: T30_RefSlice, mut _1: usize, mut _2: [T44_Slot; 1]) -> () {
    let mut _3: [T44_Slot; 1];
    let mut _4: *mut u8;
    let mut _5: T30_RefSlice;
    let mut _6: *mut u8;
    let mut _8: usize;
    let mut _10: ();
    _3 = _2;
    _8 = _0.f1;
    _6 = _0.f0;
    _5 = T30_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _4 = f510_chunk_at_mut(_5, _1);
    _6 = _4;
    _10 = f512_drop(_6);
    _6.cast::<[T44_Slot; 1]>().write(_3);
    return ();
}

/// `core::slice::impl-MutSlice-a-T::split_at_mut<core::slot::Slot<demos_follower::Place>>`
#[inline]
pub unsafe fn f441_split_at_mut(mut _0: T30_RefSlice, mut _1: usize) -> T47_generated_5515cc7a453fbe40 {
    let mut _2: T47_generated_5515cc7a453fbe40;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: T30_RefSlice;
    let mut _7: T30_RefSlice;
    let mut _8: T30_RefSlice;
    let mut _9: T30_RefSlice;
    let mut _10: *mut u8;
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _14: usize;
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = f513_element(_3, _1);
    _7 = T30_RefSlice { f0: rt::non_null_field(_3), f1: _1 };
    _14 = _7.f1;
    _12 = _7.f0;
    _6 = T30_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
    _10 = _5;
    _11 = rt::Int::sub(_4, _1);
    _9 = T30_RefSlice { f0: rt::non_null_field(_10), f1: _11 };
    _14 = _9.f1;
    _12 = _9.f0;
    _8 = T30_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
    _2 = T47_generated_5515cc7a453fbe40 { f0: _6, f1: _8 };
    return _2;
}

/// `std::collections::btree_map::shifting::carry_across<demos_follower::Place>`
#[inline(always)]
pub unsafe fn f442_carry_across(mut _0: T30_RefSlice, mut _1: usize, mut _2: T30_RefSlice, mut _3: usize) -> () {
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: T30_RefSlice;
    let mut _7: T30_RefSlice;
    let mut _9: T30_RefSlice;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: T30_RefSlice;
    let mut _13: T30_RefSlice;
    let mut _14: T30_RefSlice;
    let mut _15: ();
    let mut _16: T47_generated_5515cc7a453fbe40;
    let mut _17: T47_generated_5515cc7a453fbe40;
    let mut _18: T47_generated_5515cc7a453fbe40;
    let mut _19: T47_generated_5515cc7a453fbe40;
    let mut _20: *mut u8;
    let mut _22: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
            _5 = (&raw mut storage).cast::<u8>();
            {
                let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
                _10 = (&raw mut storage).cast::<u8>();
                {
                    let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
                    _11 = (&raw mut storage).cast::<u8>();
                    _22 = _2.f1;
                    _20 = _2.f0;
                    _6 = T30_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _16 = f441_split_at_mut(_6, _3);
                    _5.cast::<T47_generated_5515cc7a453fbe40>().write(_16);
                    _22 = _5.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
                    _20 = rt::non_null(_5.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
                    _7 = T30_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _17 = f441_split_at_mut(_7, 1usize);
                    _4.cast::<T47_generated_5515cc7a453fbe40>().write(_17);
                    _22 = _0.f1;
                    _20 = _0.f0;
                    _12 = T30_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _18 = f441_split_at_mut(_12, _1);
                    _11.cast::<T47_generated_5515cc7a453fbe40>().write(_18);
                    _22 = _11.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
                    _20 = rt::non_null(_11.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
                    _13 = T30_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _19 = f441_split_at_mut(_13, 1usize);
                    _10.cast::<T47_generated_5515cc7a453fbe40>().write(_19);
                    _22 = _10.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                    _20 = rt::non_null(_10.cast::<*mut u8>().read());
                    _14 = T30_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _22 = _4.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                    _20 = rt::non_null(_4.cast::<*mut u8>().read());
                    _9 = T30_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _15 = f514_move_from(_9, _14);
                }
            }
        }
    }
    return ();
}

/// `core::slice::element<std::collections::btree_map::node::Node<usize, demos_follower::Place>>`
/// `core::slice::element<std::collections::btree_map::node::Node<u64, usize>>`
#[inline]
pub unsafe fn f443_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: *mut u8;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T5_Node>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _8 = _3.with_addr(_4);
    _2 = _8;
    return _2;
}

/// `std::collections::btree_map::node::impl-Node-K-V-2::merge_children<usize, demos_follower::Place, impl core::ops::impl-Drop-for-T<usize>, impl demos_follower::Place::impl-Drop>`
pub unsafe fn f444_merge_children(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: T50_generated_5515cc7a453fbe40;
    let mut _3: T5_Node;
    let mut _4: *mut u8;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: T82_Location;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: ();
    _4 = _0;
    _2 = f368_remove_seldom(_4, _1);
    _7 = rt::Int::add(_1, 1usize);
    _6 = _0.wrapping_add(const { rt::pick(12, 16) });
    _8 = T82_Location::v0();
    _3 = f515_remove(_6, _7, _8);
    _10 = _0.wrapping_add(const { rt::pick(12, 16) });
    _9 = f90_at(_10, _1);
    _11 = _9;
    _12 = f516_merge(_11, _2, _3);
    return ();
}

/// `alloc::vec::editing::impl-Vec-T-A::swap_remove::string-0`
pub static S4_string_0: rt::Static<[u8; 19]> = rt::Static::new(unsafe { *b"index out of bounds" });

/// `alloc::vec::impl-Vec-T-A::remove_last<std::collections::btree_map::node::Node<usize, demos_follower::Place>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::impl-Vec-T-A::remove_last<std::collections::btree_map::node::Node<u64, usize>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f445_remove_last(mut _0: *mut u8) -> T5_Node {
    let mut _1: T5_Node;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: usize;
    _3 = _0;
    _2 = _3;
    _4 = _2.wrapping_add(const { rt::pick(8, 16) }).cast::<usize>().read();
    _5 = rt::Int::sub(_4, 1usize);
    _2.wrapping_add(const { rt::pick(8, 16) }).cast::<usize>().write(_5);
    _8 = rt::non_null(_2.cast::<*mut u8>().read());
    _9 = _2.wrapping_add(const { rt::pick(8, 16) }).cast::<usize>().read();
    _7 = f118_slot(_8, _9);
    _6 = _7;
    _1 = _6.cast::<T5_Node>().read();
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::replace<std::collections::btree_map::node::Node<usize, demos_follower::Place>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::impl-Vec-T-A::replace<std::collections::btree_map::node::Node<u64, usize>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f446_replace(mut _0: *mut u8, mut _1: usize, mut _2: T5_Node) -> T5_Node {
    let mut _3: T5_Node;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T5_Node;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: ();
    _5 = _0;
    _4 = _5;
    _8 = rt::non_null(_4.cast::<*mut u8>().read());
    _6 = f118_slot(_8, _1);
    _9 = _6;
    _7 = _9.cast::<T5_Node>().read();
    _6.cast::<T5_Node>().write(_2);
    _10 = ();
    _3 = _7;
    return _3;
}

/// `std::collections::ord_key::impl-Order-K-for-ByOrd::compare<u64, impl core::cmp::scalars::impl-Ord-for-u64>`
#[inline(always)]
pub unsafe fn f447_compare(mut _0: T10_Global, mut _1: *mut u8, mut _2: *mut u8) -> T79_Ordering {
    let mut _3: T79_Ordering;
    _3 = f517_cmp(_1, _2);
    return _3;
}

/// `core::mem::align_of<u64>`
#[inline]
pub unsafe fn f448_align_of() -> usize {
    let mut _0: usize;
    _0 = align_of::<u64>();
    return _0;
}

/// `std::collections::btree_map::search::has_pointer<u64>`
#[inline(always)]
pub unsafe fn f449_has_pointer() -> bool {
    let mut _0: bool;
    let mut _1: bool;
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    'b0: {
        'b1: {
            _3 = f518_size_of();
            _4 = f312_size_of();
            _1 = _3 == _4;
            if _1 {
            } else {
                break 'b1;
            }
            _5 = f519_size_of();
            _6 = f312_size_of();
            _2 = _5 > _6;
            if _2 {
            } else {
                break 'b1;
            }
            _0 = true;
            break 'b0;
        }
        _0 = false;
    }
    return _0;
}

/// `std::collections::btree_map::search::quarter<u64, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<u64, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<u64, impl core::cmp::scalars::impl-Ord-for-u64>>>`
#[inline(always)]
pub unsafe fn f450_quarter(mut _0: T30_RefSlice, mut _1: usize, mut _2: usize, mut _3: T59_Key) -> usize {
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: T30_RefSlice;
    let mut _8: usize;
    let mut _9: T30_RefSlice;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: T30_RefSlice;
    let mut _13: usize;
    let mut _14: usize;
    let mut _15: *mut u8;
    let mut _17: usize;
    _17 = _0.f1;
    _15 = _0.f0;
    _7 = T30_RefSlice { f0: rt::non_null_field(_15), f1: _17 };
    _8 = rt::Int::add(_1, _2);
    _5 = f451_pick(_7, _1, _8, _3);
    _17 = _0.f1;
    _15 = _0.f0;
    _9 = T30_RefSlice { f0: rt::non_null_field(_15), f1: _17 };
    _11 = rt::Int::mul(2usize, _2);
    _10 = rt::Int::add(_1, _11);
    _6 = f451_pick(_9, _5, _10, _3);
    _17 = _0.f1;
    _15 = _0.f0;
    _12 = T30_RefSlice { f0: rt::non_null_field(_15), f1: _17 };
    _14 = rt::Int::mul(3usize, _2);
    _13 = rt::Int::add(_1, _14);
    _4 = f451_pick(_12, _6, _13, _3);
    return _4;
}

/// `std::collections::btree_map::search::pick<u64, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<u64, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<u64, impl core::cmp::scalars::impl-Ord-for-u64>>>`
#[inline(always)]
pub unsafe fn f451_pick(mut _0: T30_RefSlice, mut _1: usize, mut _2: usize, mut _3: T59_Key) -> usize {
    let mut _4: usize;
    let mut _5: bool;
    let mut _6: T79_Ordering;
    let mut _7: T30_RefSlice;
    let mut _8: *mut u8;
    let mut _10: usize;
    _10 = _0.f1;
    _8 = _0.f0;
    _7 = T30_RefSlice { f0: rt::non_null_field(_8), f1: _10 };
    _6 = f306_probe(_7, _2, _3);
    _5 = f276_is_lt(_6);
    if _5 {
        _4 = _1;
    } else {
        _4 = _2;
    }
    return _4;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::with_capacity<u64, usize>`
#[inline]
pub unsafe fn f452_with_capacity(mut _0: usize) -> T6_Row {
    let mut _1: T6_Row;
    let mut _2: u16;
    let mut _3: *mut u8;
    let mut _4: T7_Block;
    let mut _5: u16;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: T7_Block;
    {
        let mut storage = core::mem::MaybeUninit::<T7_Block>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        _2 = f480_checked(_0);
        _4 = f520_new(_0);
        _3.cast::<T7_Block>().write(_4);
        _7 = _3;
        _6 = f180_shortcut(_7, 0usize, _0);
        _5 = rt::exact!(_6, usize, u16);
        _8 = _3.cast::<T7_Block>().read();
        _1 = T6_Row { f0: _8, f1: 0u16, f2: 0u16, f3: _2, f4: _5 };
    }
    return _1;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::move_tail<u64, usize>`
#[inline(never)]
pub unsafe fn f453_move_tail(mut _0: *mut u8, mut _1: usize, mut _2: *mut u8) -> () {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: T30_RefSlice;
    let mut _6: T30_RefSlice;
    let mut _7: T30_RefSlice;
    let mut _8: T30_RefSlice;
    let mut _9: T75_generated_5515cc7a453fbe40;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: u16;
    let mut _14: u16;
    let mut _15: *mut u8;
    let mut _16: *mut u8;
    let mut _17: *mut u8;
    let mut _18: *mut u8;
    let mut _19: ();
    let mut _20: T47_generated_5515cc7a453fbe40;
    let mut _22: *mut u8;
    let mut _23: usize;
    let mut _24: usize;
    let mut _25: usize;
    let mut _26: u16;
    let mut _27: u16;
    let mut _28: u16;
    let mut _29: T47_generated_5515cc7a453fbe40;
    let mut _31: *mut u8;
    let mut _32: usize;
    let mut _33: usize;
    let mut _34: usize;
    let mut _35: u16;
    let mut _36: u16;
    let mut _37: u16;
    let mut _39: T30_RefSlice;
    let mut _40: T30_RefSlice;
    let mut _41: ();
    let mut _43: T30_RefSlice;
    let mut _44: T30_RefSlice;
    let mut _45: ();
    let mut _46: u16;
    let mut _47: u16;
    let mut _48: usize;
    let mut _49: *mut u8;
    let mut _51: usize;
    _13 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
    _11 = _13 as usize;
    _10 = rt::Int::sub(_11, _1);
    _14 = _2.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
    _12 = _14 as usize;
    _9 = T75_generated_5515cc7a453fbe40 { f0: _10, f1: _12 };
    _3 = _9.f0;
    _4 = _9.f1;
    _15 = _2;
    _16 = _2.wrapping_add(const { rt::pick(6, 10) });
    _17 = _2.wrapping_add(const { rt::pick(8, 12) });
    _18 = _2.wrapping_add(const { rt::pick(10, 14) });
    _19 = f521_reserve(_15, _16, _17, _18, _4, _3);
    _26 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _23 = _26 as usize;
    _27 = _0.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _24 = _27 as usize;
    _28 = _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _25 = _28 as usize;
    _22 = _0;
    _20 = f177_slots_mut_by(_22, _23, _24, _25);
    _5 = _20.f0;
    _6 = _20.f1;
    _35 = _2.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _32 = _35 as usize;
    _36 = _2.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _33 = _36 as usize;
    _37 = _2.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _34 = _37 as usize;
    _31 = _2;
    _29 = f177_slots_mut_by(_31, _32, _33, _34);
    _7 = _29.f0;
    _8 = _29.f1;
    _51 = _7.f1;
    _49 = _7.f0;
    _40 = T30_RefSlice { f0: rt::non_null_field(_49), f1: _51 };
    _51 = _5.f1;
    _49 = _5.f0;
    _39 = T30_RefSlice { f0: rt::non_null_field(_49), f1: _51 };
    _41 = f459_transfer(_39, _1, _40, _4, _3);
    _51 = _8.f1;
    _49 = _8.f0;
    _44 = T30_RefSlice { f0: rt::non_null_field(_49), f1: _51 };
    _51 = _6.f1;
    _49 = _6.f0;
    _43 = T30_RefSlice { f0: rt::non_null_field(_49), f1: _51 };
    _45 = f428_transfer(_43, _1, _44, _4, _3);
    _46 = rt::exact!(_1, usize, u16);
    _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().write(_46);
    _48 = rt::Int::add(_4, _3);
    _47 = rt::exact!(_48, usize, u16);
    _2.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().write(_47);
    return ();
}

/// `std::collections::btree_map::room::slide<u64, usize>`
#[inline(always)]
pub unsafe fn f458_slide(mut _0: *mut u8, mut _1: usize, mut _2: usize, mut _3: usize, mut _4: usize) -> () {
    let mut _5: T30_RefSlice;
    let mut _6: T30_RefSlice;
    let mut _7: *mut u8;
    let mut _8: ();
    let mut _9: T47_generated_5515cc7a453fbe40;
    let mut _10: *mut u8;
    let mut _11: T30_RefSlice;
    let mut _12: ();
    let mut _13: T30_RefSlice;
    let mut _14: ();
    let mut _15: *mut u8;
    let mut _16: ();
    let mut _17: *mut u8;
    let mut _19: usize;
    _7 = _0;
    _8 = f179_move_start(_7, _1, 0usize);
    _10 = _0;
    _9 = f183_slots_mut(_10, 0usize, _3);
    _5 = _9.f0;
    _6 = _9.f1;
    _19 = _5.f1;
    _17 = _5.f0;
    _11 = T30_RefSlice { f0: rt::non_null_field(_17), f1: _19 };
    _12 = f524_slide_column(_11, _1, _2, _4);
    _19 = _6.f1;
    _17 = _6.f0;
    _13 = T30_RefSlice { f0: rt::non_null_field(_17), f1: _19 };
    _14 = f496_slide_column(_13, _1, _2, _4);
    _15 = _0;
    _16 = f179_move_start(_15, 0usize, _2);
    return ();
}

/// `std::collections::btree_map::room::transfer<u64>`
#[inline(always)]
pub unsafe fn f459_transfer(mut _0: T30_RefSlice, mut _1: usize, mut _2: T30_RefSlice, mut _3: usize, mut _4: usize) -> () {
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T30_RefSlice;
    let mut _8: T30_RefSlice;
    let mut _10: T30_RefSlice;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: T30_RefSlice;
    let mut _14: T30_RefSlice;
    let mut _15: T30_RefSlice;
    let mut _16: ();
    let mut _17: T47_generated_5515cc7a453fbe40;
    let mut _18: T47_generated_5515cc7a453fbe40;
    let mut _19: T47_generated_5515cc7a453fbe40;
    let mut _20: T47_generated_5515cc7a453fbe40;
    let mut _21: *mut u8;
    let mut _23: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
            _6 = (&raw mut storage).cast::<u8>();
            {
                let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
                _11 = (&raw mut storage).cast::<u8>();
                {
                    let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
                    _12 = (&raw mut storage).cast::<u8>();
                    _23 = _2.f1;
                    _21 = _2.f0;
                    _7 = T30_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _17 = f303_split_at(_7, _3);
                    _6.cast::<T47_generated_5515cc7a453fbe40>().write(_17);
                    _23 = _6.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
                    _21 = rt::non_null(_6.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
                    _8 = T30_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _18 = f303_split_at(_8, _4);
                    _5.cast::<T47_generated_5515cc7a453fbe40>().write(_18);
                    _23 = _0.f1;
                    _21 = _0.f0;
                    _13 = T30_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _19 = f303_split_at(_13, _1);
                    _12.cast::<T47_generated_5515cc7a453fbe40>().write(_19);
                    _23 = _12.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
                    _21 = rt::non_null(_12.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
                    _14 = T30_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _20 = f303_split_at(_14, _4);
                    _11.cast::<T47_generated_5515cc7a453fbe40>().write(_20);
                    _23 = _11.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                    _21 = rt::non_null(_11.cast::<*mut u8>().read());
                    _15 = T30_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _23 = _5.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                    _21 = rt::non_null(_5.cast::<*mut u8>().read());
                    _10 = T30_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _16 = f525_move_column(_10, _15);
                }
            }
        }
    }
    return ();
}

/// `std::collections::btree_map::shifting::take<u64, 16>`
#[inline(always)]
pub unsafe fn f460_take(mut _0: T30_RefSlice, mut _1: usize) -> [T52_Slot; 16] {
    let mut _2: [T52_Slot; 16];
    let mut _3: *mut u8;
    let mut _4: T30_RefSlice;
    let mut _5: *mut u8;
    let mut _7: usize;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T30_RefSlice { f0: rt::non_null_field(_5), f1: _7 };
    _3 = f526_chunk_at_mut(_4, _1);
    _2 = f527_take_all(_3);
    return _2;
}

/// `std::collections::btree_map::shifting::put<u64, 16>`
#[inline(always)]
pub unsafe fn f461_put(mut _0: T30_RefSlice, mut _1: usize, mut _2: [T52_Slot; 16]) -> () {
    let mut _3: [T52_Slot; 16];
    let mut _4: *mut u8;
    let mut _5: T30_RefSlice;
    let mut _6: *mut u8;
    let mut _8: usize;
    let mut _10: ();
    _3 = _2;
    _8 = _0.f1;
    _6 = _0.f0;
    _5 = T30_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _4 = f526_chunk_at_mut(_5, _1);
    _6 = _4;
    _10 = f528_drop(_6);
    _6.cast::<[T52_Slot; 16]>().write(_3);
    return ();
}

/// `std::collections::ord_key::impl-Sought-K-for-Query-Q::against<u64, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>>`
#[inline(always)]
pub unsafe fn f462_against(mut _0: T7_Block, mut _1: *mut u8) -> T79_Ordering {
    let mut _2: T79_Ordering;
    let mut _3: *mut u8;
    _3 = _0.f0;
    _2 = f529_against(_3, _1);
    return _2;
}

/// `std::collections::btree_map::search::narrow<u64, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<u64, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>>>`
#[inline(always)]
pub unsafe fn f463_narrow(mut _0: T30_RefSlice, mut _1: T7_Block) -> T60_Result {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: T75_generated_5515cc7a453fbe40;
    let mut _6: usize;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: T30_RefSlice;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: usize;
    let mut _15: usize;
    let mut _16: T30_RefSlice;
    let mut _17: usize;
    let mut _18: T30_RefSlice;
    let mut _19: bool;
    let mut _20: T60_Result;
    let mut _21: bool;
    let mut _22: usize;
    let mut _23: T30_RefSlice;
    let mut _24: usize;
    let mut _25: usize;
    let mut _26: usize;
    let mut _27: usize;
    let mut _28: usize;
    let mut _29: T79_Ordering;
    let mut _30: T30_RefSlice;
    let mut _31: T60_Result;
    let mut _32: T60_Result;
    let mut _33: T60_Result;
    let mut _34: usize;
    let mut _35: *mut u8;
    let mut _37: usize;
    let mut _38: u32;
    _6 = f36_len(_0);
    _5 = T75_generated_5515cc7a453fbe40 { f0: 0usize, f1: _6 };
    _3 = _5.f0;
    _4 = _5.f1;
    'b0: {
        'b1: {
            _7 = 16usize <= _4;
            if _7 {
            } else {
                break 'b1;
            }
            _8 = _4 <= 64usize;
            if _8 {
            } else {
                break 'b1;
            }
            _37 = _0.f1;
            _35 = _0.f0;
            _11 = T30_RefSlice { f0: rt::non_null_field(_35), f1: _37 };
            _13 = rt::Int::add(_4, 3usize);
            _12 = rt::Int::div(_13, 4usize);
            _10 = f530_quarter(_11, 0usize, _12, _1);
            _14 = rt::Int::sub(_4, 16usize);
            _9 = f233_min(_10, _14);
            _3 = _9;
            _37 = _0.f1;
            _35 = _0.f0;
            _16 = T30_RefSlice { f0: rt::non_null_field(_35), f1: _37 };
            _15 = f530_quarter(_16, _3, 4usize, _1);
            _3 = _15;
            _37 = _0.f1;
            _35 = _0.f0;
            _18 = T30_RefSlice { f0: rt::non_null_field(_35), f1: _37 };
            _17 = f530_quarter(_18, _3, 1usize, _1);
            _3 = _17;
            break 'b0;
        }
        _19 = _4 == 0usize;
        if _19 {
            _20 = T60_Result::v1(0usize);
            return _20;
        } else {
            'b2: {
                'l3: loop {
                    _21 = _4 > 1usize;
                    if _21 {
                        _37 = _0.f1;
                        _35 = _0.f0;
                        _23 = T30_RefSlice { f0: rt::non_null_field(_35), f1: _37 };
                        _24 = _3;
                        _26 = _3;
                        _27 = rt::Int::div(_4, 2usize);
                        _25 = rt::Int::add(_26, _27);
                        _22 = f531_pick(_23, _24, _25, _1);
                        _3 = _22;
                        _28 = rt::Int::div(_4, 2usize);
                        _4 = rt::Int::sub(_4, _28);
                    } else {
                        break 'b2;
                    }
                }
            }
        }
    }
    _37 = _0.f1;
    _35 = _0.f0;
    _30 = T30_RefSlice { f0: rt::non_null_field(_35), f1: _37 };
    _29 = f394_probe(_30, _3, _1);
    _38 = rt::Enum::variant_of(&_29);
    match _38 as u32 {
        0 => {
            _31 = T60_Result::v1(_3);
            return _31;
        }
        1 => {
            _32 = T60_Result::v0(_3);
            return _32;
        }
        2 => {
            _34 = rt::Int::add(_3, 1usize);
            _33 = T60_Result::v1(_34);
            return _33;
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `std::collections::btree_map::search::scan<u64, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<u64, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>>>`
#[inline(always)]
pub unsafe fn f464_scan(mut _0: T30_RefSlice, mut _1: T7_Block) -> T60_Result {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: T75_generated_5515cc7a453fbe40;
    let mut _8: T78_Result;
    let mut _9: T30_RefSlice;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: T60_Result;
    let mut _13: T75_generated_5515cc7a453fbe40;
    let mut _14: T75_generated_5515cc7a453fbe40;
    let mut _15: T78_Result;
    let mut _16: T30_RefSlice;
    let mut _17: usize;
    let mut _18: T60_Result;
    let mut _19: T75_generated_5515cc7a453fbe40;
    let mut _20: *mut u8;
    let mut _21: T30_RefSlice;
    let mut _22: T78_Result;
    let mut _23: usize;
    let mut _24: T60_Result;
    let mut _25: usize;
    let mut _26: T60_Result;
    let mut _27: *mut u8;
    let mut _29: usize;
    let mut _30: u32;
    _29 = _0.f1;
    _27 = _0.f0;
    _9 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _10 = f36_len(_0);
    _8 = f465_stride(_9, 0usize, _10, 15usize, _1);
    _30 = rt::Enum::variant_of(&_8);
    match _30 as u32 {
        0 => {
            _11 = rt::field::<_, usize>(&_8, 0, const { rt::pick(4, 8) });
            _12 = T60_Result::v0(_11);
            return _12;
        }
        1 => {
            _13 = rt::field::<_, T75_generated_5515cc7a453fbe40>(&_8, 1, const { rt::pick(4, 8) });
            _7 = _13;
        }
        _ => {
            rt::unreachable();
        }
    }
    _3 = _7.f0;
    _4 = _7.f1;
    _29 = _0.f1;
    _27 = _0.f0;
    _16 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _15 = f465_stride(_16, _3, _4, 3usize, _1);
    _30 = rt::Enum::variant_of(&_15);
    match _30 as u32 {
        0 => {
            _17 = rt::field::<_, usize>(&_15, 0, const { rt::pick(4, 8) });
            _18 = T60_Result::v0(_17);
            return _18;
        }
        1 => {
            _19 = rt::field::<_, T75_generated_5515cc7a453fbe40>(&_15, 1, const { rt::pick(4, 8) });
            _14 = _19;
        }
        _ => {
            rt::unreachable();
        }
    }
    _5 = _14.f0;
    _6 = _14.f1;
    {
        let mut storage = core::mem::MaybeUninit::<T78_Result>::uninit();
        _20 = (&raw mut storage).cast::<u8>();
        _29 = _0.f1;
        _27 = _0.f0;
        _21 = T30_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _22 = f465_stride(_21, _5, _6, 0usize, _1);
        _20.cast::<T78_Result>().write(_22);
        _30 = <T78_Result as rt::Enum>::variant(_20, true);
        match _30 as u32 {
            0 => {
                _23 = _20.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                _24 = T60_Result::v0(_23);
                return _24;
            }
            1 => {
                _25 = _20.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                _26 = T60_Result::v1(_25);
                return _26;
            }
            _ => {
                rt::unreachable();
            }
        }
    }
    rt::unreachable()
}

/// `std::collections::btree_map::search::stride<u64, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<u64, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>>>`
#[inline(always)]
pub unsafe fn f465_stride(mut _0: T30_RefSlice, mut _1: usize, mut _2: usize, mut _3: usize, mut _4: T7_Block) -> T78_Result {
    let mut _5: T78_Result;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: T79_Ordering;
    let mut _10: T30_RefSlice;
    let mut _11: bool;
    let mut _12: bool;
    let mut _13: bool;
    let mut _14: T78_Result;
    let mut _15: T78_Result;
    let mut _16: T75_generated_5515cc7a453fbe40;
    let mut _17: T75_generated_5515cc7a453fbe40;
    let mut _18: *mut u8;
    let mut _20: usize;
    'b0: {
        'l1: loop {
            _7 = rt::Int::sub(_2, _1);
            _6 = _3 < _7;
            if _6 {
                _8 = rt::Int::add(_1, _3);
                _20 = _0.f1;
                _18 = _0.f0;
                _10 = T30_RefSlice { f0: rt::non_null_field(_18), f1: _20 };
                _9 = f394_probe(_10, _8, _4);
                _12 = f334_is_gt(_9);
                _11 = !_12;
                if _11 {
                    _13 = f335_is_eq(_9);
                    if _13 {
                        _14 = T78_Result::v0(_8);
                        return _14;
                    }
                    _16 = T75_generated_5515cc7a453fbe40 { f0: _1, f1: _8 };
                    _15 = T78_Result::v1(_16);
                    return _15;
                }
                _1 = rt::Int::add(_8, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    _17 = T75_generated_5515cc7a453fbe40 { f0: _1, f1: _2 };
    _5 = T78_Result::v1(_17);
    return _5;
}

/// `std::collections::btree_map::search::halve<u64, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<u64, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>>>`
#[inline(always)]
pub unsafe fn f466_halve(mut _0: T30_RefSlice, mut _1: T7_Block) -> T60_Result {
    let mut _2: T60_Result;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: T75_generated_5515cc7a453fbe40;
    let mut _6: usize;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: T79_Ordering;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: T30_RefSlice;
    let mut _15: usize;
    let mut _16: bool;
    let mut _17: T60_Result;
    let mut _18: usize;
    let mut _19: bool;
    let mut _20: *mut u8;
    let mut _22: usize;
    _6 = f36_len(_0);
    _5 = T75_generated_5515cc7a453fbe40 { f0: 0usize, f1: _6 };
    _3 = _5.f0;
    _4 = _5.f1;
    'b0: {
        'l1: loop {
            _7 = _4 > 0usize;
            if _7 {
                _10 = _3;
                _12 = _4;
                _13 = rt::Int::div(_4, 2usize);
                _11 = rt::Int::sub(_12, _13);
                _8 = rt::Int::add(_10, _11);
                _22 = _0.f1;
                _20 = _0.f0;
                _14 = T30_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                _15 = rt::Int::sub(_8, 1usize);
                _9 = f394_probe(_14, _15, _1);
                _16 = f335_is_eq(_9);
                if _16 {
                    _18 = rt::Int::sub(_8, 1usize);
                    _17 = T60_Result::v0(_18);
                    return _17;
                }
                _19 = f334_is_gt(_9);
                if _19 {
                    _3 = _8;
                }
                _4 = rt::Int::div(_4, 2usize);
            } else {
                break 'b0;
            }
        }
    }
    _2 = T60_Result::v1(_3);
    return _2;
}

/// `std::collections::btree_map::shifting::take<u64, 1>`
#[inline(always)]
pub unsafe fn f467_take(mut _0: T30_RefSlice, mut _1: usize) -> [T52_Slot; 1] {
    let mut _2: [T52_Slot; 1];
    let mut _3: *mut u8;
    let mut _4: T30_RefSlice;
    let mut _5: *mut u8;
    let mut _7: usize;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T30_RefSlice { f0: rt::non_null_field(_5), f1: _7 };
    _3 = f532_chunk_at_mut(_4, _1);
    _2 = f533_take_all(_3);
    return _2;
}

/// `std::collections::btree_map::shifting::put<u64, 1>`
#[inline(always)]
pub unsafe fn f468_put(mut _0: T30_RefSlice, mut _1: usize, mut _2: [T52_Slot; 1]) -> () {
    let mut _3: [T52_Slot; 1];
    let mut _4: *mut u8;
    let mut _5: T30_RefSlice;
    let mut _6: *mut u8;
    let mut _8: usize;
    let mut _10: ();
    _3 = _2;
    _8 = _0.f1;
    _6 = _0.f0;
    _5 = T30_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _4 = f532_chunk_at_mut(_5, _1);
    _6 = _4;
    _10 = f534_drop(_6);
    _6.cast::<[T52_Slot; 1]>().write(_3);
    return ();
}

/// `std::collections::btree_map::shifting::carry_across<u64>`
#[inline(always)]
pub unsafe fn f470_carry_across(mut _0: T30_RefSlice, mut _1: usize, mut _2: T30_RefSlice, mut _3: usize) -> () {
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: T30_RefSlice;
    let mut _7: T30_RefSlice;
    let mut _9: T30_RefSlice;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: T30_RefSlice;
    let mut _13: T30_RefSlice;
    let mut _14: T30_RefSlice;
    let mut _15: ();
    let mut _16: T47_generated_5515cc7a453fbe40;
    let mut _17: T47_generated_5515cc7a453fbe40;
    let mut _18: T47_generated_5515cc7a453fbe40;
    let mut _19: T47_generated_5515cc7a453fbe40;
    let mut _20: *mut u8;
    let mut _22: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
            _5 = (&raw mut storage).cast::<u8>();
            {
                let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
                _10 = (&raw mut storage).cast::<u8>();
                {
                    let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
                    _11 = (&raw mut storage).cast::<u8>();
                    _22 = _2.f1;
                    _20 = _2.f0;
                    _6 = T30_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _16 = f303_split_at(_6, _3);
                    _5.cast::<T47_generated_5515cc7a453fbe40>().write(_16);
                    _22 = _5.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
                    _20 = rt::non_null(_5.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
                    _7 = T30_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _17 = f303_split_at(_7, 1usize);
                    _4.cast::<T47_generated_5515cc7a453fbe40>().write(_17);
                    _22 = _0.f1;
                    _20 = _0.f0;
                    _12 = T30_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _18 = f303_split_at(_12, _1);
                    _11.cast::<T47_generated_5515cc7a453fbe40>().write(_18);
                    _22 = _11.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
                    _20 = rt::non_null(_11.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
                    _13 = T30_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _19 = f303_split_at(_13, 1usize);
                    _10.cast::<T47_generated_5515cc7a453fbe40>().write(_19);
                    _22 = _10.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                    _20 = rt::non_null(_10.cast::<*mut u8>().read());
                    _14 = T30_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _22 = _4.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                    _20 = rt::non_null(_4.cast::<*mut u8>().read());
                    _9 = T30_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _15 = f535_move_from(_9, _14);
                }
            }
        }
    }
    return ();
}

/// `std::collections::btree_map::node::impl-Node-K-V-2::merge_children<u64, usize, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>>`
pub unsafe fn f472_merge_children(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: T35_generated_5515cc7a453fbe40;
    let mut _3: T5_Node;
    let mut _4: *mut u8;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: T82_Location;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: ();
    _4 = _0;
    _2 = f401_remove_seldom(_4, _1);
    _7 = rt::Int::add(_1, 1usize);
    _6 = _0.wrapping_add(const { rt::pick(12, 16) });
    _8 = T82_Location::v0();
    _3 = f515_remove(_6, _7, _8);
    _10 = _0.wrapping_add(const { rt::pick(12, 16) });
    _9 = f90_at(_10, _1);
    _11 = _9;
    _12 = f537_merge(_11, _2, _3);
    return ();
}

/// `core::mem::replace<u64>`
#[inline]
pub unsafe fn f474_replace(mut _0: *mut u8, mut _1: u64) -> u64 {
    let mut _2: u64;
    let mut _3: *mut u8;
    let mut _4: u64;
    let mut _5: *mut u8;
    let mut _6: ();
    _3 = _0;
    _5 = _3;
    _4 = _5.cast::<u64>().read();
    _3.cast::<u64>().write(_1);
    _6 = ();
    _2 = _4;
    return _2;
}

/// `std::collections::ord_key::impl-OrdQuery-for-q-T::cmp_at<usize, impl core::cmp::scalars::impl-Ord-for-usize>`
#[inline]
pub unsafe fn f478_cmp_at(mut _0: *mut u8, mut _1: *mut u8) -> T79_Ordering {
    let mut _2: T79_Ordering;
    _2 = f479_cmp(_0, _1);
    return _2;
}

/// `core::cmp::scalars::impl-Ord-for-usize::cmp`
#[inline]
pub unsafe fn f479_cmp(mut _0: *mut u8, mut _1: *mut u8) -> T79_Ordering {
    let mut _2: T79_Ordering;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: T79_Ordering;
    let mut _6: T75_generated_5515cc7a453fbe40;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: bool;
    let mut _10: bool;
    _7 = _0.cast::<usize>().read();
    _8 = _1.cast::<usize>().read();
    _6 = T75_generated_5515cc7a453fbe40 { f0: _7, f1: _8 };
    _3 = _6.f0;
    _4 = _6.f1;
    _9 = _3 < _4;
    if _9 {
        _5 = T79_Ordering::v0();
    } else {
        _5 = T79_Ordering::v2();
    }
    _10 = _3 == _4;
    if _10 {
        _2 = T79_Ordering::v1();
    } else {
        _2 = _5;
    }
    return _2;
}

/// `std::collections::btree_map::room::checked`
#[inline(always)]
pub unsafe fn f480_checked(mut _0: usize) -> u16 {
    let mut _1: u16;
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: T71_generated_7f443bcd057b90f4;
    _3 = 65535u16 as usize;
    _2 = _0 > _3;
    if _2 {
        _4 = f201_out_of_memory();
        rt::unreachable();
    }
    _1 = rt::exact!(_0, usize, u16);
    return _1;
}

/// `std::collections::btree_map::block::impl-Block-K-V::new<usize, demos_follower::Place>`
#[inline]
pub unsafe fn f481_new(mut _0: usize) -> T7_Block {
    let mut _1: T7_Block;
    let mut _2: T7_Block;
    let mut _3: bool;
    let mut _4: T91_generated_5515cc7a453fbe40;
    let mut _5: bool;
    let mut _6: T71_generated_7f443bcd057b90f4;
    _4 = f353_try_new(_0);
    _2 = _4.f0;
    _3 = _4.f1;
    _5 = !_3;
    if _5 {
        _6 = f201_out_of_memory();
        rt::unreachable();
    }
    _1 = _2;
    return _1;
}

/// `std::collections::btree_map::room::reserve<usize, demos_follower::Place>`
#[inline(always)]
pub unsafe fn f482_reserve(mut _0: *mut u8, mut _1: *mut u8, mut _2: *mut u8, mut _3: *mut u8, mut _4: usize, mut _5: usize) -> () {
    let mut _6: bool;
    let mut _7: bool;
    let mut _9: *mut u8;
    let mut _11: *mut u8;
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    let mut _15: T71_generated_7f443bcd057b90f4;
    _14 = _3;
    _9 = _0;
    _11 = _1;
    _13 = _2;
    _7 = f244_try_reserve(_9, _11, _13, _14, _4, _5);
    _6 = !_7;
    if _6 {
        _15 = f201_out_of_memory();
        rt::unreachable();
    }
    return ();
}

/// `alloc::alloc::allocate<std::collections::btree_map::node::Node<usize, demos_follower::Place>>`
/// `alloc::alloc::allocate<std::collections::btree_map::node::Node<u64, usize>>`
pub unsafe fn f483_allocate(mut _0: usize) -> *mut u8 {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: usize;
    let mut _4: usize;
    _3 = f538_checked_size(_0);
    _4 = align_of::<T5_Node>();
    _2 = f539_allocate_bytes(_3, _4);
    _1 = _2;
    return _1;
}

/// `alloc::vec::shifting::impl-Vec-T-A::move_tail_to<std::collections::btree_map::node::Node<usize, demos_follower::Place>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::shifting::impl-Vec-T-A::move_tail_to<std::collections::btree_map::node::Node<u64, usize>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f484_move_tail_to(mut _0: *mut u8, mut _1: usize, mut _2: *mut u8) -> () {
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _11: ();
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    let mut _15: *mut u8;
    let mut _16: *mut u8;
    let mut _17: ();
    let mut _18: usize;
    _5 = _0;
    _3 = _5;
    _6 = _2;
    _4 = _6;
    _9 = _3.wrapping_add(const { rt::pick(8, 16) }).cast::<usize>().read();
    _7 = rt::Int::sub(_9, _1);
    _10 = _2.wrapping_add(const { rt::pick(12, 24) });
    _11 = f421_make_room(_4, _10, _7);
    _8 = _4.wrapping_add(const { rt::pick(8, 16) }).cast::<usize>().read();
    _14 = rt::non_null(_3.cast::<*mut u8>().read());
    _13 = f118_slot(_14, _1);
    _12 = _13;
    _16 = rt::non_null(_4.cast::<*mut u8>().read());
    _15 = f118_slot(_16, _8);
    _17 = f540_copy_nonoverlapping(_12, _15, _7);
    _3.wrapping_add(const { rt::pick(8, 16) }).cast::<usize>().write(_1);
    _18 = rt::Int::add(_8, _7);
    _4.wrapping_add(const { rt::pick(8, 16) }).cast::<usize>().write(_18);
    return ();
}

/// `core::panicking::bytes_of`
pub unsafe fn f485_bytes_of(mut _0: *mut u8) -> [u8; 256] {
    let mut _1: [u8; 256];
    let mut _2: *mut u8;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: T105_generated_2ddfb47c19085556;
    let mut _6: [u8; 256];
    let mut _7: [u8; 256];
    let mut _8: bool;
    let mut _9: usize;
    let mut _10: T30_RefSlice;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: usize;
    let mut _14: T30_RefSlice;
    let mut _15: *mut u8;
    let mut _16: *mut u8;
    let mut _17: *mut u8;
    let mut _18: usize;
    let mut _19: u64;
    let mut _20: [u8; 8];
    let mut _23: usize;
    let mut _27: *mut u8;
    {
        let mut storage = core::mem::MaybeUninit::<[u8; 256]>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _6 = [0u8; 256];
        _5 = T105_generated_2ddfb47c19085556 { f0: _6, f1: 0usize, f2: 0usize };
        _7 = _5.f0;
        _2.cast::<[u8; 256]>().write(_7);
        _3 = _5.f1;
        _4 = _5.f2;
        'b0: {
            'l1: loop {
                _8 = _4 < 32usize;
                if _8 {
                    {
                        let mut storage = core::mem::MaybeUninit::<[u8; 8]>::uninit();
                        _17 = (&raw mut storage).cast::<u8>();
                        _12 = _2;
                        _11 = _12;
                        _23 = 256usize;
                        _10 = T30_RefSlice { f0: rt::non_null_field(_11), f1: _23 };
                        _13 = _3;
                        _18 = _4;
                        _27 = _0.cast::<u64>().wrapping_add(_18).cast::<u8>();
                        _19 = _27.cast::<u64>().read();
                        _20 = f541_to_le_bytes(_19);
                        _17.cast::<[u8; 8]>().write(_20);
                        _16 = _17;
                        _15 = _16;
                        _23 = 8usize;
                        _14 = T30_RefSlice { f0: rt::non_null_field(_15), f1: _23 };
                        _9 = f487_append(_10, _13, _14);
                        _3 = _9;
                    }
                    _4 = rt::Int::add(_4, 1usize);
                } else {
                    break 'b0;
                }
            }
        }
        _1 = _2.cast::<[u8; 256]>().read();
    }
    return _1;
}

/// `core::slice::impl-RefSlice-a-T::split_at<u8>`
#[inline]
pub unsafe fn f486_split_at(mut _0: T30_RefSlice, mut _1: usize) -> T47_generated_5515cc7a453fbe40 {
    let mut _2: T47_generated_5515cc7a453fbe40;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: T30_RefSlice;
    let mut _7: T30_RefSlice;
    let mut _8: T30_RefSlice;
    let mut _9: T30_RefSlice;
    let mut _10: *mut u8;
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _14: usize;
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = f542_element(_3, _1);
    _7 = T30_RefSlice { f0: rt::non_null_field(_3), f1: _1 };
    _14 = _7.f1;
    _12 = _7.f0;
    _6 = T30_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
    _10 = _5;
    _11 = rt::Int::sub(_4, _1);
    _9 = T30_RefSlice { f0: rt::non_null_field(_10), f1: _11 };
    _14 = _9.f1;
    _12 = _9.f0;
    _8 = T30_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
    _2 = T47_generated_5515cc7a453fbe40 { f0: _6, f1: _8 };
    return _2;
}

/// `core::panicking::append`
pub unsafe fn f487_append(mut _0: T30_RefSlice, mut _1: usize, mut _2: T30_RefSlice) -> usize {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: bool;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: T30_RefSlice;
    let mut _12: u8;
    let mut _13: usize;
    let mut _14: usize;
    let mut _15: *mut u8;
    let mut _17: usize;
    let mut _21: *mut u8;
    _4 = 0usize;
    'b0: {
        'l1: loop {
            'b2: {
                'b3: {
                    _7 = _4;
                    _8 = f36_len(_2);
                    _5 = _7 < _8;
                    if _5 {
                    } else {
                        break 'b3;
                    }
                    _9 = _1;
                    _17 = _0.f1;
                    _15 = _0.f0;
                    _11 = T30_RefSlice { f0: rt::non_null_field(_15), f1: _17 };
                    _10 = f36_len(_11);
                    _6 = _9 < _10;
                    if _6 {
                    } else {
                        break 'b3;
                    }
                    _13 = _4;
                    _17 = _2.f1;
                    _15 = _2.f0;
                    _17 = rt::Int::sub(_17, _13);
                    _17 = rt::Int::sub(_17, 1usize);
                    _21 = _15.wrapping_add(_13);
                    _12 = _21.read();
                    _14 = _1;
                    _17 = _0.f1;
                    _15 = _0.f0;
                    _17 = rt::Int::sub(_17, _14);
                    _17 = rt::Int::sub(_17, 1usize);
                    _21 = _15.wrapping_add(_14);
                    _21.write(_12);
                    _4 = rt::Int::add(_4, 1usize);
                    _1 = rt::Int::add(_1, 1usize);
                    break 'b2;
                }
                break 'b0;
            }
        }
    }
    _3 = _1;
    return _3;
}

/// `core::panicking::append_number`
pub unsafe fn f488_append_number(mut _0: T30_RefSlice, mut _1: usize, mut _2: u64) -> usize {
    let mut _3: usize;
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: T30_RefSlice;
    let mut _7: T106_generated_5515cc7a453fbe40;
    let mut _8: [u8; 11];
    let mut _9: [u8; 11];
    let mut _10: bool;
    let mut _11: bool;
    let mut _12: bool;
    let mut _13: u8;
    let mut _14: u8;
    let mut _15: u64;
    let mut _16: usize;
    let mut _17: *mut u8;
    let mut _18: *mut u8;
    let mut _20: T30_RefSlice;
    let mut _21: T30_RefSlice;
    let mut _22: *mut u8;
    let mut _23: T30_RefSlice;
    let mut _24: usize;
    let mut _25: T47_generated_5515cc7a453fbe40;
    let mut _26: *mut u8;
    let mut _28: usize;
    let mut _32: *mut u8;
    {
        let mut storage = core::mem::MaybeUninit::<[u8; 11]>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _8 = [58u8; 11];
        _7 = T106_generated_5515cc7a453fbe40 { f0: _8, f1: 11usize };
        _9 = _7.f0;
        _4.cast::<[u8; 11]>().write(_9);
        _5 = _7.f1;
        'b0: {
            'l1: loop {
                'b2: {
                    'b3: {
                        _10 = _5 > 1usize;
                        if _10 {
                        } else {
                            break 'b3;
                        }
                        'b4: {
                            'b5: {
                                _11 = _2 > 0u64;
                                if _11 {
                                } else {
                                    break 'b5;
                                }
                                break 'b4;
                            }
                            _12 = _5 == 11usize;
                            if _12 {
                            } else {
                                break 'b3;
                            }
                        }
                        _5 = rt::Int::sub(_5, 1usize);
                        _15 = rt::Int::rem(_2, 10u64);
                        _14 = rt::exact!(_15, u64, u8);
                        _13 = rt::Int::add(48u8, _14);
                        _16 = _5;
                        _32 = _4.wrapping_add(_16);
                        _32.write(_13);
                        _2 = rt::Int::div(_2, 10u64);
                        break 'b2;
                    }
                    break 'b0;
                }
            }
        }
        _18 = _4;
        _17 = _18;
        _28 = 11usize;
        _6 = T30_RefSlice { f0: rt::non_null_field(_17), f1: _28 };
        {
            let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
            _22 = (&raw mut storage).cast::<u8>();
            _23 = _6;
            _24 = rt::Int::sub(_5, 1usize);
            _25 = f486_split_at(_23, _24);
            _22.cast::<T47_generated_5515cc7a453fbe40>().write(_25);
            _28 = _22.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
            _26 = rt::non_null(_22.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
            _21 = T30_RefSlice { f0: rt::non_null_field(_26), f1: _28 };
            _28 = _0.f1;
            _26 = _0.f0;
            _20 = T30_RefSlice { f0: rt::non_null_field(_26), f1: _28 };
            _3 = f487_append(_20, _1, _21);
        }
    }
    return _3;
}

/// `core::panicking::abort_at::string-0`
pub static S5_string_0: rt::Static<[u8; 8]> = rt::Static::new(unsafe { *b"panicked" });

/// `core::str::impl-RefStr-a::as_bytes`
#[inline]
pub unsafe fn f489_as_bytes(mut _0: T89_RefStr) -> T30_RefSlice {
    let mut _1: *mut u8;
    let mut _2: T30_RefSlice;
    let mut _3: T30_RefSlice;
    let mut _4: *mut u8;
    let mut _6: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T89_RefStr>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T89_RefStr>().write(_0);
        _6 = _1.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
        _4 = rt::non_null(_1.cast::<*mut u8>().read());
        _3 = T30_RefSlice { f0: rt::non_null_field(_4), f1: _6 };
        _6 = _3.f1;
        _4 = _3.f0;
        _2 = T30_RefSlice { f0: rt::non_null_field(_4), f1: _6 };
        return _2;
    }
    rt::unreachable()
}

/// `core::panicking::abort_at::string-1`
pub static S6_string_1: rt::Static<[u8; 2]> = rt::Static::new(unsafe { *b": " });

/// `core::panicking::abort_at::string-2`
pub static S7_string_2: rt::Static<[u8; 4]> = rt::Static::new(unsafe { *b" at " });

/// `core::panicking::abort_at::string-3`
pub static S8_string_3: rt::Static<[u8; 2]> = rt::Static::new(unsafe { *b":\n" });

/// `core::panicking::abort_at::string-4`
pub static S9_string_4: rt::Static<[u8; 1]> = rt::Static::new(unsafe { *b"\n" });

/// `core::panicking::report`
pub unsafe fn f490_report(mut _0: T30_RefSlice) -> T71_generated_7f443bcd057b90f4 {
    let mut _2: isize;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: usize;
    _4 = _0.f0;
    _3 = _4;
    _5 = _0.f1;
    _2 = rt::write(2, _3, _5);
    rt::abort();
}

/// `alloc::vec::buffer::larger_capacity`
pub unsafe fn f491_larger_capacity(mut _0: usize, mut _1: usize, mut _2: usize, mut _3: usize) -> usize {
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: T0_Option;
    let mut _7: T71_generated_7f443bcd057b90f4;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: usize;
    let mut _14: u32;
    'b0: {
        'b1: {
            _6 = f543_checked_add(_0, _2);
            _14 = rt::Enum::variant_of(&_6);
            match _14 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _5 = rt::field::<_, usize>(&_6, 1, const { rt::pick(4, 8) });
            break 'b0;
        }
        _7 = f201_out_of_memory();
        rt::unreachable();
    }
    _9 = f544_saturating_add(_1, _1);
    _8 = f349_max(_5, _9);
    _10 = f348_least_capacity(_3);
    _4 = f349_max(_8, _10);
    return _4;
}

/// `alloc::alloc::impl-Allocator-for-Global::allocate`
#[inline]
pub unsafe fn f492_allocate(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> T94_Result {
    let mut _3: T94_Result;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    _5 = S0_LEDGER.get();
    _4 = _5;
    _3 = f495_take(_1, _2);
    return _3;
}

/// `alloc::alloc::impl-Allocator-for-Global::reallocate`
#[inline]
pub unsafe fn f493_reallocate(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize, mut _4: usize) -> T94_Result {
    let mut _5: T94_Result;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    _7 = S0_LEDGER.get();
    _6 = _7;
    _5 = f545_resize(_1, _2, _3, _4);
    return _5;
}

/// `core::num::unsigned::arithmetic::impl-usize::checked_mul`
#[inline]
pub unsafe fn f494_checked_mul(mut _0: usize, mut _1: usize) -> T0_Option {
    let mut _2: T0_Option;
    let mut _3: usize;
    let mut _4: bool;
    let mut _5: T107_generated_5515cc7a453fbe40;
    _5 = { let pair = _0.overflowing_mul(_1); T107_generated_5515cc7a453fbe40 { f0: pair.0, f1: pair.1 } };
    _3 = _5.f0;
    _4 = _5.f1;
    if _4 {
        _2 = T0_Option::v0();
    } else {
        _2 = T0_Option::v1(_3);
    }
    return _2;
}

/// `alloc::alloc::take`
#[inline]
pub unsafe fn f495_take(mut _0: usize, mut _1: usize) -> T94_Result {
    let mut _2: T94_Result;
    let mut _3: bool;
    let mut _4: T94_Result;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    _3 = _0 == 0usize;
    if _3 {
        _6 = core::ptr::without_provenance_mut::<u8>(0usize);
        _5 = _6.with_addr(_1);
        _4 = T94_Result::v0(_5);
        return _4;
    }
    _2 = f546_extern_allocate(_0, _1);
    return _2;
}

/// `std::collections::btree_map::room::slide_column<usize>`
#[inline(never)]
pub unsafe fn f496_slide_column(mut _0: T30_RefSlice, mut _1: usize, mut _2: usize, mut _3: usize) -> () {
    let mut _4: T30_RefSlice;
    let mut _5: ();
    let mut _6: *mut u8;
    let mut _8: usize;
    _8 = _0.f1;
    _6 = _0.f0;
    _4 = T30_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _5 = f547_move_within(_4, _1, _2, _3);
    return ();
}

/// `std::collections::btree_map::room::slide_column<demos_follower::Place>`
#[inline(never)]
pub unsafe fn f497_slide_column(mut _0: T30_RefSlice, mut _1: usize, mut _2: usize, mut _3: usize) -> () {
    let mut _4: T30_RefSlice;
    let mut _5: ();
    let mut _6: *mut u8;
    let mut _8: usize;
    _8 = _0.f1;
    _6 = _0.f0;
    _4 = T30_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _5 = f548_move_within(_4, _1, _2, _3);
    return ();
}

/// `std::collections::btree_map::room::move_column<usize>`
#[inline(never)]
pub unsafe fn f498_move_column(mut _0: T30_RefSlice, mut _1: T30_RefSlice) -> () {
    let mut _3: T30_RefSlice;
    let mut _4: T30_RefSlice;
    let mut _5: ();
    let mut _6: *mut u8;
    let mut _8: usize;
    _8 = _1.f1;
    _6 = _1.f0;
    _4 = T30_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _8 = _0.f1;
    _6 = _0.f0;
    _3 = T30_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _5 = f509_move_from(_3, _4);
    return ();
}

/// `std::collections::btree_map::room::move_column<demos_follower::Place>`
#[inline(never)]
pub unsafe fn f499_move_column(mut _0: T30_RefSlice, mut _1: T30_RefSlice) -> () {
    let mut _3: T30_RefSlice;
    let mut _4: T30_RefSlice;
    let mut _5: ();
    let mut _6: *mut u8;
    let mut _8: usize;
    _8 = _1.f1;
    _6 = _1.f0;
    _4 = T30_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _8 = _0.f1;
    _6 = _0.f0;
    _3 = T30_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _5 = f514_move_from(_3, _4);
    return ();
}

/// `core::slice::arrays::chunk_at_mut<core::slot::Slot<usize>, 16>`
#[inline]
pub unsafe fn f500_chunk_at_mut(mut _0: T30_RefSlice, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T30_RefSlice;
    let mut _7: T30_RefSlice;
    let mut _8: usize;
    let mut _9: T30_RefSlice;
    let mut _10: T47_generated_5515cc7a453fbe40;
    let mut _11: T47_generated_5515cc7a453fbe40;
    let mut _12: *mut u8;
    let mut _14: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
            _4 = (&raw mut storage).cast::<u8>();
            _14 = _0.f1;
            _12 = _0.f0;
            _5 = T30_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _10 = f266_split_at(_5, _1);
            _4.cast::<T47_generated_5515cc7a453fbe40>().write(_10);
            _8 = 16usize;
            _14 = _4.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
            _12 = rt::non_null(_4.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
            _7 = T30_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _11 = f266_split_at(_7, _8);
            _3.cast::<T47_generated_5515cc7a453fbe40>().write(_11);
            _14 = _3.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
            _12 = rt::non_null(_3.cast::<*mut u8>().read());
            _9 = T30_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _2 = f549_to_mut_array(_9);
        }
    }
    return _2;
}

/// `std::collections::btree_map::shifting::take_all<usize, 16>`
#[inline(always)]
pub unsafe fn f501_take_all(mut _0: *mut u8) -> [T43_Slot; 16] {
    let mut _1: [T43_Slot; 16];
    let mut _2: *mut u8;
    _2 = _0;
    _1 = _2.cast::<[T43_Slot; 16]>().read();
    return _1;
}

/// `core::ops::impl-Drop-for-T-N::drop<core::slot::Slot<usize>, 16, impl core::slot::impl-Drop-for-Slot-T<usize>>`
pub unsafe fn f502_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: bool;
    let mut _7: bool;
    let mut _8: ();
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    _1 = _0;
    _5 = _1;
    _2 = _5;
    _3 = size_of::<T43_Slot>();
    _4 = 16usize;
    _6 = f124_drops_nothing();
    if _6 {
        return ();
    }
    'b0: {
        'l1: loop {
            _7 = _4 != 0usize;
            if _7 {
                _14 = _2;
                _8 = f35_drop(_14);
                _10 = _2;
                _13 = _2;
                _12 = _13.addr();
                _11 = rt::Int::add(_12, _3);
                _9 = _10.with_addr(_11);
                _2 = _9;
                _4 = rt::Int::sub(_4, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `core::slice::arrays::chunk_at_mut<core::slot::Slot<demos_follower::Place>, 16>`
#[inline]
pub unsafe fn f503_chunk_at_mut(mut _0: T30_RefSlice, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T30_RefSlice;
    let mut _7: T30_RefSlice;
    let mut _8: usize;
    let mut _9: T30_RefSlice;
    let mut _10: T47_generated_5515cc7a453fbe40;
    let mut _11: T47_generated_5515cc7a453fbe40;
    let mut _12: *mut u8;
    let mut _14: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
            _4 = (&raw mut storage).cast::<u8>();
            _14 = _0.f1;
            _12 = _0.f0;
            _5 = T30_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _10 = f441_split_at_mut(_5, _1);
            _4.cast::<T47_generated_5515cc7a453fbe40>().write(_10);
            _8 = 16usize;
            _14 = _4.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
            _12 = rt::non_null(_4.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
            _7 = T30_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _11 = f441_split_at_mut(_7, _8);
            _3.cast::<T47_generated_5515cc7a453fbe40>().write(_11);
            _14 = _3.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
            _12 = rt::non_null(_3.cast::<*mut u8>().read());
            _9 = T30_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _2 = f549_to_mut_array(_9);
        }
    }
    return _2;
}

/// `std::collections::btree_map::shifting::take_all<demos_follower::Place, 16>`
#[inline(always)]
pub unsafe fn f504_take_all(mut _0: *mut u8) -> [T44_Slot; 16] {
    let mut _1: [T44_Slot; 16];
    let mut _2: *mut u8;
    _2 = _0;
    _1 = _2.cast::<[T44_Slot; 16]>().read();
    return _1;
}

/// `core::ops::impl-Drop-for-T-N::drop<core::slot::Slot<demos_follower::Place>, 16, impl core::slot::impl-Drop-for-Slot-T<demos_follower::Place>>`
pub unsafe fn f505_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: bool;
    let mut _7: bool;
    let mut _8: ();
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    _1 = _0;
    _5 = _1;
    _2 = _5;
    _3 = size_of::<T44_Slot>();
    _4 = 16usize;
    _6 = f124_drops_nothing();
    if _6 {
        return ();
    }
    'b0: {
        'l1: loop {
            _7 = _4 != 0usize;
            if _7 {
                _14 = _2;
                _8 = f35_drop(_14);
                _10 = _2;
                _13 = _2;
                _12 = _13.addr();
                _11 = rt::Int::add(_12, _3);
                _9 = _10.with_addr(_11);
                _2 = _9;
                _4 = rt::Int::sub(_4, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `core::slice::arrays::chunk_at_mut<core::slot::Slot<usize>, 1>`
#[inline]
pub unsafe fn f506_chunk_at_mut(mut _0: T30_RefSlice, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T30_RefSlice;
    let mut _7: T30_RefSlice;
    let mut _8: usize;
    let mut _9: T30_RefSlice;
    let mut _10: T47_generated_5515cc7a453fbe40;
    let mut _11: T47_generated_5515cc7a453fbe40;
    let mut _12: *mut u8;
    let mut _14: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
            _4 = (&raw mut storage).cast::<u8>();
            _14 = _0.f1;
            _12 = _0.f0;
            _5 = T30_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _10 = f266_split_at(_5, _1);
            _4.cast::<T47_generated_5515cc7a453fbe40>().write(_10);
            _8 = 1usize;
            _14 = _4.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
            _12 = rt::non_null(_4.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
            _7 = T30_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _11 = f266_split_at(_7, _8);
            _3.cast::<T47_generated_5515cc7a453fbe40>().write(_11);
            _14 = _3.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
            _12 = rt::non_null(_3.cast::<*mut u8>().read());
            _9 = T30_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _2 = f549_to_mut_array(_9);
        }
    }
    return _2;
}

/// `std::collections::btree_map::shifting::take_all<usize, 1>`
#[inline(always)]
pub unsafe fn f507_take_all(mut _0: *mut u8) -> [T43_Slot; 1] {
    let mut _1: [T43_Slot; 1];
    let mut _2: *mut u8;
    _2 = _0;
    _1 = _2.cast::<[T43_Slot; 1]>().read();
    return _1;
}

/// `core::ops::impl-Drop-for-T-N::drop<core::slot::Slot<usize>, 1, impl core::slot::impl-Drop-for-Slot-T<usize>>`
pub unsafe fn f508_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: bool;
    let mut _7: bool;
    let mut _8: ();
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    _1 = _0;
    _5 = _1;
    _2 = _5;
    _3 = size_of::<T43_Slot>();
    _4 = 1usize;
    _6 = f124_drops_nothing();
    if _6 {
        return ();
    }
    'b0: {
        'l1: loop {
            _7 = _4 != 0usize;
            if _7 {
                _14 = _2;
                _8 = f35_drop(_14);
                _10 = _2;
                _13 = _2;
                _12 = _13.addr();
                _11 = rt::Int::add(_12, _3);
                _9 = _10.with_addr(_11);
                _2 = _9;
                _4 = rt::Int::sub(_4, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `core::slice::slots::move_from<usize>`
#[inline]
pub unsafe fn f509_move_from(mut _0: T30_RefSlice, mut _1: T30_RefSlice) -> () {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: ();
    _2 = _0.f0;
    _3 = _1.f0;
    _4 = _1.f1;
    _5 = _2;
    _6 = _3;
    _8 = size_of::<T43_Slot>();
    _7 = rt::Int::mul(_4, _8);
    _9 = rt::copy_bytes_nonoverlapping(_6, _5, _7);
    return ();
}

/// `core::slice::arrays::chunk_at_mut<core::slot::Slot<demos_follower::Place>, 1>`
#[inline]
pub unsafe fn f510_chunk_at_mut(mut _0: T30_RefSlice, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T30_RefSlice;
    let mut _7: T30_RefSlice;
    let mut _8: usize;
    let mut _9: T30_RefSlice;
    let mut _10: T47_generated_5515cc7a453fbe40;
    let mut _11: T47_generated_5515cc7a453fbe40;
    let mut _12: *mut u8;
    let mut _14: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
            _4 = (&raw mut storage).cast::<u8>();
            _14 = _0.f1;
            _12 = _0.f0;
            _5 = T30_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _10 = f441_split_at_mut(_5, _1);
            _4.cast::<T47_generated_5515cc7a453fbe40>().write(_10);
            _8 = 1usize;
            _14 = _4.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
            _12 = rt::non_null(_4.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
            _7 = T30_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _11 = f441_split_at_mut(_7, _8);
            _3.cast::<T47_generated_5515cc7a453fbe40>().write(_11);
            _14 = _3.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
            _12 = rt::non_null(_3.cast::<*mut u8>().read());
            _9 = T30_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _2 = f549_to_mut_array(_9);
        }
    }
    return _2;
}

/// `std::collections::btree_map::shifting::take_all<demos_follower::Place, 1>`
#[inline(always)]
pub unsafe fn f511_take_all(mut _0: *mut u8) -> [T44_Slot; 1] {
    let mut _1: [T44_Slot; 1];
    let mut _2: *mut u8;
    _2 = _0;
    _1 = _2.cast::<[T44_Slot; 1]>().read();
    return _1;
}

/// `core::ops::impl-Drop-for-T-N::drop<core::slot::Slot<demos_follower::Place>, 1, impl core::slot::impl-Drop-for-Slot-T<demos_follower::Place>>`
pub unsafe fn f512_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: bool;
    let mut _7: bool;
    let mut _8: ();
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    _1 = _0;
    _5 = _1;
    _2 = _5;
    _3 = size_of::<T44_Slot>();
    _4 = 1usize;
    _6 = f124_drops_nothing();
    if _6 {
        return ();
    }
    'b0: {
        'l1: loop {
            _7 = _4 != 0usize;
            if _7 {
                _14 = _2;
                _8 = f35_drop(_14);
                _10 = _2;
                _13 = _2;
                _12 = _13.addr();
                _11 = rt::Int::add(_12, _3);
                _9 = _10.with_addr(_11);
                _2 = _9;
                _4 = rt::Int::sub(_4, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `core::slice::element<core::slot::Slot<demos_follower::Place>>`
#[inline]
pub unsafe fn f513_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: *mut u8;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T44_Slot>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _8 = _3.with_addr(_4);
    _2 = _8;
    return _2;
}

/// `core::slice::slots::move_from<demos_follower::Place>`
#[inline]
pub unsafe fn f514_move_from(mut _0: T30_RefSlice, mut _1: T30_RefSlice) -> () {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: ();
    _2 = _0.f0;
    _3 = _1.f0;
    _4 = _1.f1;
    _5 = _2;
    _6 = _3;
    _8 = size_of::<T44_Slot>();
    _7 = rt::Int::mul(_4, _8);
    _9 = rt::copy_bytes_nonoverlapping(_6, _5, _7);
    return ();
}

/// `alloc::vec::editing::impl-Vec-T-A::remove<std::collections::btree_map::node::Node<usize, demos_follower::Place>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::editing::impl-Vec-T-A::remove<std::collections::btree_map::node::Node<u64, usize>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f515_remove(mut _0: *mut u8, mut _1: usize, mut _2: T82_Location) -> T5_Node {
    let mut _3: T5_Node;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: T89_RefStr;
    let mut _8: *mut u8;
    let mut _9: T30_RefSlice;
    let mut _10: T71_generated_7f443bcd057b90f4;
    let mut _11: *mut u8;
    let mut _14: usize;
    _6 = _0;
    _5 = f88_len(_6);
    _4 = _5 <= _1;
    if _4 {
        _8 = S10_string_0.get();
        _14 = 19usize;
        _9 = T30_RefSlice { f0: rt::non_null_field(_8), f1: _14 };
        _7 = T89_RefStr { f0: _9 };
        _10 = f346_abort(_7, _2);
        rt::unreachable();
    }
    _11 = _0;
    _3 = f557_remove_at(_11, _1);
    return _3;
}

/// `std::collections::btree_map::node::impl-Node-K-V-2::merge<usize, demos_follower::Place, impl core::ops::impl-Drop-for-T<usize>, impl demos_follower::Place::impl-Drop>`
pub unsafe fn f516_merge(mut _0: *mut u8, mut _1: T50_generated_5515cc7a453fbe40, mut _2: T5_Node) -> () {
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T6_Row;
    let mut _6: T8_Vec;
    let mut _8: *mut u8;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _11: T50_generated_5515cc7a453fbe40;
    let mut _12: ();
    let mut _14: *mut u8;
    let mut _15: *mut u8;
    let mut _16: ();
    let mut _18: *mut u8;
    let mut _19: *mut u8;
    let mut _20: ();
    let mut _21: *mut u8;
    let mut _25: ();
    {
        let mut storage = core::mem::MaybeUninit::<T6_Row>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T8_Vec>::uninit();
            _4 = (&raw mut storage).cast::<u8>();
            _5 = _2.f0;
            _3.cast::<T6_Row>().write(_5);
            _6 = _2.f1;
            _4.cast::<T8_Vec>().write(_6);
            _10 = _0;
            _9 = f91_len(_10);
            _11 = _1;
            _8 = _0;
            _12 = f234_insert_seldom(_8, _9, _11);
            _15 = _3;
            _14 = _0;
            _16 = f558_append(_14, _15);
            _19 = _4;
            _18 = _0.wrapping_add(const { rt::pick(12, 16) });
            _20 = f559_append(_18, _19);
            _21 = _4;
            _25 = f132_drop(_21);
            _21 = _3;
            _25 = f130_drop(_21);
        }
    }
    return ();
}

/// `core::cmp::scalars::impl-Ord-for-u64::cmp`
#[inline]
pub unsafe fn f517_cmp(mut _0: *mut u8, mut _1: *mut u8) -> T79_Ordering {
    let mut _2: T79_Ordering;
    let mut _3: u64;
    let mut _4: u64;
    let mut _5: T79_Ordering;
    let mut _6: T108_generated_5515cc7a453fbe40;
    let mut _7: u64;
    let mut _8: u64;
    let mut _9: bool;
    let mut _10: bool;
    _7 = _0.cast::<u64>().read();
    _8 = _1.cast::<u64>().read();
    _6 = T108_generated_5515cc7a453fbe40 { f0: _7, f1: _8 };
    _3 = _6.f0;
    _4 = _6.f1;
    _9 = _3 < _4;
    if _9 {
        _5 = T79_Ordering::v0();
    } else {
        _5 = T79_Ordering::v2();
    }
    _10 = _3 == _4;
    if _10 {
        _2 = T79_Ordering::v1();
    } else {
        _2 = _5;
    }
    return _2;
}

#[cfg(target_pointer_width = "32")]
pub use self::f287_size_of as f518_size_of;
#[cfg(target_pointer_width = "64")]
/// `core::mem::size_of<core::option::Option<u64>>`
#[inline]
pub unsafe fn f518_size_of() -> usize {
    let mut _0: usize;
    _0 = size_of::<T41_Option>();
    return _0;
}

#[cfg(target_pointer_width = "32")]
pub use self::f287_size_of as f519_size_of;
#[cfg(target_pointer_width = "64")]
/// `core::mem::size_of<core::option::Option<core::option::Option<u64>>>`
#[inline]
pub unsafe fn f519_size_of() -> usize {
    let mut _0: usize;
    _0 = size_of::<T109_Option>();
    return _0;
}

/// `std::collections::btree_map::block::impl-Block-K-V::new<u64, usize>`
#[inline]
pub unsafe fn f520_new(mut _0: usize) -> T7_Block {
    let mut _1: T7_Block;
    let mut _2: T7_Block;
    let mut _3: bool;
    let mut _4: T91_generated_5515cc7a453fbe40;
    let mut _5: bool;
    let mut _6: T71_generated_7f443bcd057b90f4;
    _4 = f388_try_new(_0);
    _2 = _4.f0;
    _3 = _4.f1;
    _5 = !_3;
    if _5 {
        _6 = f201_out_of_memory();
        rt::unreachable();
    }
    _1 = _2;
    return _1;
}

/// `std::collections::btree_map::room::reserve<u64, usize>`
#[inline(always)]
pub unsafe fn f521_reserve(mut _0: *mut u8, mut _1: *mut u8, mut _2: *mut u8, mut _3: *mut u8, mut _4: usize, mut _5: usize) -> () {
    let mut _6: bool;
    let mut _7: bool;
    let mut _9: *mut u8;
    let mut _11: *mut u8;
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    let mut _15: T71_generated_7f443bcd057b90f4;
    _14 = _3;
    _9 = _0;
    _11 = _1;
    _13 = _2;
    _7 = f259_try_reserve(_9, _11, _13, _14, _4, _5);
    _6 = !_7;
    if _6 {
        _15 = f201_out_of_memory();
        rt::unreachable();
    }
    return ();
}

/// `std::collections::btree_map::room::slide_column<u64>`
#[inline(never)]
pub unsafe fn f524_slide_column(mut _0: T30_RefSlice, mut _1: usize, mut _2: usize, mut _3: usize) -> () {
    let mut _4: T30_RefSlice;
    let mut _5: ();
    let mut _6: *mut u8;
    let mut _8: usize;
    _8 = _0.f1;
    _6 = _0.f0;
    _4 = T30_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _5 = f562_move_within(_4, _1, _2, _3);
    return ();
}

/// `std::collections::btree_map::room::move_column<u64>`
#[inline(never)]
pub unsafe fn f525_move_column(mut _0: T30_RefSlice, mut _1: T30_RefSlice) -> () {
    let mut _3: T30_RefSlice;
    let mut _4: T30_RefSlice;
    let mut _5: ();
    let mut _6: *mut u8;
    let mut _8: usize;
    _8 = _1.f1;
    _6 = _1.f0;
    _4 = T30_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _8 = _0.f1;
    _6 = _0.f0;
    _3 = T30_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _5 = f535_move_from(_3, _4);
    return ();
}

/// `core::slice::arrays::chunk_at_mut<core::slot::Slot<u64>, 16>`
#[inline]
pub unsafe fn f526_chunk_at_mut(mut _0: T30_RefSlice, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T30_RefSlice;
    let mut _7: T30_RefSlice;
    let mut _8: usize;
    let mut _9: T30_RefSlice;
    let mut _10: T47_generated_5515cc7a453fbe40;
    let mut _11: T47_generated_5515cc7a453fbe40;
    let mut _12: *mut u8;
    let mut _14: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
            _4 = (&raw mut storage).cast::<u8>();
            _14 = _0.f1;
            _12 = _0.f0;
            _5 = T30_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _10 = f303_split_at(_5, _1);
            _4.cast::<T47_generated_5515cc7a453fbe40>().write(_10);
            _8 = 16usize;
            _14 = _4.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
            _12 = rt::non_null(_4.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
            _7 = T30_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _11 = f303_split_at(_7, _8);
            _3.cast::<T47_generated_5515cc7a453fbe40>().write(_11);
            _14 = _3.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
            _12 = rt::non_null(_3.cast::<*mut u8>().read());
            _9 = T30_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _2 = f549_to_mut_array(_9);
        }
    }
    return _2;
}

/// `std::collections::btree_map::shifting::take_all<u64, 16>`
#[inline(always)]
pub unsafe fn f527_take_all(mut _0: *mut u8) -> [T52_Slot; 16] {
    let mut _1: [T52_Slot; 16];
    let mut _2: *mut u8;
    _2 = _0;
    _1 = _2.cast::<[T52_Slot; 16]>().read();
    return _1;
}

/// `core::ops::impl-Drop-for-T-N::drop<core::slot::Slot<u64>, 16, impl core::slot::impl-Drop-for-Slot-T<u64>>`
pub unsafe fn f528_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: bool;
    let mut _7: bool;
    let mut _8: ();
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    _1 = _0;
    _5 = _1;
    _2 = _5;
    _3 = size_of::<T52_Slot>();
    _4 = 16usize;
    _6 = f124_drops_nothing();
    if _6 {
        return ();
    }
    'b0: {
        'l1: loop {
            _7 = _4 != 0usize;
            if _7 {
                _14 = _2;
                _8 = f35_drop(_14);
                _10 = _2;
                _13 = _2;
                _12 = _13.addr();
                _11 = rt::Int::add(_12, _3);
                _9 = _10.with_addr(_11);
                _2 = _9;
                _4 = rt::Int::sub(_4, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `std::collections::ord_key::against<u64, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>>`
#[inline]
pub unsafe fn f529_against(mut _0: *mut u8, mut _1: *mut u8) -> T79_Ordering {
    let mut _2: T79_Ordering;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    _3 = _0;
    _4 = f93_get(_1);
    _2 = f567_cmp_at(_3, _4);
    return _2;
}

/// `std::collections::btree_map::search::quarter<u64, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<u64, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>>>`
#[inline(always)]
pub unsafe fn f530_quarter(mut _0: T30_RefSlice, mut _1: usize, mut _2: usize, mut _3: T7_Block) -> usize {
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: T30_RefSlice;
    let mut _8: usize;
    let mut _9: T30_RefSlice;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: T30_RefSlice;
    let mut _13: usize;
    let mut _14: usize;
    let mut _15: *mut u8;
    let mut _17: usize;
    _17 = _0.f1;
    _15 = _0.f0;
    _7 = T30_RefSlice { f0: rt::non_null_field(_15), f1: _17 };
    _8 = rt::Int::add(_1, _2);
    _5 = f531_pick(_7, _1, _8, _3);
    _17 = _0.f1;
    _15 = _0.f0;
    _9 = T30_RefSlice { f0: rt::non_null_field(_15), f1: _17 };
    _11 = rt::Int::mul(2usize, _2);
    _10 = rt::Int::add(_1, _11);
    _6 = f531_pick(_9, _5, _10, _3);
    _17 = _0.f1;
    _15 = _0.f0;
    _12 = T30_RefSlice { f0: rt::non_null_field(_15), f1: _17 };
    _14 = rt::Int::mul(3usize, _2);
    _13 = rt::Int::add(_1, _14);
    _4 = f531_pick(_12, _6, _13, _3);
    return _4;
}

/// `std::collections::btree_map::search::pick<u64, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<u64, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>>>`
#[inline(always)]
pub unsafe fn f531_pick(mut _0: T30_RefSlice, mut _1: usize, mut _2: usize, mut _3: T7_Block) -> usize {
    let mut _4: usize;
    let mut _5: bool;
    let mut _6: T79_Ordering;
    let mut _7: T30_RefSlice;
    let mut _8: *mut u8;
    let mut _10: usize;
    _10 = _0.f1;
    _8 = _0.f0;
    _7 = T30_RefSlice { f0: rt::non_null_field(_8), f1: _10 };
    _6 = f394_probe(_7, _2, _3);
    _5 = f276_is_lt(_6);
    if _5 {
        _4 = _1;
    } else {
        _4 = _2;
    }
    return _4;
}

/// `core::slice::arrays::chunk_at_mut<core::slot::Slot<u64>, 1>`
#[inline]
pub unsafe fn f532_chunk_at_mut(mut _0: T30_RefSlice, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T30_RefSlice;
    let mut _7: T30_RefSlice;
    let mut _8: usize;
    let mut _9: T30_RefSlice;
    let mut _10: T47_generated_5515cc7a453fbe40;
    let mut _11: T47_generated_5515cc7a453fbe40;
    let mut _12: *mut u8;
    let mut _14: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T47_generated_5515cc7a453fbe40>::uninit();
            _4 = (&raw mut storage).cast::<u8>();
            _14 = _0.f1;
            _12 = _0.f0;
            _5 = T30_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _10 = f303_split_at(_5, _1);
            _4.cast::<T47_generated_5515cc7a453fbe40>().write(_10);
            _8 = 1usize;
            _14 = _4.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
            _12 = rt::non_null(_4.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
            _7 = T30_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _11 = f303_split_at(_7, _8);
            _3.cast::<T47_generated_5515cc7a453fbe40>().write(_11);
            _14 = _3.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
            _12 = rt::non_null(_3.cast::<*mut u8>().read());
            _9 = T30_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _2 = f549_to_mut_array(_9);
        }
    }
    return _2;
}

/// `std::collections::btree_map::shifting::take_all<u64, 1>`
#[inline(always)]
pub unsafe fn f533_take_all(mut _0: *mut u8) -> [T52_Slot; 1] {
    let mut _1: [T52_Slot; 1];
    let mut _2: *mut u8;
    _2 = _0;
    _1 = _2.cast::<[T52_Slot; 1]>().read();
    return _1;
}

/// `core::ops::impl-Drop-for-T-N::drop<core::slot::Slot<u64>, 1, impl core::slot::impl-Drop-for-Slot-T<u64>>`
pub unsafe fn f534_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: bool;
    let mut _7: bool;
    let mut _8: ();
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    _1 = _0;
    _5 = _1;
    _2 = _5;
    _3 = size_of::<T52_Slot>();
    _4 = 1usize;
    _6 = f124_drops_nothing();
    if _6 {
        return ();
    }
    'b0: {
        'l1: loop {
            _7 = _4 != 0usize;
            if _7 {
                _14 = _2;
                _8 = f35_drop(_14);
                _10 = _2;
                _13 = _2;
                _12 = _13.addr();
                _11 = rt::Int::add(_12, _3);
                _9 = _10.with_addr(_11);
                _2 = _9;
                _4 = rt::Int::sub(_4, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `core::slice::slots::move_from<u64>`
#[inline]
pub unsafe fn f535_move_from(mut _0: T30_RefSlice, mut _1: T30_RefSlice) -> () {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: ();
    _2 = _0.f0;
    _3 = _1.f0;
    _4 = _1.f1;
    _5 = _2;
    _6 = _3;
    _8 = size_of::<T52_Slot>();
    _7 = rt::Int::mul(_4, _8);
    _9 = rt::copy_bytes_nonoverlapping(_6, _5, _7);
    return ();
}

/// `std::collections::btree_map::node::impl-Node-K-V-2::merge<u64, usize, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>>`
pub unsafe fn f537_merge(mut _0: *mut u8, mut _1: T35_generated_5515cc7a453fbe40, mut _2: T5_Node) -> () {
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T6_Row;
    let mut _6: T8_Vec;
    let mut _8: *mut u8;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _11: T35_generated_5515cc7a453fbe40;
    let mut _12: ();
    let mut _14: *mut u8;
    let mut _15: *mut u8;
    let mut _16: ();
    let mut _18: *mut u8;
    let mut _19: *mut u8;
    let mut _20: ();
    let mut _21: *mut u8;
    let mut _25: ();
    {
        let mut storage = core::mem::MaybeUninit::<T6_Row>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T8_Vec>::uninit();
            _4 = (&raw mut storage).cast::<u8>();
            _5 = _2.f0;
            _3.cast::<T6_Row>().write(_5);
            _6 = _2.f1;
            _4.cast::<T8_Vec>().write(_6);
            _10 = _0;
            _9 = f91_len(_10);
            _11 = _1;
            _8 = _0;
            _12 = f252_insert_seldom(_8, _9, _11);
            _15 = _3;
            _14 = _0;
            _16 = f570_append(_14, _15);
            _19 = _4;
            _18 = _0.wrapping_add(const { rt::pick(12, 16) });
            _20 = f559_append(_18, _19);
            _21 = _4;
            _25 = f140_drop(_21);
            _21 = _3;
            _25 = f138_drop(_21);
        }
    }
    return ();
}

/// `alloc::alloc::checked_size<std::collections::btree_map::node::Node<usize, demos_follower::Place>>`
/// `alloc::alloc::checked_size<std::collections::btree_map::node::Node<u64, usize>>`
pub unsafe fn f538_checked_size(mut _0: usize) -> usize {
    let mut _1: usize;
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: T71_generated_7f443bcd057b90f4;
    let mut _5: usize;
    _3 = f572_max_count();
    _2 = _0 > _3;
    if _2 {
        _4 = f201_out_of_memory();
        rt::unreachable();
    }
    _5 = size_of::<T5_Node>();
    _1 = rt::Int::mul(_0, _5);
    return _1;
}

/// `alloc::alloc::allocate_bytes`
#[inline]
pub unsafe fn f539_allocate_bytes(mut _0: usize, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T94_Result;
    let mut _6: *mut u8;
    let mut _7: T71_generated_7f443bcd057b90f4;
    let mut _11: u32;
    _4 = S0_LEDGER.get();
    _3 = _4;
    _5 = f495_take(_0, _1);
    _11 = rt::Enum::variant_of(&_5);
    match _11 as u32 {
        0 => {
            _6 = rt::field::<_, *mut u8>(&_5, 0, const { rt::pick(4, 8) });
            _2 = _6;
        }
        1 => {
            _7 = f201_out_of_memory();
            rt::unreachable();
        }
        _ => {
            rt::unreachable();
        }
    }
    return _2;
}

/// `core::ptr::copy_nonoverlapping<std::collections::btree_map::node::Node<usize, demos_follower::Place>>`
/// `core::ptr::copy_nonoverlapping<std::collections::btree_map::node::Node<u64, usize>>`
#[inline]
pub unsafe fn f540_copy_nonoverlapping(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: ();
    _4 = size_of::<T5_Node>();
    _3 = rt::Int::mul(_2, _4);
    _5 = rt::copy_bytes_nonoverlapping(_0, _1, _3);
    return ();
}

/// `core::num::bits::impl-u64-3::to_le_bytes`
#[inline]
pub unsafe fn f541_to_le_bytes(mut _0: u64) -> [u8; 8] {
    let mut _1: [u8; 8];
    let mut _2: *mut u8;
    let mut _3: [u8; 8];
    let mut _4: bool;
    let mut _5: u16;
    let mut _6: *mut u8;
    {
        let mut storage = core::mem::MaybeUninit::<[u8; 8]>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _3 = [0u8; 8];
        _2.cast::<[u8; 8]>().write(_3);
        _6 = _2;
        _5 = f573_store_u64(_6, _0);
        _4 = _5 == 1u16;
        if _4 {
            _1 = _2.cast::<[u8; 8]>().read();
        } else {
            _1 = f574_scatter(_0);
        }
    }
    return _1;
}

/// `core::slice::element<u8>`
#[inline]
pub unsafe fn f542_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: *mut u8;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<u8>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _8 = _3.with_addr(_4);
    _2 = _8;
    return _2;
}

/// `core::num::unsigned::arithmetic::impl-usize::checked_add`
#[inline]
pub unsafe fn f543_checked_add(mut _0: usize, mut _1: usize) -> T0_Option {
    let mut _2: T0_Option;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: usize;
    _4 = !_0;
    _3 = _1 > _4;
    if _3 {
        _2 = T0_Option::v0();
    } else {
        _5 = rt::Int::add(_0, _1);
        _2 = T0_Option::v1(_5);
    }
    return _2;
}

/// `core::num::unsigned::arithmetic::impl-usize::saturating_add`
#[inline]
pub unsafe fn f544_saturating_add(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize;
    _2 = _0.saturating_add(_1);
    return _2;
}

/// `alloc::alloc::resize`
#[inline]
pub unsafe fn f545_resize(mut _0: *mut u8, mut _1: usize, mut _2: usize, mut _3: usize) -> T94_Result {
    let mut _4: T94_Result;
    let mut _5: bool;
    let mut _6: T94_Result;
    _5 = _1 == 0usize;
    if _5 {
        _6 = f495_take(_2, _3);
        return _6;
    }
    _4 = f575_extern_reallocate(_0, _1, _2, _3);
    return _4;
}

/// `global::extern-allocate`
#[inline(always)]
pub unsafe fn f546_extern_allocate(mut _0: usize, mut _1: usize) -> T94_Result {
    let mut _2: T94_Result;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    _4 = S3_HEAP.get();
    _3 = _4;
    _2 = f576_allocate(_3, _0, _1);
    return _2;
}

/// `core::slice::slots::move_within<usize>`
#[inline]
pub unsafe fn f547_move_within(mut _0: T30_RefSlice, mut _1: usize, mut _2: usize, mut _3: usize) -> () {
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: *mut u8;
    let mut _15: usize;
    let mut _16: ();
    _4 = _0.f0;
    _5 = size_of::<T43_Slot>();
    _6 = _4;
    _7 = _6.addr();
    _11 = rt::Int::mul(_1, _5);
    _10 = rt::Int::add(_7, _11);
    _8 = _6.with_addr(_10);
    _13 = rt::Int::mul(_2, _5);
    _12 = rt::Int::add(_7, _13);
    _9 = _6.with_addr(_12);
    _14 = _8;
    _15 = rt::Int::mul(_3, _5);
    _16 = rt::copy_bytes(_14, _9, _15);
    return ();
}

/// `core::slice::slots::move_within<demos_follower::Place>`
#[inline]
pub unsafe fn f548_move_within(mut _0: T30_RefSlice, mut _1: usize, mut _2: usize, mut _3: usize) -> () {
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: *mut u8;
    let mut _15: usize;
    let mut _16: ();
    _4 = _0.f0;
    _5 = size_of::<T44_Slot>();
    _6 = _4;
    _7 = _6.addr();
    _11 = rt::Int::mul(_1, _5);
    _10 = rt::Int::add(_7, _11);
    _8 = _6.with_addr(_10);
    _13 = rt::Int::mul(_2, _5);
    _12 = rt::Int::add(_7, _13);
    _9 = _6.with_addr(_12);
    _14 = _8;
    _15 = rt::Int::mul(_3, _5);
    _16 = rt::copy_bytes(_14, _9, _15);
    return ();
}

/// `core::slice::views::to_mut_array<core::slot::Slot<usize>, 16>`
/// `core::slice::views::to_mut_array<core::slot::Slot<demos_follower::Place>, 16>`
/// `core::slice::views::to_mut_array<core::slot::Slot<usize>, 1>`
/// `core::slice::views::to_mut_array<core::slot::Slot<demos_follower::Place>, 1>`
/// `core::slice::views::to_mut_array<core::slot::Slot<u64>, 16>`
/// `core::slice::views::to_mut_array<core::slot::Slot<u64>, 1>`
#[inline]
pub unsafe fn f549_to_mut_array(mut _0: T30_RefSlice) -> *mut u8 {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    _2 = _0.f0;
    _1 = _2;
    return _1;
}

/// `alloc::vec::editing::impl-Vec-T-A::remove::string-0`
pub static S10_string_0: rt::Static<[u8; 19]> = rt::Static::new(unsafe { *b"index out of bounds" });

/// `alloc::vec::shifting::impl-Vec-T-A::remove_at<std::collections::btree_map::node::Node<usize, demos_follower::Place>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::shifting::impl-Vec-T-A::remove_at<std::collections::btree_map::node::Node<u64, usize>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f557_remove_at(mut _0: *mut u8, mut _1: usize) -> T5_Node {
    let mut _2: T5_Node;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: T5_Node;
    let mut _8: usize;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: usize;
    let mut _15: usize;
    let mut _16: ();
    _4 = _0;
    _3 = _4;
    _8 = _3.wrapping_add(const { rt::pick(8, 16) }).cast::<usize>().read();
    _5 = rt::Int::sub(_8, 1usize);
    _9 = rt::non_null(_3.cast::<*mut u8>().read());
    _6 = f118_slot(_9, _1);
    _10 = _6;
    _7 = _10.cast::<T5_Node>().read();
    _13 = rt::non_null(_3.cast::<*mut u8>().read());
    _14 = rt::Int::add(_1, 1usize);
    _12 = f118_slot(_13, _14);
    _11 = _12;
    _15 = rt::Int::sub(_5, _1);
    _16 = f422_copy(_11, _6, _15);
    _3.wrapping_add(const { rt::pick(8, 16) }).cast::<usize>().write(_5);
    _2 = _7;
    return _2;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::append<usize, demos_follower::Place>`
pub unsafe fn f558_append(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: ();
    _4 = _0;
    _3 = _1;
    _5 = f413_move_tail(_3, 0usize, _4);
    return ();
}

/// `alloc::vec::editing::impl-Vec-T-A::append<std::collections::btree_map::node::Node<usize, demos_follower::Place>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::editing::impl-Vec-T-A::append<std::collections::btree_map::node::Node<u64, usize>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f559_append(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: ();
    _4 = _0;
    _3 = _1;
    _5 = f415_move_tail(_3, 0usize, _4);
    return ();
}

/// `core::slice::slots::move_within<u64>`
#[inline]
pub unsafe fn f562_move_within(mut _0: T30_RefSlice, mut _1: usize, mut _2: usize, mut _3: usize) -> () {
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: *mut u8;
    let mut _15: usize;
    let mut _16: ();
    _4 = _0.f0;
    _5 = size_of::<T52_Slot>();
    _6 = _4;
    _7 = _6.addr();
    _11 = rt::Int::mul(_1, _5);
    _10 = rt::Int::add(_7, _11);
    _8 = _6.with_addr(_10);
    _13 = rt::Int::mul(_2, _5);
    _12 = rt::Int::add(_7, _13);
    _9 = _6.with_addr(_12);
    _14 = _8;
    _15 = rt::Int::mul(_3, _5);
    _16 = rt::copy_bytes(_14, _9, _15);
    return ();
}

/// `std::collections::ord_key::impl-OrdQuery-for-q-T::cmp_at<u64, impl core::cmp::scalars::impl-Ord-for-u64>`
#[inline]
pub unsafe fn f567_cmp_at(mut _0: *mut u8, mut _1: *mut u8) -> T79_Ordering {
    let mut _2: T79_Ordering;
    _2 = f517_cmp(_0, _1);
    return _2;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::append<u64, usize>`
pub unsafe fn f570_append(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: ();
    _4 = _0;
    _3 = _1;
    _5 = f453_move_tail(_3, 0usize, _4);
    return ();
}

/// `alloc::alloc::max_count<std::collections::btree_map::node::Node<usize, demos_follower::Place>>`
/// `alloc::alloc::max_count<std::collections::btree_map::node::Node<u64, usize>>`
#[inline]
pub unsafe fn f572_max_count() -> usize {
    let mut _0: usize;
    let mut _1: usize;
    let mut _2: usize;
    let mut _3: usize;
    let mut _4: bool;
    _3 = !0usize;
    _1 = rt::Int::shr(_3, 1i32 as u64);
    _2 = size_of::<T5_Node>();
    _4 = _2 == 0usize;
    if _4 {
        _0 = _1;
    } else {
        _0 = rt::Int::div(_1, _2);
    }
    return _0;
}

/// `core::slice::loading::store_u64`
#[inline(always)]
pub unsafe fn f573_store_u64(mut _0: *mut u8, mut _1: u64) -> u16 {
    let mut _2: u16;
    let mut _3: *mut u8;
    let mut _4: ();
    let mut _5: [u8; 2];
    _3 = _0;
    _3.cast::<u64>().write_unaligned(_1);
    _4 = ();
    _5 = [1u8, 0u8];
    _2 = rt::transmute::<[u8; 2], u16>(_5);
    return _2;
}

/// `core::num::bits::impl-u64::scatter`
#[inline(never)]
#[cold]
pub unsafe fn f574_scatter(mut _0: u64) -> [u8; 8] {
    let mut _1: [u8; 8];
    let mut _2: u8;
    let mut _3: u8;
    let mut _4: u64;
    let mut _5: u8;
    let mut _6: u64;
    let mut _7: u8;
    let mut _8: u64;
    let mut _9: u8;
    let mut _10: u64;
    let mut _11: u8;
    let mut _12: u64;
    let mut _13: u8;
    let mut _14: u64;
    let mut _15: u8;
    let mut _16: u64;
    _2 = _0 as u8;
    _4 = rt::Int::shr(_0, 8i32 as u64);
    _3 = _4 as u8;
    _6 = rt::Int::shr(_0, 16i32 as u64);
    _5 = _6 as u8;
    _8 = rt::Int::shr(_0, 24i32 as u64);
    _7 = _8 as u8;
    _10 = rt::Int::shr(_0, 32i32 as u64);
    _9 = _10 as u8;
    _12 = rt::Int::shr(_0, 40i32 as u64);
    _11 = _12 as u8;
    _14 = rt::Int::shr(_0, 48i32 as u64);
    _13 = _14 as u8;
    _16 = rt::Int::shr(_0, 56i32 as u64);
    _15 = _16 as u8;
    _1 = [_2, _3, _5, _7, _9, _11, _13, _15];
    return _1;
}

/// `global::extern-reallocate`
#[inline(always)]
pub unsafe fn f575_extern_reallocate(mut _0: *mut u8, mut _1: usize, mut _2: usize, mut _3: usize) -> T94_Result {
    let mut _4: T94_Result;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    _6 = S3_HEAP.get();
    _5 = _6;
    _4 = f578_reallocate(_5, _0, _1, _2, _3);
    return _4;
}

/// `heap::alloc::impl-Allocator-for-Heap::allocate`
pub unsafe fn f576_allocate(_: *mut u8, a: usize, b: usize, ) -> T94_Result {
    let block = rt::allocate(a, b, false);
    if block.is_null() { T94_Result::v1(rt::zeroed()) } else { T94_Result::v0(block) }
}

/// `heap::alloc::impl-Allocator-for-Heap::reallocate`
pub unsafe fn f578_reallocate(_: *mut u8, a: *mut u8, b: usize, c: usize, d: usize, ) -> T94_Result {
    let block = rt::reallocate(a, b, c, d);
    if block.is_null() { T94_Result::v1(rt::zeroed()) } else { T94_Result::v0(block) }
}

