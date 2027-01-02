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
    pub f4: bool,
    pub f5: T2_BTreeMap,
    pub f6: T2_BTreeMap,
}
const _: () = { rt::check_layout::<T1_Scheduler>(const { rt::pick_layout(88, 96, 152) }, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T1_Scheduler, f0) == 0); assert!(core::mem::offset_of!(T1_Scheduler, f1) == const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T1_Scheduler, f2) == const { rt::pick(8, 16) }); assert!(core::mem::offset_of!(T1_Scheduler, f3) == const { rt::pick_layout(12, 16, 24) }); assert!(core::mem::offset_of!(T1_Scheduler, f4) == const { rt::pick_layout(20, 24, 32) }); assert!(core::mem::offset_of!(T1_Scheduler, f5) == const { rt::pick_layout(24, 28, 40) }); assert!(core::mem::offset_of!(T1_Scheduler, f6) == const { rt::pick_layout(56, 60, 96) }); };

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
pub struct T27_Departing {
    pub f0: usize,
    pub f1: T22_Action,
}
const _: () = { rt::check_layout::<T27_Departing>(const { rt::pick(8, 16) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T27_Departing, f0) == 0); assert!(core::mem::offset_of!(T27_Departing, f1) == const { rt::pick(4, 8) }); };

/// `core::option::Option<demos_follower::Departing>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T26_Option(rt::Blob<{ const { rt::pick(4, 8) } }, { 2 }, false>);
const _: () = { rt::check_layout::<T26_Option>(const { rt::pick(8, 16) }, const { rt::pick(4, 8) }); };

impl T26_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { size_of::<usize>() == 4 } { rt::put_tag(start, 4, 1, 255, true); } else { rt::put_tag(start, 8, 1, 255, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T27_Departing) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T26_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { match rt::tag(start, 4, 1, is_aligned) { 255 => 0, _ => 1 } } else { match rt::tag(start, 8, 1, is_aligned) { 255 => 0, _ => 1 } }
    }
}

/// `demos_follower::Next`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T31_Next(rt::Blob<{ 1 }, { 1 }, false>);
const _: () = { rt::check_layout::<T31_Next>(1, 1); };

impl T31_Next {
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

impl rt::Enum for T31_Next {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 0 => 0, 1 => 1, 2 => 2, 3 => 3, _ => rt::unreachable() }
    }
}

/// `demos_follower::Place`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T30_Place(rt::Blob<{ const { rt::pick_layout(4, 8, 8) } }, { const { rt::pick_layout(3, 2, 2) } }, false>);
const _: () = { rt::check_layout::<T30_Place>(const { rt::pick_layout(12, 16, 16) }, const { rt::pick_layout(4, 8, 8) }); };

impl T30_Place {
    #[inline(always)]
    pub const unsafe fn v0(f0: T31_Next) -> Self {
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
    pub const unsafe fn v2() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 2, true);
        it
    }

}

impl rt::Enum for T30_Place {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 0 => 0, 1 => 1, 2 => 2, _ => rt::unreachable() }
    }
}

/// `core::option::Option<demos_follower::Place>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T29_Option(rt::Blob<{ const { rt::pick_layout(4, 8, 8) } }, { const { rt::pick_layout(3, 2, 2) } }, false>);
const _: () = { rt::check_layout::<T29_Option>(const { rt::pick_layout(12, 16, 16) }, const { rt::pick_layout(4, 8, 8) }); };

impl T29_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 255, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T30_Place) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T29_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 255 => 0, _ => 1 }
    }
}

/// `demos_follower::Plan`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T28_Plan {
    pub f0: T29_Option,
    pub f2: u64,
    pub f1: T22_Action,
    pub f3: bool,
}
const _: () = { rt::check_layout::<T28_Plan>(const { rt::pick_layout(24, 32, 32) }, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T28_Plan, f0) == 0); assert!(core::mem::offset_of!(T28_Plan, f2) == const { rt::pick_layout(12, 16, 16) }); assert!(core::mem::offset_of!(T28_Plan, f1) == const { rt::pick_layout(20, 24, 24) }); assert!(core::mem::offset_of!(T28_Plan, f3) == const { rt::pick_layout(21, 25, 25) }); };

/// `generated_5515cc7a453fbe40<u64, usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T32_generated_5515cc7a453fbe40 {
    pub f0: u64,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T32_generated_5515cc7a453fbe40>(const { rt::pick_layout(12, 16, 16) }, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T32_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T32_generated_5515cc7a453fbe40, f1) == 8); };

/// `core::option::Option<generated_5515cc7a453fbe40<u64, usize>>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T33_Option(rt::Blob<{ const { rt::pick_layout(4, 8, 8) } }, { const { rt::pick_layout(4, 3, 3) } }, false>);
const _: () = { rt::check_layout::<T33_Option>(const { rt::pick_layout(16, 24, 24) }, const { rt::pick_layout(4, 8, 8) }); };

impl T33_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { align_of::<u64>() == 4 } { rt::put_tag(start, 0, 4, 0, true); } else { rt::put_tag(start, 0, 8, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T32_generated_5515cc7a453fbe40) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { align_of::<u64>() == 4 } { rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 1, true); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 1, true); }
        it
    }

}

impl rt::Enum for T33_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { if const { align_of::<u64>() == 4 } { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, false) { 0 => 0, 1 => 1, _ => rt::unreachable() } } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `generated_5515cc7a453fbe40<non_null, non_null>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T34_generated_5515cc7a453fbe40 {
    pub f0: *mut u8,
    pub f1: *mut u8,
}
const _: () = { rt::check_layout::<T34_generated_5515cc7a453fbe40>(const { rt::pick(8, 16) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T34_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T34_generated_5515cc7a453fbe40, f1) == const { rt::pick(4, 8) }); };

/// `core::option::Option<generated_5515cc7a453fbe40<non_null, non_null>>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T35_Option(rt::Blob<{ const { rt::pick(4, 8) } }, { 2 }, true>);
const _: () = { rt::check_layout::<T35_Option>(const { rt::pick(8, 16) }, const { rt::pick(4, 8) }); };

impl T35_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { size_of::<usize>() == 4 } { rt::put_tag(start, 0, 4, 0, true); } else { rt::put_tag(start, 0, 8, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T34_generated_5515cc7a453fbe40) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T35_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, _ => 1 } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, _ => 1 } }
    }
}

/// `core::option::Option<non_null>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T36_Option(rt::Blob<{ const { rt::pick(4, 8) } }, { 1 }, true>);
const _: () = { rt::check_layout::<T36_Option>(const { rt::pick(4, 8) }, const { rt::pick(4, 8) }); };

impl T36_Option {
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

impl rt::Enum for T36_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, _ => 1 } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, _ => 1 } }
    }
}

/// `core::option::Option<u64>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T37_Option(rt::Blob<{ const { rt::pick_layout(4, 8, 8) } }, { const { rt::pick_layout(3, 2, 2) } }, false>);
const _: () = { rt::check_layout::<T37_Option>(const { rt::pick_layout(12, 16, 16) }, const { rt::pick_layout(4, 8, 8) }); };

impl T37_Option {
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

impl rt::Enum for T37_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { if const { align_of::<u64>() == 4 } { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, false) { 0 => 0, 1 => 1, _ => rt::unreachable() } } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `generated_5515cc7a453fbe40<core::option::Option<u64>, core::option::Option<u64>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T38_generated_5515cc7a453fbe40 {
    pub f0: T37_Option,
    pub f1: T37_Option,
}
const _: () = { rt::check_layout::<T38_generated_5515cc7a453fbe40>(const { rt::pick_layout(24, 32, 32) }, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T38_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T38_generated_5515cc7a453fbe40, f1) == const { rt::pick_layout(12, 16, 16) }); };

/// `core::slot::Slot<usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T39_Slot {
    pub f0: rt::Blob<{ const { rt::pick(4, 8) } }, { 1 }, false>,
}
const _: () = { rt::check_layout::<T39_Slot>(const { rt::pick(4, 8) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T39_Slot, f0) == 0); };

/// `core::slot::Slot<demos_follower::Place>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T40_Slot {
    pub f0: rt::Blob<{ const { rt::pick_layout(4, 8, 8) } }, { const { rt::pick_layout(3, 2, 2) } }, false>,
}
const _: () = { rt::check_layout::<T40_Slot>(const { rt::pick_layout(12, 16, 16) }, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T40_Slot, f0) == 0); };

/// `core::slice::RefSlice<core::slot::Slot<usize>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T41_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T41_RefSlice>(const { rt::pick(8, 16) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T41_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T41_RefSlice, f1) == const { rt::pick(4, 8) }); };

/// `generated_5515cc7a453fbe40<core::slice::RefSlice<core::slot::Slot<usize>>, core::slice::RefSlice<core::slot::Slot<demos_follower::Place>>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T43_generated_5515cc7a453fbe40 {
    pub f0: T41_RefSlice,
    pub f1: T41_RefSlice,
}
const _: () = { rt::check_layout::<T43_generated_5515cc7a453fbe40>(const { rt::pick(16, 32) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T43_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T43_generated_5515cc7a453fbe40, f1) == const { rt::pick(8, 16) }); };

/// `generated_5515cc7a453fbe40<usize, demos_follower::Place>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T46_generated_5515cc7a453fbe40 {
    pub f0: usize,
    pub f1: T30_Place,
}
const _: () = { rt::check_layout::<T46_generated_5515cc7a453fbe40>(const { rt::pick_layout(16, 24, 24) }, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T46_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T46_generated_5515cc7a453fbe40, f1) == const { rt::pick_layout(4, 8, 8) }); };

/// `core::option::Option<generated_5515cc7a453fbe40<usize, demos_follower::Place>>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T47_Option(rt::Blob<{ const { rt::pick_layout(4, 8, 8) } }, { const { rt::pick_layout(4, 3, 3) } }, false>);
const _: () = { rt::check_layout::<T47_Option>(const { rt::pick_layout(16, 24, 24) }, const { rt::pick_layout(4, 8, 8) }); };

impl T47_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { align_of::<u64>() == 4 } { rt::put_tag(start, 4, 1, 255, true); } else { rt::put_tag(start, 8, 1, 255, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T46_generated_5515cc7a453fbe40) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T47_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { align_of::<u64>() == 4 } { match rt::tag(start, 4, 1, is_aligned) { 255 => 0, _ => 1 } } else { match rt::tag(start, 8, 1, is_aligned) { 255 => 0, _ => 1 } }
    }
}

/// `core::slot::Slot<u64>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T48_Slot {
    pub f0: rt::Blob<{ const { rt::pick_layout(4, 8, 8) } }, { const { rt::pick_layout(2, 1, 1) } }, false>,
}
const _: () = { rt::check_layout::<T48_Slot>(8, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T48_Slot, f0) == 0); };

/// `std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T55_Key {
    pub f0: *mut u8,
    pub f1: T10_Global,
}
const _: () = { rt::check_layout::<T55_Key>(const { rt::pick(4, 8) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T55_Key, f0) == 0); assert!(core::mem::offset_of!(T55_Key, f1) == const { rt::pick(4, 8) }); };

/// `core::result::Result<usize, usize>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T56_Result(rt::Blob<{ const { rt::pick(4, 8) } }, { 2 }, false>);
const _: () = { rt::check_layout::<T56_Result>(const { rt::pick(8, 16) }, const { rt::pick(4, 8) }); };

impl T56_Result {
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

impl rt::Enum for T56_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `std::collections::btree_map::position::Position`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T57_Position {
    pub f0: u64,
}
const _: () = { rt::check_layout::<T57_Position>(8, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T57_Position, f0) == 0); };

/// `generated_6fd323230fcf4bdc<non_null, core::result::Result<usize, usize>, std::collections::btree_map::position::Position, bool>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T58_generated_6fd323230fcf4bdc {
    pub f0: *mut u8,
    pub f1: T56_Result,
    pub f2: T57_Position,
    pub f3: bool,
}
const _: () = { rt::check_layout::<T58_generated_6fd323230fcf4bdc>(const { rt::pick_layout(24, 32, 40) }, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T58_generated_6fd323230fcf4bdc, f0) == 0); assert!(core::mem::offset_of!(T58_generated_6fd323230fcf4bdc, f1) == const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T58_generated_6fd323230fcf4bdc, f2) == const { rt::pick_layout(12, 16, 24) }); assert!(core::mem::offset_of!(T58_generated_6fd323230fcf4bdc, f3) == const { rt::pick_layout(20, 24, 32) }); };

/// `generated_2ddfb47c19085556<usize, usize, usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T62_generated_2ddfb47c19085556 {
    pub f0: usize,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T62_generated_2ddfb47c19085556>(const { rt::pick(12, 24) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T62_generated_2ddfb47c19085556, f0) == 0); assert!(core::mem::offset_of!(T62_generated_2ddfb47c19085556, f1) == const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T62_generated_2ddfb47c19085556, f2) == const { rt::pick(8, 16) }); };

/// `generated_6fd323230fcf4bdc<u16, u16, u16, u16>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T63_generated_6fd323230fcf4bdc {
    pub f0: u16,
    pub f1: u16,
    pub f2: u16,
    pub f3: u16,
}
const _: () = { rt::check_layout::<T63_generated_6fd323230fcf4bdc>(8, 2); assert!(core::mem::offset_of!(T63_generated_6fd323230fcf4bdc, f0) == 0); assert!(core::mem::offset_of!(T63_generated_6fd323230fcf4bdc, f1) == 2); assert!(core::mem::offset_of!(T63_generated_6fd323230fcf4bdc, f2) == 4); assert!(core::mem::offset_of!(T63_generated_6fd323230fcf4bdc, f3) == 6); };

/// `std::collections::btree_map::position::Path`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T66_Path {
    pub f0: u64,
    pub f1: u32,
}
const _: () = { rt::check_layout::<T66_Path>(const { rt::pick_layout(12, 16, 16) }, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T66_Path, f0) == 0); assert!(core::mem::offset_of!(T66_Path, f1) == 8); };

/// `generated_7f443bcd057b90f4`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T67_generated_7f443bcd057b90f4(rt::Blob<{ 1 }, { 0 }, false>);
const _: () = { rt::check_layout::<T67_generated_7f443bcd057b90f4>(0, 1); };

impl T67_generated_7f443bcd057b90f4 {
}

impl rt::Enum for T67_generated_7f443bcd057b90f4 {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        rt::unreachable()
    }
}

/// `generated_5515cc7a453fbe40<usize, std::collections::btree_map::position::Position>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T69_generated_5515cc7a453fbe40 {
    pub f0: usize,
    pub f1: T57_Position,
}
const _: () = { rt::check_layout::<T69_generated_5515cc7a453fbe40>(const { rt::pick_layout(12, 16, 16) }, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T69_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T69_generated_5515cc7a453fbe40, f1) == const { rt::pick_layout(4, 8, 8) }); };

/// `generated_5515cc7a453fbe40<non_null, std::collections::btree_map::position::Path>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T70_generated_5515cc7a453fbe40 {
    pub f0: *mut u8,
    pub f1: T66_Path,
}
const _: () = { rt::check_layout::<T70_generated_5515cc7a453fbe40>(const { rt::pick_layout(16, 24, 24) }, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T70_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T70_generated_5515cc7a453fbe40, f1) == const { rt::pick_layout(4, 8, 8) }); };

/// `generated_5515cc7a453fbe40<usize, usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T71_generated_5515cc7a453fbe40 {
    pub f0: usize,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T71_generated_5515cc7a453fbe40>(const { rt::pick(8, 16) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T71_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T71_generated_5515cc7a453fbe40, f1) == const { rt::pick(4, 8) }); };

/// `core::result::Result<usize, generated_5515cc7a453fbe40<usize, usize>>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T74_Result(rt::Blob<{ const { rt::pick(4, 8) } }, { 3 }, false>);
const _: () = { rt::check_layout::<T74_Result>(const { rt::pick(12, 24) }, const { rt::pick(4, 8) }); };

impl T74_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: usize) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { size_of::<usize>() == 4 } { rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 0, true); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T71_generated_5515cc7a453fbe40) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { size_of::<usize>() == 4 } { rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 1, true); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 1, true); }
        it
    }

}

impl rt::Enum for T74_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `core::cmp::Ordering`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T75_Ordering(rt::Blob<{ 1 }, { 1 }, false>);
const _: () = { rt::check_layout::<T75_Ordering>(1, 1); };

impl T75_Ordering {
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

impl rt::Enum for T75_Ordering {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 255 => 0, 0 => 1, 1 => 2, _ => rt::unreachable() }
    }
}

/// `generated_5515cc7a453fbe40<generated_5515cc7a453fbe40<usize, demos_follower::Place>, std::collections::btree_map::node::Node<usize, demos_follower::Place>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T77_generated_5515cc7a453fbe40 {
    pub f0: T46_generated_5515cc7a453fbe40,
    pub f1: T5_Node,
}
const _: () = { rt::check_layout::<T77_generated_5515cc7a453fbe40>(const { rt::pick_layout(40, 48, 64) }, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T77_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T77_generated_5515cc7a453fbe40, f1) == const { rt::pick_layout(16, 24, 24) }); };

/// `core::option::Option<generated_5515cc7a453fbe40<generated_5515cc7a453fbe40<usize, demos_follower::Place>, std::collections::btree_map::node::Node<usize, demos_follower::Place>>>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T76_Option(rt::Blob<{ const { rt::pick_layout(4, 8, 8) } }, { const { rt::pick_layout(10, 6, 8) } }, true>);
const _: () = { rt::check_layout::<T76_Option>(const { rt::pick_layout(40, 48, 64) }, const { rt::pick_layout(4, 8, 8) }); };

impl T76_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { align_of::<u64>() == 4 } { rt::put_tag(start, 4, 1, 255, true); } else { rt::put_tag(start, 8, 1, 255, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T77_generated_5515cc7a453fbe40) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T76_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { align_of::<u64>() == 4 } { match rt::tag(start, 4, 1, is_aligned) { 255 => 0, _ => 1 } } else { match rt::tag(start, 8, 1, is_aligned) { 255 => 0, _ => 1 } }
    }
}

/// `core::panicking::Location`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T78_Location(rt::Blob<{ const { rt::pick_layout(4, 8, 8) } }, { const { rt::pick_layout(3, 2, 2) } }, true>);
const _: () = { rt::check_layout::<T78_Location>(const { rt::pick_layout(12, 16, 16) }, const { rt::pick_layout(4, 8, 8) }); };

impl T78_Location {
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

impl rt::Enum for T78_Location {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { if const { align_of::<u64>() == 4 } { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, _ => 1 } } else { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, _ => 1 } }
    }
}

/// `core::option::Option<generated_5515cc7a453fbe40<non_null, std::collections::btree_map::position::Path>>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T79_Option(rt::Blob<{ const { rt::pick_layout(4, 8, 8) } }, { const { rt::pick_layout(4, 3, 3) } }, true>);
const _: () = { rt::check_layout::<T79_Option>(const { rt::pick_layout(16, 24, 24) }, const { rt::pick_layout(4, 8, 8) }); };

impl T79_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { size_of::<usize>() == 4 } { rt::put_tag(start, 0, 4, 0, true); } else { rt::put_tag(start, 0, 8, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T70_generated_5515cc7a453fbe40) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T79_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, _ => 1 } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, _ => 1 } }
    }
}

/// `std::collections::btree_map::room::Spare`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T80_Spare(rt::Blob<{ 1 }, { 1 }, false>);
const _: () = { rt::check_layout::<T80_Spare>(1, 1); };

impl T80_Spare {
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

impl rt::Enum for T80_Spare {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 0 => 0, 1 => 1, 2 => 2, _ => rt::unreachable() }
    }
}

/// `generated_5515cc7a453fbe40<generated_5515cc7a453fbe40<u64, usize>, std::collections::btree_map::node::Node<u64, usize>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T83_generated_5515cc7a453fbe40 {
    pub f0: T32_generated_5515cc7a453fbe40,
    pub f1: T5_Node,
}
const _: () = { rt::check_layout::<T83_generated_5515cc7a453fbe40>(const { rt::pick_layout(36, 40, 56) }, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T83_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T83_generated_5515cc7a453fbe40, f1) == const { rt::pick_layout(12, 16, 16) }); };

/// `core::option::Option<generated_5515cc7a453fbe40<generated_5515cc7a453fbe40<u64, usize>, std::collections::btree_map::node::Node<u64, usize>>>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T82_Option(rt::Blob<{ const { rt::pick_layout(4, 8, 8) } }, { const { rt::pick_layout(9, 5, 7) } }, true>);
const _: () = { rt::check_layout::<T82_Option>(const { rt::pick_layout(36, 40, 56) }, const { rt::pick_layout(4, 8, 8) }); };

impl T82_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { size_of::<usize>() == 4 } { if const { align_of::<u64>() == 4 } { rt::put_tag(start, 12, 4, 0, true); } else { rt::put_tag(start, 16, 4, 0, true); } } else { rt::put_tag(start, 16, 8, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T83_generated_5515cc7a453fbe40) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T82_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { if const { align_of::<u64>() == 4 } { match rt::tag(start, 12, 4, is_aligned) { 0 => 0, _ => 1 } } else { match rt::tag(start, 16, 4, is_aligned) { 0 => 0, _ => 1 } } } else { match rt::tag(start, 16, 8, is_aligned) { 0 => 0, _ => 1 } }
    }
}

/// `alloc::alloc::Ledger`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T84_Ledger {
    pub f0: u8,
}
const _: () = { rt::check_layout::<T84_Ledger>(1, 1); assert!(core::mem::offset_of!(T84_Ledger, f0) == 0); };

/// `core::str::RefStr`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T86_RefStr {
    pub f0: T41_RefSlice,
}
const _: () = { rt::check_layout::<T86_RefStr>(const { rt::pick(8, 16) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T86_RefStr, f0) == 0); };

/// `generated_2ddfb47c19085556<u16, usize, std::collections::btree_map::room::Spare>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T87_generated_2ddfb47c19085556 {
    pub f0: u16,
    pub f1: usize,
    pub f2: T80_Spare,
}
const _: () = { rt::check_layout::<T87_generated_2ddfb47c19085556>(const { rt::pick(12, 24) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T87_generated_2ddfb47c19085556, f0) == 0); assert!(core::mem::offset_of!(T87_generated_2ddfb47c19085556, f1) == const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T87_generated_2ddfb47c19085556, f2) == const { rt::pick(8, 16) }); };

/// `generated_5515cc7a453fbe40<std::collections::btree_map::block::Block<usize, demos_follower::Place>, bool>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T88_generated_5515cc7a453fbe40 {
    pub f0: T7_Block,
    pub f1: bool,
}
const _: () = { rt::check_layout::<T88_generated_5515cc7a453fbe40>(const { rt::pick(8, 16) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T88_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T88_generated_5515cc7a453fbe40, f1) == const { rt::pick(4, 8) }); };

/// `core::panicking::LocationText`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T90_LocationText {
    pub f1: usize,
    pub f0: [u8; 277],
}
const _: () = { rt::check_layout::<T90_LocationText>(const { rt::pick(284, 288) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T90_LocationText, f1) == 0); assert!(core::mem::offset_of!(T90_LocationText, f0) == const { rt::pick(4, 8) }); };

/// `core::result::Result<raw_pointer, core::alloc::allocator::AllocError>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T91_Result(rt::Blob<{ const { rt::pick(4, 8) } }, { 2 }, true>);
const _: () = { rt::check_layout::<T91_Result>(const { rt::pick(8, 16) }, const { rt::pick(4, 8) }); };

impl T91_Result {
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

impl rt::Enum for T91_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `core::option::Option<core::option::Option<usize>>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T97_Option(rt::Blob<{ const { rt::pick(4, 8) } }, { 2 }, false>);
const _: () = { rt::check_layout::<T97_Option>(const { rt::pick(8, 16) }, const { rt::pick(4, 8) }); };

impl T97_Option {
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

impl rt::Enum for T97_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { match rt::tag(start, 0, 4, is_aligned) { 2 => 0, _ => 1 } } else { match rt::tag(start, 0, 8, is_aligned) { 2 => 0, _ => 1 } }
    }
}

/// `generated_5515cc7a453fbe40<[u8; 277], usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T98_generated_5515cc7a453fbe40 {
    pub f0: [u8; 277],
    pub f1: usize,
}
const _: () = { rt::check_layout::<T98_generated_5515cc7a453fbe40>(const { rt::pick(284, 288) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T98_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T98_generated_5515cc7a453fbe40, f1) == 280); };

/// `generated_5515cc7a453fbe40<core::option::Option<usize>, core::option::Option<usize>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T101_generated_5515cc7a453fbe40 {
    pub f0: T0_Option,
    pub f1: T0_Option,
}
const _: () = { rt::check_layout::<T101_generated_5515cc7a453fbe40>(const { rt::pick(16, 32) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T101_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T101_generated_5515cc7a453fbe40, f1) == const { rt::pick(8, 16) }); };

/// `generated_2ddfb47c19085556<[u8; 256], usize, usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T102_generated_2ddfb47c19085556 {
    pub f0: [u8; 256],
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T102_generated_2ddfb47c19085556>(const { rt::pick(264, 272) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T102_generated_2ddfb47c19085556, f0) == 0); assert!(core::mem::offset_of!(T102_generated_2ddfb47c19085556, f1) == 256); assert!(core::mem::offset_of!(T102_generated_2ddfb47c19085556, f2) == const { rt::pick(260, 264) }); };

/// `generated_5515cc7a453fbe40<[u8; 11], usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T103_generated_5515cc7a453fbe40 {
    pub f0: [u8; 11],
    pub f1: usize,
}
const _: () = { rt::check_layout::<T103_generated_5515cc7a453fbe40>(const { rt::pick(16, 24) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T103_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T103_generated_5515cc7a453fbe40, f1) == const { rt::pick(12, 16) }); };

/// `generated_5515cc7a453fbe40<usize, bool>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T104_generated_5515cc7a453fbe40 {
    pub f0: usize,
    pub f1: bool,
}
const _: () = { rt::check_layout::<T104_generated_5515cc7a453fbe40>(const { rt::pick(8, 16) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T104_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T104_generated_5515cc7a453fbe40, f1) == const { rt::pick(4, 8) }); };

/// `generated_5515cc7a453fbe40<u64, u64>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T105_generated_5515cc7a453fbe40 {
    pub f0: u64,
    pub f1: u64,
}
const _: () = { rt::check_layout::<T105_generated_5515cc7a453fbe40>(16, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T105_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T105_generated_5515cc7a453fbe40, f1) == 8); };

/// `core::option::Option<core::option::Option<u64>>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T106_Option(rt::Blob<{ const { rt::pick_layout(4, 8, 8) } }, { const { rt::pick_layout(3, 2, 2) } }, false>);
const _: () = { rt::check_layout::<T106_Option>(const { rt::pick_layout(12, 16, 16) }, const { rt::pick_layout(4, 8, 8) }); };

impl T106_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { align_of::<u64>() == 4 } { rt::put_tag(start, 0, 4, 2, true); } else { rt::put_tag(start, 0, 8, 2, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T37_Option) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T106_Option {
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
    _4 = _0;
    _3 = f10_unwrap_or(_4, { const WORD: usize = rt::word(18446744073709551615u64); WORD });
    _5 = f11_new();
    _6 = f11_new();
    _2 = T1_Scheduler { f0: _3, f1: _1, f2: 0usize, f3: 0u64, f4: false, f5: _5, f6: _6 };
    return _2;
}

/// `demos_follower::step`
pub unsafe fn f1_step(mut _0: *mut u8, mut _1: usize, mut _2: T20_Event) -> T21_Effects {
    let mut _3: T21_Effects;
    let mut _4: T29_Option;
    let mut _5: bool;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: usize;
    let mut _9: *mut u8;
    let mut _10: usize;
    let mut _11: T29_Option;
    let mut _12: u64;
    let mut _13: T28_Plan;
    let mut _14: *mut u8;
    let mut _15: ();
    let mut _16: T28_Plan;
    let mut _17: T22_Action;
    let mut _18: bool;
    let mut _19: *mut u8;
    {
        let mut storage = core::mem::MaybeUninit::<T28_Plan>::uninit();
        _6 = (&raw mut storage).cast::<u8>();
        _7 = _0.wrapping_add(const { rt::pick_layout(24, 28, 40) });
        _4 = f13_get(_7, _1);
        _9 = _0.wrapping_add(const { rt::pick_layout(24, 28, 40) });
        _8 = f14_len(_9);
        _10 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
        _5 = _8 == _10;
        _11 = _4;
        _12 = _0.wrapping_add(const { rt::pick_layout(12, 16, 24) }).cast::<u64>().read();
        _13 = f15_decide(_11, _12, _5, _2);
        _6.cast::<T28_Plan>().write(_13);
        _14 = _0;
        _16 = _6.cast::<T28_Plan>().read();
        _15 = f16_commit(_14, _1, _4, _16);
        _17 = _6.wrapping_add(const { rt::pick_layout(20, 24, 24) }).cast::<T22_Action>().read();
        _19 = _6;
        _18 = f17_is_none(_19);
        _3 = T21_Effects { f0: _17, f1: _18 };
    }
    return _3;
}

/// `demos_follower::admit`
pub unsafe fn f2_admit(mut _0: *mut u8) -> T24_Option {
    let mut _1: T24_Option;
    let mut _2: u64;
    let mut _3: usize;
    let mut _4: T28_Plan;
    let mut _5: bool;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: T24_Option;
    let mut _9: T32_generated_5515cc7a453fbe40;
    let mut _10: T33_Option;
    let mut _11: *mut u8;
    let mut _12: T32_generated_5515cc7a453fbe40;
    let mut _13: T24_Option;
    let mut _14: T29_Option;
    let mut _15: T30_Place;
    let mut _16: T31_Next;
    let mut _17: T22_Action;
    let mut _18: u64;
    let mut _20: *mut u8;
    let mut _21: T29_Option;
    let mut _22: T30_Place;
    let mut _23: T28_Plan;
    let mut _24: ();
    let mut _25: T25_Admission;
    let mut _29: u32;
    _6 = _0.wrapping_add(const { rt::pick(8, 16) }).cast::<usize>().read();
    _7 = _0.cast::<usize>().read();
    _5 = _6 == _7;
    if _5 {
        _8 = T24_Option::v0();
        return _8;
    }
    _11 = _0.wrapping_add(const { rt::pick_layout(56, 60, 96) });
    _10 = f18_front(_11);
    _29 = rt::Enum::variant_of(&_10);
    match _29 as u32 {
        1 => {
            _12 = rt::field::<_, T32_generated_5515cc7a453fbe40>(&_10, 1, const { rt::pick_layout(4, 8, 8) });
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
    _16 = T31_Next::v0();
    _15 = T30_Place::v0(_16);
    _14 = T29_Option::v1(_15);
    _17 = T22_Action::v1();
    _18 = _0.wrapping_add(const { rt::pick_layout(12, 16, 24) }).cast::<u64>().read();
    _4 = T28_Plan { f0: _14, f1: _17, f2: _18, f3: false };
    _22 = T30_Place::v1(_2);
    _21 = T29_Option::v1(_22);
    _23 = _4;
    _20 = _0;
    _24 = f16_commit(_20, _3, _21, _23);
    _25 = T25_Admission { f0: _3, f1: _2 };
    _1 = T24_Option::v1(_25);
    return _1;
}

/// `demos_follower::drain`
pub unsafe fn f3_drain(mut _0: *mut u8) -> T26_Option {
    let mut _1: T26_Option;
    let mut _2: usize;
    let mut _3: T21_Effects;
    let mut _4: T34_generated_5515cc7a453fbe40;
    let mut _5: T35_Option;
    let mut _6: *mut u8;
    let mut _7: T34_generated_5515cc7a453fbe40;
    let mut _8: T26_Option;
    let mut _10: *mut u8;
    let mut _11: T20_Event;
    let mut _12: T27_Departing;
    let mut _13: T22_Action;
    let mut _14: *mut u8;
    let mut _17: u32;
    _6 = _0.wrapping_add(const { rt::pick_layout(24, 28, 40) });
    _5 = f19_first_key_value(_6);
    _17 = rt::Enum::variant_of(&_5);
    match _17 as u32 {
        1 => {
            _7 = rt::field::<_, T34_generated_5515cc7a453fbe40>(&_5, 1, 0);
            _4 = _7;
        }
        0 => {
            _8 = T26_Option::v0();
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
    _12 = T27_Departing { f0: _2, f1: _13 };
    _1 = T26_Option::v1(_12);
    return _1;
}

/// `demos_follower::overflowed`
pub unsafe fn f4_overflowed(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    _1 = _0.wrapping_add(const { rt::pick_layout(20, 24, 32) }).cast::<bool>().read();
    return _1;
}

/// `demos_follower::needs_rescan`
pub unsafe fn f5_needs_rescan(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: usize;
    'b0: {
        'b1: {
            _2 = _0.wrapping_add(const { rt::pick_layout(20, 24, 32) }).cast::<bool>().read();
            if _2 {
            } else {
                break 'b1;
            }
            _5 = _0.wrapping_add(const { rt::pick_layout(24, 28, 40) });
            _4 = f14_len(_5);
            _6 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
            _3 = _4 < _6;
            if _3 {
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

/// `demos_follower::clear_overflow`
pub unsafe fn f6_clear_overflow(mut _0: *mut u8) -> () {
    _0.wrapping_add(const { rt::pick_layout(20, 24, 32) }).cast::<bool>().write(false);
    return ();
}

/// `demos_follower::tracked`
pub unsafe fn f7_tracked(mut _0: *mut u8) -> usize {
    let mut _1: usize;
    let mut _2: *mut u8;
    _2 = _0.wrapping_add(const { rt::pick_layout(24, 28, 40) });
    _1 = f14_len(_2);
    return _1;
}

/// `demos_follower::waiting`
pub unsafe fn f8_waiting(mut _0: *mut u8) -> usize {
    let mut _1: usize;
    let mut _2: *mut u8;
    _2 = _0.wrapping_add(const { rt::pick_layout(56, 60, 96) });
    _1 = f14_len(_2);
    return _1;
}

/// `demos_follower::Scheduler::impl-Drop::drop`
#[inline]
pub unsafe fn f9_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0.wrapping_add(const { rt::pick_layout(24, 28, 40) });
    _5 = f21_drop(_1);
    _1 = _0.wrapping_add(const { rt::pick_layout(56, 60, 96) });
    _5 = f22_drop(_1);
    return ();
}

/// `core::option::impl-Option-T-2::unwrap_or<usize, impl core::ops::impl-Drop-for-T<usize>>`
#[inline]
pub unsafe fn f10_unwrap_or(mut _0: T0_Option, mut _1: usize) -> usize {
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
                _5 = f23_drop(_1);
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
            _11 = f24_drop(_7);
        }
        _6 = false;
        return _3;
    }
    rt::unreachable()
}

/// `std::collections::btree_map::impl-BTreeMap-K-V::new<usize, demos_follower::Place, impl core::cmp::scalars::impl-Ord-for-usize>`
/// `std::collections::btree_map::impl-BTreeMap-K-V::new<u64, usize, impl core::cmp::scalars::impl-Ord-for-u64>`
#[inline]
pub unsafe fn f11_new() -> T2_BTreeMap {
    let mut _0: T2_BTreeMap;
    let mut _1: T3_Sorted;
    let mut _2: T4_RawMap;
    _2 = f25_new();
    _1 = T3_Sorted { f0: _2 };
    _0 = T2_BTreeMap { f0: _1 };
    return _0;
}

/// `demos_follower::get`
pub unsafe fn f13_get(mut _0: *mut u8, mut _1: usize) -> T29_Option {
    let mut _2: *mut u8;
    let mut _3: T29_Option;
    let mut _4: T36_Option;
    let mut _5: *mut u8;
    {
        let mut storage = core::mem::MaybeUninit::<usize>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<usize>().write(_1);
        _5 = _2;
        _4 = f27_get(_0, _5);
        _3 = f28_copied(_4);
        return _3;
    }
    rt::unreachable()
}

/// `std::collections::btree_map::impl-BTreeMap-K-V::len<usize, demos_follower::Place, impl core::cmp::scalars::impl-Ord-for-usize>`
/// `std::collections::btree_map::impl-BTreeMap-K-V::len<u64, usize, impl core::cmp::scalars::impl-Ord-for-u64>`
#[inline]
pub unsafe fn f14_len(mut _0: *mut u8) -> usize {
    let mut _1: usize;
    let mut _2: *mut u8;
    _2 = _0;
    _1 = f29_len(_2);
    return _1;
}

/// `demos_follower::decide`
pub unsafe fn f15_decide(mut _0: T29_Option, mut _1: u64, mut _2: bool, mut _3: T20_Event) -> T28_Plan {
    let mut _4: *mut u8;
    let mut _5: T28_Plan;
    let mut _6: T29_Option;
    let mut _7: T22_Action;
    let mut _8: T31_Next;
    let mut _9: bool;
    let mut _10: T22_Action;
    let mut _11: T23_Reason;
    let mut _12: T29_Option;
    let mut _13: T30_Place;
    let mut _14: T31_Next;
    let mut _15: T28_Plan;
    let mut _16: T29_Option;
    let mut _17: T22_Action;
    let mut _18: T28_Plan;
    let mut _19: T29_Option;
    let mut _20: T22_Action;
    let mut _21: T28_Plan;
    let mut _22: T29_Option;
    let mut _23: T22_Action;
    let mut _24: T29_Option;
    let mut _25: T30_Place;
    let mut _26: T31_Next;
    let mut _27: T28_Plan;
    let mut _28: T29_Option;
    let mut _29: T22_Action;
    let mut _30: T28_Plan;
    let mut _31: T29_Option;
    let mut _32: T22_Action;
    let mut _33: T29_Option;
    let mut _34: T31_Next;
    let mut _35: bool;
    let mut _36: T22_Action;
    let mut _37: T23_Reason;
    let mut _38: bool;
    let mut _39: T29_Option;
    let mut _40: T30_Place;
    let mut _41: T31_Next;
    let mut _42: T22_Action;
    let mut _43: T29_Option;
    let mut _44: T30_Place;
    let mut _45: T22_Action;
    let mut _46: T29_Option;
    let mut _47: T28_Plan;
    let mut _48: T29_Option;
    let mut _49: T22_Action;
    let mut _50: T29_Option;
    let mut _51: T30_Place;
    let mut _52: T31_Next;
    let mut _53: T22_Action;
    let mut _54: bool;
    let mut _55: bool;
    let mut _56: T28_Plan;
    let mut _57: T29_Option;
    let mut _58: T22_Action;
    let mut _59: T29_Option;
    let mut _63: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T29_Option>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _4.cast::<T29_Option>().write(_0);
        _6 = _4.cast::<T29_Option>().read();
        _7 = T22_Action::v0();
        _63 = rt::Enum::variant_of(&_3);
        match _63 as u32 {
            0 => {
                _63 = <T29_Option as rt::Enum>::variant(_4, true);
                match _63 as u32 {
                    1 => {
                        _63 = <T30_Place as rt::Enum>::variant(_4, true);
                        match _63 as u32 {
                            0 => {
                                _8 = _4.wrapping_add(1).cast::<T31_Next>().read();
                                _63 = rt::Enum::variant_of(&_8);
                                match _63 as u32 {
                                    0 => {
                                        _9 = true;
                                    }
                                    _ => {
                                        _9 = false;
                                    }
                                }
                                if _9 {
                                    _11 = T23_Reason::v0();
                                    _10 = T22_Action::v4(_11);
                                    _7 = _10;
                                }
                                _63 = rt::Enum::variant_of(&_8);
                                match _63 as u32 {
                                    1 | 2 => {
                                        _14 = T31_Next::v2();
                                    }
                                    0 | 3 => {
                                        _14 = T31_Next::v3();
                                    }
                                    _ => {
                                        rt::unreachable();
                                    }
                                }
                                _13 = T30_Place::v0(_14);
                                _12 = T29_Option::v1(_13);
                                _6 = _12;
                            }
                            1 => {
                            }
                            2 => {
                                _16 = _4.cast::<T29_Option>().read();
                                _17 = T22_Action::v3();
                                _15 = f30_enqueue(_16, _1, _17);
                                return _15;
                            }
                            _ => {
                                rt::unreachable();
                            }
                        }
                    }
                    0 => {
                        if _2 {
                            _19 = T29_Option::v0();
                            _20 = T22_Action::v0();
                            _18 = T28_Plan { f0: _19, f1: _20, f2: _1, f3: true };
                            return _18;
                        }
                        _22 = T29_Option::v0();
                        _23 = T22_Action::v0();
                        _21 = f30_enqueue(_22, _1, _23);
                        return _21;
                    }
                    _ => {
                        rt::unreachable();
                    }
                }
            }
            5 => {
                'b0: {
                    'b1: {
                        _63 = <T29_Option as rt::Enum>::variant(_4, true);
                        match _63 as u32 {
                            1 => {
                                _63 = <T30_Place as rt::Enum>::variant(_4, true);
                                match _63 as u32 {
                                    0 => {
                                        _63 = <T31_Next as rt::Enum>::variant(_4.wrapping_add(1), true);
                                        match _63 as u32 {
                                            1 => {
                                                _26 = T31_Next::v2();
                                                _25 = T30_Place::v0(_26);
                                                _24 = T29_Option::v1(_25);
                                                _6 = _24;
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
                                if _2 {
                                    _28 = T29_Option::v0();
                                    _29 = T22_Action::v0();
                                    _27 = T28_Plan { f0: _28, f1: _29, f2: _1, f3: true };
                                    return _27;
                                }
                                _31 = T29_Option::v0();
                                _32 = T22_Action::v0();
                                _30 = f30_enqueue(_31, _1, _32);
                                return _30;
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
                _33 = T29_Option::v0();
                _6 = _33;
                'b2: {
                    _63 = <T29_Option as rt::Enum>::variant(_4, true);
                    match _63 as u32 {
                        1 => {
                            _63 = <T30_Place as rt::Enum>::variant(_4, true);
                            match _63 as u32 {
                                0 => {
                                    'b3: {
                                        _34 = _4.wrapping_add(1).cast::<T31_Next>().read();
                                        _63 = rt::Enum::variant_of(&_34);
                                        match _63 as u32 {
                                            0 => {
                                                _35 = true;
                                            }
                                            _ => {
                                                _35 = false;
                                            }
                                        }
                                        if _35 {
                                            _37 = T23_Reason::v1();
                                            _36 = T22_Action::v4(_37);
                                            _7 = _36;
                                        }
                                        _63 = rt::Enum::variant_of(&_3);
                                        match _63 as u32 {
                                            1 => {
                                                _38 = true;
                                            }
                                            _ => {
                                                _38 = false;
                                            }
                                        }
                                        if _38 {
                                            _41 = T31_Next::v1();
                                            _40 = T30_Place::v0(_41);
                                            _39 = T29_Option::v1(_40);
                                            _6 = _39;
                                        }
                                        break 'b2;
                                    }
                                }
                                2 => {
                                    'b4: {
                                        _42 = T22_Action::v3();
                                        _7 = _42;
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
                    _63 = <T29_Option as rt::Enum>::variant(_4, true);
                    match _63 as u32 {
                        1 => {
                            _63 = <T30_Place as rt::Enum>::variant(_4, true);
                            match _63 as u32 {
                                0 => {
                                    _63 = <T31_Next as rt::Enum>::variant(_4.wrapping_add(1), true);
                                    match _63 as u32 {
                                        0 => {
                                            'b7: {
                                                _44 = T30_Place::v2();
                                                _43 = T29_Option::v1(_44);
                                                _6 = _43;
                                                _45 = T22_Action::v2();
                                                _7 = _45;
                                                break 'b6;
                                            }
                                        }
                                        1 => {
                                            'b8: {
                                                _46 = T29_Option::v0();
                                                _6 = _46;
                                                break 'b6;
                                            }
                                        }
                                        2 => {
                                            'b9: {
                                                _48 = T29_Option::v0();
                                                _49 = T22_Action::v0();
                                                _47 = f30_enqueue(_48, _1, _49);
                                                return _47;
                                            }
                                        }
                                        3 => {
                                            'b10: {
                                                _52 = T31_Next::v0();
                                                _51 = T30_Place::v0(_52);
                                                _50 = T29_Option::v1(_51);
                                                _6 = _50;
                                                _53 = T22_Action::v1();
                                                _7 = _53;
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
                _54 = rt::field::<_, bool>(&_3, 3, 0);
                'b12: {
                    'b13: {
                        _63 = <T29_Option as rt::Enum>::variant(_4, true);
                        match _63 as u32 {
                            1 => {
                            }
                            _ => {
                                break 'b13;
                            }
                        }
                        _63 = <T30_Place as rt::Enum>::variant(_4, true);
                        match _63 as u32 {
                            2 => {
                            }
                            _ => {
                                break 'b13;
                            }
                        }
                        _55 = true;
                        break 'b12;
                    }
                    'b14: {
                        _55 = false;
                        break 'b12;
                    }
                }
                if _55 {
                    if _54 {
                        _57 = T29_Option::v0();
                        _58 = T22_Action::v0();
                        _56 = f30_enqueue(_57, _1, _58);
                        return _56;
                    }
                    _59 = T29_Option::v0();
                    _6 = _59;
                }
            }
            _ => {
                rt::unreachable();
            }
        }
        _5 = T28_Plan { f0: _6, f1: _7, f2: _1, f3: false };
        return _5;
    }
    rt::unreachable()
}

/// `demos_follower::commit`
pub unsafe fn f16_commit(mut _0: *mut u8, mut _1: usize, mut _2: T29_Option, mut _3: T28_Plan) -> () {
    let mut _4: *mut u8;
    let mut _5: T29_Option;
    let mut _6: ();
    let mut _7: T29_Option;
    let mut _8: *mut u8;
    let mut _9: T37_Option;
    let mut _10: T37_Option;
    let mut _11: ();
    let mut _12: T29_Option;
    let mut _13: usize;
    let mut _14: usize;
    let mut _15: usize;
    let mut _16: usize;
    let mut _17: usize;
    let mut _18: T29_Option;
    let mut _19: u64;
    let mut _20: bool;
    let mut _21: bool;
    let mut _22: bool;
    _4 = _0.wrapping_add(const { rt::pick_layout(24, 28, 40) });
    _5 = _2;
    _7 = _3.f0;
    _6 = f31_write(_4, _1, _5, _7);
    _8 = _0.wrapping_add(const { rt::pick_layout(56, 60, 96) });
    _9 = f32_ticket(_2);
    _12 = _3.f0;
    _10 = f32_ticket(_12);
    _11 = f33_reindex(_8, _1, _9, _10);
    _15 = _0.wrapping_add(const { rt::pick(8, 16) }).cast::<usize>().read();
    _16 = f34_active(_2);
    _14 = rt::Int::sub(_15, _16);
    _18 = _3.f0;
    _17 = f34_active(_18);
    _13 = rt::Int::add(_14, _17);
    _0.wrapping_add(const { rt::pick(8, 16) }).cast::<usize>().write(_13);
    _19 = _3.f2;
    _0.wrapping_add(const { rt::pick_layout(12, 16, 24) }).cast::<u64>().write(_19);
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _21 = _0.wrapping_add(const { rt::pick_layout(20, 24, 32) }).cast::<bool>().read();
                    if _21 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _22 = _3.f3;
                if _22 {
                } else {
                    break 'b1;
                }
            }
            _20 = true;
            break 'b0;
        }
        _20 = false;
    }
    _0.wrapping_add(const { rt::pick_layout(20, 24, 32) }).cast::<bool>().write(_20);
    return ();
}

/// `core::option::impl-Option-T::is_none<demos_follower::Place>`
#[inline]
pub unsafe fn f17_is_none(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _5: u32;
    _5 = <T29_Option as rt::Enum>::variant(_0, true);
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
pub unsafe fn f18_front(mut _0: *mut u8) -> T33_Option {
    let mut _1: T33_Option;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: T34_generated_5515cc7a453fbe40;
    let mut _5: T35_Option;
    let mut _6: T34_generated_5515cc7a453fbe40;
    let mut _7: T33_Option;
    let mut _8: T32_generated_5515cc7a453fbe40;
    let mut _9: u64;
    let mut _10: usize;
    let mut _14: u32;
    _5 = f35_first_key_value(_0);
    _14 = rt::Enum::variant_of(&_5);
    match _14 as u32 {
        1 => {
            _6 = rt::field::<_, T34_generated_5515cc7a453fbe40>(&_5, 1, 0);
            _4 = _6;
        }
        0 => {
            _7 = T33_Option::v0();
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
    _8 = T32_generated_5515cc7a453fbe40 { f0: _9, f1: _10 };
    _1 = T33_Option::v1(_8);
    return _1;
}

/// `std::collections::btree_map::impl-BTreeMap-K-V::first_key_value<usize, demos_follower::Place, impl core::cmp::scalars::impl-Ord-for-usize>`
#[inline]
pub unsafe fn f19_first_key_value(mut _0: *mut u8) -> T35_Option {
    let mut _1: T35_Option;
    let mut _2: *mut u8;
    _2 = _0;
    _1 = f36_first_key_value(_2);
    return _1;
}

/// `std::collections::btree_map::impl-Drop-for-BTreeMap-K-V::drop<usize, demos_follower::Place, impl core::ops::impl-Drop-for-T<usize>, impl demos_follower::Place::impl-Drop, impl core::cmp::scalars::impl-Ord-for-usize>`
#[inline]
pub unsafe fn f21_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f38_drop(_1);
    return ();
}

/// `std::collections::btree_map::impl-Drop-for-BTreeMap-K-V::drop<u64, usize, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>, impl core::cmp::scalars::impl-Ord-for-u64>`
#[inline]
pub unsafe fn f22_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f39_drop(_1);
    return ();
}

/// `core::mem::drop<usize, impl core::ops::impl-Drop-for-T<usize>>`
#[inline]
pub unsafe fn f23_drop(mut _0: usize) -> () {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _6: ();
    {
        let mut storage = core::mem::MaybeUninit::<usize>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<usize>().write(_0);
        _2 = _1;
        _6 = f40_drop(_2);
        return ();
    }
    rt::unreachable()
}

/// `core::option::Option::impl-Drop::drop<usize, impl core::ops::impl-Drop-for-T<usize>>`
#[inline]
pub unsafe fn f24_drop(mut _0: *mut u8) -> () {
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
            _5 = f40_drop(_1);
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
pub unsafe fn f25_new() -> T4_RawMap {
    let mut _0: T4_RawMap;
    let mut _1: T5_Node;
    let mut _2: T11_Trend;
    let mut _3: T11_Trend;
    _1 = f41_new();
    _2 = f42_NO_TREND();
    _3 = f42_NO_TREND();
    _0 = T4_RawMap { f0: _1, f1: 0usize, f2: _2, f3: _3 };
    return _0;
}

/// `std::collections::btree_map::impl-BTreeMap-K-V::get<usize, demos_follower::Place, impl core::cmp::scalars::impl-Ord-for-usize, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>>`
#[inline]
pub unsafe fn f27_get(mut _0: *mut u8, mut _1: *mut u8) -> T36_Option {
    let mut _2: T36_Option;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = f44_get(_3, _1);
    return _2;
}

/// `core::option::impl-Option-T-5::copied<demos_follower::Place>`
#[inline]
pub unsafe fn f28_copied(mut _0: T36_Option) -> T29_Option {
    let mut _1: T29_Option;
    let mut _2: *mut u8;
    let mut _3: T30_Place;
    let mut _7: u32;
    _7 = rt::Enum::variant_of(&_0);
    match _7 as u32 {
        1 => {
            _2 = rt::field::<_, *mut u8>(&_0, 1, 0);
            _3 = _2.cast::<T30_Place>().read();
            _1 = T29_Option::v1(_3);
        }
        0 => {
            _1 = T29_Option::v0();
        }
        _ => {
            rt::unreachable();
        }
    }
    return _1;
}

/// `std::collections::btree_map::raw::impl-RawMap-K-V::len<usize, demos_follower::Place>`
/// `std::collections::btree_map::raw::impl-RawMap-K-V::len<u64, usize>`
pub unsafe fn f29_len(mut _0: *mut u8) -> usize {
    let mut _1: usize;
    _1 = _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().read();
    return _1;
}

/// `demos_follower::enqueue`
pub unsafe fn f30_enqueue(mut _0: T29_Option, mut _1: u64, mut _2: T22_Action) -> T28_Plan {
    let mut _3: T28_Plan;
    let mut _4: bool;
    let mut _5: T28_Plan;
    let mut _6: T29_Option;
    let mut _7: T22_Action;
    let mut _8: T29_Option;
    let mut _9: T30_Place;
    let mut _10: T22_Action;
    let mut _11: u64;
    _4 = _1 == 18446744073709551615u64;
    if _4 {
        _6 = _0;
        _7 = T22_Action::v5();
        _5 = T28_Plan { f0: _6, f1: _7, f2: _1, f3: false };
        return _5;
    }
    _9 = T30_Place::v1(_1);
    _8 = T29_Option::v1(_9);
    _10 = _2;
    _11 = rt::Int::add(_1, 1u64);
    _3 = T28_Plan { f0: _8, f1: _10, f2: _11, f3: false };
    return _3;
}

/// `demos_follower::write`
pub unsafe fn f31_write(mut _0: *mut u8, mut _1: usize, mut _2: T29_Option, mut _3: T29_Option) -> () {
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: T30_Place;
    let mut _7: T29_Option;
    let mut _8: *mut u8;
    let mut _9: usize;
    let mut _10: bool;
    let mut _11: *mut u8;
    let mut _12: T29_Option;
    let mut _14: *mut u8;
    let mut _15: *mut u8;
    let mut _19: u32;
    {
        let mut storage = core::mem::MaybeUninit::<usize>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T29_Option>::uninit();
            _5 = (&raw mut storage).cast::<u8>();
            _4.cast::<usize>().write(_1);
            _5.cast::<T29_Option>().write(_2);
            _19 = rt::Enum::variant_of(&_3);
            match _19 as u32 {
                1 => {
                    _6 = rt::field::<_, T30_Place>(&_3, 1, 0);
                    _8 = _0;
                    _9 = _4.cast::<usize>().read();
                    _7 = f45_insert(_8, _9, _6);
                }
                0 => {
                    _11 = _5;
                    _10 = f46_is_some(_11);
                    if _10 {
                        _15 = _4;
                        _14 = _0;
                        _12 = f47_remove(_14, _15);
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
pub unsafe fn f32_ticket(mut _0: T29_Option) -> T37_Option {
    let mut _1: *mut u8;
    let mut _2: T37_Option;
    let mut _3: u64;
    let mut _7: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T29_Option>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T29_Option>().write(_0);
        'b0: {
            'b1: {
                _7 = <T29_Option as rt::Enum>::variant(_1, true);
                match _7 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b1;
                    }
                }
                _7 = <T30_Place as rt::Enum>::variant(_1, true);
                match _7 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b1;
                    }
                }
                _3 = _1.wrapping_add(const { rt::pick_layout(4, 8, 8) }).cast::<u64>().read();
                _2 = T37_Option::v1(_3);
                break 'b0;
            }
            'b2: {
                _2 = T37_Option::v0();
                break 'b0;
            }
        }
        return _2;
    }
    rt::unreachable()
}

/// `demos_follower::reindex`
pub unsafe fn f33_reindex(mut _0: *mut u8, mut _1: usize, mut _2: T37_Option, mut _3: T37_Option) -> () {
    let mut _4: *mut u8;
    let mut _5: T38_generated_5515cc7a453fbe40;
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
        let mut storage = core::mem::MaybeUninit::<T38_generated_5515cc7a453fbe40>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _5 = T38_generated_5515cc7a453fbe40 { f0: _2, f1: _3 };
        _4.cast::<T38_generated_5515cc7a453fbe40>().write(_5);
        'b0: {
            _18 = <T37_Option as rt::Enum>::variant(_4, true);
            match _18 as u32 {
                0 => {
                    'b1: {
                        _18 = <T37_Option as rt::Enum>::variant(_4.wrapping_add(const { rt::pick_layout(12, 16, 16) }), true);
                        match _18 as u32 {
                            1 => {
                            }
                            _ => {
                                break 'b1;
                            }
                        }
                        _6 = _4.wrapping_add(const { rt::pick_layout(16, 24, 24) }).cast::<u64>().read();
                        _8 = _0;
                        _7 = f48_insert(_8, _6, _1);
                        break 'b0;
                    }
                }
                1 => {
                    'b2: {
                        {
                            let mut storage = core::mem::MaybeUninit::<u64>::uninit();
                            _9 = (&raw mut storage).cast::<u8>();
                            _18 = <T37_Option as rt::Enum>::variant(_4.wrapping_add(const { rt::pick_layout(12, 16, 16) }), true);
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
                            _11 = f49_remove(_13, _14);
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

/// `demos_follower::active`
pub unsafe fn f34_active(mut _0: T29_Option) -> usize {
    let mut _1: *mut u8;
    let mut _2: usize;
    let mut _3: bool;
    let mut _7: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T29_Option>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T29_Option>().write(_0);
        'b0: {
            'b1: {
                _7 = <T29_Option as rt::Enum>::variant(_1, true);
                match _7 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b1;
                    }
                }
                _7 = <T30_Place as rt::Enum>::variant(_1, true);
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
pub unsafe fn f35_first_key_value(mut _0: *mut u8) -> T35_Option {
    let mut _1: T35_Option;
    let mut _2: *mut u8;
    _2 = _0;
    _1 = f50_first_key_value(_2);
    return _1;
}

/// `std::collections::btree_map::leaves::impl-RawMap-K-V::first_key_value<usize, demos_follower::Place>`
#[inline]
pub unsafe fn f36_first_key_value(mut _0: *mut u8) -> T35_Option {
    let mut _1: T35_Option;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: bool;
    let mut _5: T35_Option;
    let mut _6: T34_generated_5515cc7a453fbe40;
    _3 = _0;
    _2 = f51_end_leaf(_3, true);
    _4 = f52_is_empty(_2);
    if _4 {
        _5 = T35_Option::v0();
        return _5;
    }
    _6 = f53_at(_2, 0usize);
    _1 = T35_Option::v1(_6);
    return _1;
}

/// `std::collections::btree_map::sorted::impl-Drop-for-Sorted-K-V::drop<usize, demos_follower::Place, impl core::ops::impl-Drop-for-T<usize>, impl demos_follower::Place::impl-Drop, impl core::cmp::scalars::impl-Ord-for-usize>`
#[inline]
pub unsafe fn f38_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f54_drop(_1);
    return ();
}

/// `std::collections::btree_map::sorted::impl-Drop-for-Sorted-K-V::drop<u64, usize, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>, impl core::cmp::scalars::impl-Ord-for-u64>`
#[inline]
pub unsafe fn f39_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f55_drop(_1);
    return ();
}

/// `core::ops::impl-Drop-for-T::drop<usize>`
/// `core::ops::impl-Drop-for-T::drop<u64>`
/// `std::collections::btree_map::block::impl-Drop-for-Block-K-V::drop<usize, demos_follower::Place>`
/// `core::ops::impl-Drop-for-T::drop<alloc::alloc::Global>`
/// `std::collections::btree_map::block::impl-Drop-for-Block-K-V::drop<u64, usize>`
/// `core::slot::impl-Drop-for-Slot-T::drop<usize>`
/// `core::slot::impl-Drop-for-Slot-T::drop<demos_follower::Place>`
/// `core::slot::impl-Drop-for-Slot-T::drop<u64>`
#[inline]
pub unsafe fn f40_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `std::collections::btree_map::node::impl-Node-K-V::new<usize, demos_follower::Place>`
/// `std::collections::btree_map::node::impl-Node-K-V::new<u64, usize>`
pub unsafe fn f41_new() -> T5_Node {
    let mut _0: T5_Node;
    let mut _1: T6_Row;
    let mut _2: T8_Vec;
    _1 = f56_new();
    _2 = f57_new();
    _0 = T5_Node { f0: _1, f1: _2 };
    return _0;
}

/// `std::collections::btree_map::search::NO_TREND`
#[inline]
pub unsafe fn f42_NO_TREND() -> T11_Trend {
    let mut _0: T11_Trend;
    _0 = T11_Trend { f0: 0u16 };
    return _0;
}

/// `std::collections::btree_map::raw::impl-RawMap-K-V-2::get<usize, demos_follower::Place, impl core::cmp::scalars::impl-Ord-for-usize, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>>`
#[inline]
pub unsafe fn f44_get(mut _0: *mut u8, mut _1: *mut u8) -> T36_Option {
    let mut _2: T36_Option;
    let mut _3: T34_generated_5515cc7a453fbe40;
    let mut _4: T35_Option;
    let mut _5: T34_generated_5515cc7a453fbe40;
    let mut _6: T36_Option;
    let mut _7: *mut u8;
    let mut _11: u32;
    _4 = f60_get_key_value(_0, _1);
    _11 = rt::Enum::variant_of(&_4);
    match _11 as u32 {
        1 => {
            _5 = rt::field::<_, T34_generated_5515cc7a453fbe40>(&_4, 1, 0);
            _3 = _5;
        }
        0 => {
            _6 = T36_Option::v0();
            return _6;
        }
        _ => {
            rt::unreachable();
        }
    }
    _7 = _3.f1;
    _2 = T36_Option::v1(rt::non_null_field(_7));
    return _2;
}

/// `std::collections::btree_map::impl-BTreeMap-K-V-2::insert<usize, demos_follower::Place, impl core::cmp::scalars::impl-Ord-for-usize, impl core::ops::impl-Drop-for-T<usize>, impl demos_follower::Place::impl-Drop>`
#[inline]
pub unsafe fn f45_insert(mut _0: *mut u8, mut _1: usize, mut _2: T30_Place) -> T29_Option {
    let mut _3: T29_Option;
    let mut _4: *mut u8;
    _4 = _0;
    _3 = f61_insert(_4, _1, _2);
    return _3;
}

/// `core::option::impl-Option-T::is_some<demos_follower::Place>`
#[inline]
pub unsafe fn f46_is_some(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _5: u32;
    _5 = <T29_Option as rt::Enum>::variant(_0, true);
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
pub unsafe fn f47_remove(mut _0: *mut u8, mut _1: *mut u8) -> T29_Option {
    let mut _2: T29_Option;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = f62_remove(_3, _1);
    return _2;
}

/// `std::collections::btree_map::impl-BTreeMap-K-V-2::insert<u64, usize, impl core::cmp::scalars::impl-Ord-for-u64, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>>`
#[inline]
pub unsafe fn f48_insert(mut _0: *mut u8, mut _1: u64, mut _2: usize) -> T0_Option {
    let mut _3: T0_Option;
    let mut _4: *mut u8;
    _4 = _0;
    _3 = f63_insert(_4, _1, _2);
    return _3;
}

/// `std::collections::btree_map::impl-BTreeMap-K-V-2::remove<u64, usize, impl core::cmp::scalars::impl-Ord-for-u64, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>>`
#[inline]
pub unsafe fn f49_remove(mut _0: *mut u8, mut _1: *mut u8) -> T0_Option {
    let mut _2: T0_Option;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = f64_remove(_3, _1);
    return _2;
}

/// `std::collections::btree_map::leaves::impl-RawMap-K-V::first_key_value<u64, usize>`
#[inline]
pub unsafe fn f50_first_key_value(mut _0: *mut u8) -> T35_Option {
    let mut _1: T35_Option;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: bool;
    let mut _5: T35_Option;
    let mut _6: T34_generated_5515cc7a453fbe40;
    _3 = _0;
    _2 = f51_end_leaf(_3, true);
    _4 = f52_is_empty(_2);
    if _4 {
        _5 = T35_Option::v0();
        return _5;
    }
    _6 = f67_at(_2, 0usize);
    _1 = T35_Option::v1(_6);
    return _1;
}

/// `std::collections::btree_map::leaves::end_leaf<usize, demos_follower::Place>`
/// `std::collections::btree_map::leaves::end_leaf<u64, usize>`
#[inline(always)]
pub unsafe fn f51_end_leaf(mut _0: *mut u8, mut _1: bool) -> *mut u8 {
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
            _5 = f68_len(_6);
            _4 = _5 > 0usize;
            if _4 {
                _8 = _3;
                _7 = f69_end_index(_8, _1);
                _10 = _3.wrapping_add(const { rt::pick(12, 16) });
                _9 = f70_at(_10, _7);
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
pub unsafe fn f52_is_empty(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _2: usize;
    _2 = f71_len(_0);
    _1 = _2 == 0usize;
    return _1;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::at<usize, demos_follower::Place>`
#[inline(always)]
pub unsafe fn f53_at(mut _0: *mut u8, mut _1: usize) -> T34_generated_5515cc7a453fbe40 {
    let mut _2: T34_generated_5515cc7a453fbe40;
    let mut _3: T41_RefSlice;
    let mut _4: T41_RefSlice;
    let mut _5: T43_generated_5515cc7a453fbe40;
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
    _5 = f72_slots(_6, _7, _8, _9);
    _3 = _5.f0;
    _4 = _5.f1;
    _15 = _1;
    _21 = _3.f1;
    _19 = _3.f0;
    _21 = rt::Int::sub(_21, _15);
    _21 = rt::Int::sub(_21, 1usize);
    _25 = _19.cast::<T39_Slot>().wrapping_add(_15).cast::<u8>();
    _14 = _25;
    _13 = f73_get(_14);
    _18 = _1;
    _21 = _4.f1;
    _19 = _4.f0;
    _21 = rt::Int::sub(_21, _18);
    _21 = rt::Int::sub(_21, 1usize);
    _25 = _19.cast::<T40_Slot>().wrapping_add(_18).cast::<u8>();
    _17 = _25;
    _16 = f73_get(_17);
    _2 = T34_generated_5515cc7a453fbe40 { f0: rt::non_null_field(_13), f1: rt::non_null_field(_16) };
    return _2;
}

/// `std::collections::btree_map::raw::impl-Drop-for-RawMap-K-V::drop<usize, demos_follower::Place, impl core::ops::impl-Drop-for-T<usize>, impl demos_follower::Place::impl-Drop>`
#[inline]
pub unsafe fn f54_drop(mut _0: *mut u8) -> () {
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
                    _3 = f75_needs_drop();
                    if _3 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _4 = f76_needs_drop();
                if _4 {
                } else {
                    break 'b1;
                }
            }
            _7 = _1;
            _8 = f77_clear(_7);
            _1.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().write(0usize);
            break 'b0;
        }
    }
    _9 = _0;
    _13 = f78_drop(_9);
    return ();
}

/// `std::collections::btree_map::raw::impl-Drop-for-RawMap-K-V::drop<u64, usize, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>>`
#[inline]
pub unsafe fn f55_drop(mut _0: *mut u8) -> () {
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
                    _3 = f75_needs_drop();
                    if _3 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _4 = f75_needs_drop();
                if _4 {
                } else {
                    break 'b1;
                }
            }
            _7 = _1;
            _8 = f80_clear(_7);
            _1.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().write(0usize);
            break 'b0;
        }
    }
    _9 = _0;
    _13 = f81_drop(_9);
    return ();
}

/// `std::collections::btree_map::row::impl-Row-K-V::new<usize, demos_follower::Place>`
/// `std::collections::btree_map::row::impl-Row-K-V::new<u64, usize>`
#[inline]
pub unsafe fn f56_new() -> T6_Row {
    let mut _0: T6_Row;
    let mut _1: T7_Block;
    _1 = f82_empty();
    _0 = T6_Row { f0: _1, f1: 0u16, f2: 0u16, f3: 0u16, f4: 0u16 };
    return _0;
}

/// `alloc::vec::impl-Vec-T::new<std::collections::btree_map::node::Node<usize, demos_follower::Place>>`
/// `alloc::vec::impl-Vec-T::new<std::collections::btree_map::node::Node<u64, usize>>`
#[inline]
pub unsafe fn f57_new() -> T8_Vec {
    let mut _0: T8_Vec;
    let mut _1: usize;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T9_Header;
    let mut _6: T10_Global;
    _1 = f83_dangling_address();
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
pub unsafe fn f60_get_key_value(mut _0: *mut u8, mut _1: *mut u8) -> T35_Option {
    let mut _2: T35_Option;
    let mut _3: T7_Block;
    _3 = T7_Block { f0: rt::non_null_field(_1) };
    _2 = f86_get_by(_0, _3);
    return _2;
}

/// `std::collections::btree_map::raw::impl-RawMap-K-V-3::insert<usize, demos_follower::Place, impl core::cmp::scalars::impl-Ord-for-usize, impl core::ops::impl-Drop-for-T<usize>, impl demos_follower::Place::impl-Drop>`
pub unsafe fn f61_insert(mut _0: *mut u8, mut _1: usize, mut _2: T30_Place) -> T29_Option {
    let mut _3: T29_Option;
    let mut _5: *mut u8;
    let mut _6: usize;
    let mut _7: T30_Place;
    let mut _8: T10_Global;
    _6 = _1;
    _7 = _2;
    _8 = T10_Global {  };
    _5 = _0;
    _3 = f87_insert_by(_5, _6, _7, _8);
    return _3;
}

/// `std::collections::btree_map::raw::impl-RawMap-K-V-3::remove<usize, demos_follower::Place, impl core::cmp::scalars::impl-Ord-for-usize, impl core::ops::impl-Drop-for-T<usize>, impl demos_follower::Place::impl-Drop, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>>`
pub unsafe fn f62_remove(mut _0: *mut u8, mut _1: *mut u8) -> T29_Option {
    let mut _2: T29_Option;
    let mut _3: T30_Place;
    let mut _4: *mut u8;
    let mut _5: T47_Option;
    let mut _6: *mut u8;
    let mut _7: T46_generated_5515cc7a453fbe40;
    let mut _8: T29_Option;
    let mut _9: *mut u8;
    let mut _12: u32;
    let mut _13: ();
    {
        let mut storage = core::mem::MaybeUninit::<T46_generated_5515cc7a453fbe40>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _6 = _0;
        _5 = f88_remove_entry(_6, _1);
        _12 = rt::Enum::variant_of(&_5);
        match _12 as u32 {
            1 => {
                _7 = rt::field::<_, T46_generated_5515cc7a453fbe40>(&_5, 1, 0);
                _4.cast::<T46_generated_5515cc7a453fbe40>().write(_7);
            }
            0 => {
                _8 = T29_Option::v0();
                return _8;
            }
            _ => {
                rt::unreachable();
            }
        }
        _3 = _4.wrapping_add(const { rt::pick_layout(4, 8, 8) }).cast::<T30_Place>().read();
        _9 = _4;
        _13 = f40_drop(_9);
    }
    _2 = T29_Option::v1(_3);
    return _2;
}

/// `std::collections::btree_map::raw::impl-RawMap-K-V-3::insert<u64, usize, impl core::cmp::scalars::impl-Ord-for-u64, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>>`
pub unsafe fn f63_insert(mut _0: *mut u8, mut _1: u64, mut _2: usize) -> T0_Option {
    let mut _3: T0_Option;
    let mut _5: *mut u8;
    let mut _6: u64;
    let mut _7: usize;
    let mut _8: T10_Global;
    _6 = _1;
    _7 = _2;
    _8 = T10_Global {  };
    _5 = _0;
    _3 = f89_insert_by(_5, _6, _7, _8);
    return _3;
}

/// `std::collections::btree_map::raw::impl-RawMap-K-V-3::remove<u64, usize, impl core::cmp::scalars::impl-Ord-for-u64, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>>`
pub unsafe fn f64_remove(mut _0: *mut u8, mut _1: *mut u8) -> T0_Option {
    let mut _2: T0_Option;
    let mut _3: usize;
    let mut _4: *mut u8;
    let mut _5: T33_Option;
    let mut _6: *mut u8;
    let mut _7: T32_generated_5515cc7a453fbe40;
    let mut _8: T0_Option;
    let mut _9: *mut u8;
    let mut _12: u32;
    let mut _13: ();
    {
        let mut storage = core::mem::MaybeUninit::<T32_generated_5515cc7a453fbe40>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _6 = _0;
        _5 = f90_remove_entry(_6, _1);
        _12 = rt::Enum::variant_of(&_5);
        match _12 as u32 {
            1 => {
                _7 = rt::field::<_, T32_generated_5515cc7a453fbe40>(&_5, 1, const { rt::pick_layout(4, 8, 8) });
                _4.cast::<T32_generated_5515cc7a453fbe40>().write(_7);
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
        _13 = f40_drop(_9);
    }
    _2 = T0_Option::v1(_3);
    return _2;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::at<u64, usize>`
#[inline(always)]
pub unsafe fn f67_at(mut _0: *mut u8, mut _1: usize) -> T34_generated_5515cc7a453fbe40 {
    let mut _2: T34_generated_5515cc7a453fbe40;
    let mut _3: T41_RefSlice;
    let mut _4: T41_RefSlice;
    let mut _5: T43_generated_5515cc7a453fbe40;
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
    _5 = f96_slots(_6, _7, _8, _9);
    _3 = _5.f0;
    _4 = _5.f1;
    _15 = _1;
    _21 = _3.f1;
    _19 = _3.f0;
    _21 = rt::Int::sub(_21, _15);
    _21 = rt::Int::sub(_21, 1usize);
    _25 = _19.cast::<T48_Slot>().wrapping_add(_15).cast::<u8>();
    _14 = _25;
    _13 = f73_get(_14);
    _18 = _1;
    _21 = _4.f1;
    _19 = _4.f0;
    _21 = rt::Int::sub(_21, _18);
    _21 = rt::Int::sub(_21, 1usize);
    _25 = _19.cast::<T39_Slot>().wrapping_add(_18).cast::<u8>();
    _17 = _25;
    _16 = f73_get(_17);
    _2 = T34_generated_5515cc7a453fbe40 { f0: rt::non_null_field(_13), f1: rt::non_null_field(_16) };
    return _2;
}

/// `alloc::vec::impl-Vec-T-A-2::len<std::collections::btree_map::node::Node<usize, demos_follower::Place>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::impl-Vec-T-A-2::len<std::collections::btree_map::node::Node<u64, usize>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f68_len(mut _0: *mut u8) -> usize {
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
pub unsafe fn f69_end_index(mut _0: *mut u8, mut _1: bool) -> usize {
    let mut _2: usize;
    if _1 {
        _2 = 0usize;
    } else {
        _2 = f71_len(_0);
    }
    return _2;
}

/// `alloc::vec::at<std::collections::btree_map::node::Node<usize, demos_follower::Place>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::at<std::collections::btree_map::node::Node<u64, usize>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::at_mut<std::collections::btree_map::node::Node<usize, demos_follower::Place>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::at_mut<std::collections::btree_map::node::Node<u64, usize>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f70_at(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    _4 = _0;
    _3 = _4;
    _6 = rt::non_null(_3.cast::<*mut u8>().read());
    _5 = f98_slot(_6, _1);
    _2 = _5;
    return _2;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::len<usize, demos_follower::Place>`
/// `std::collections::btree_map::row::impl-Row-K-V-2::len<u64, usize>`
#[inline(always)]
pub unsafe fn f71_len(mut _0: *mut u8) -> usize {
    let mut _1: usize;
    let mut _2: u16;
    _2 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
    _1 = _2 as usize;
    return _1;
}

/// `std::collections::btree_map::block::impl-Block-K-V-2::slots<usize, demos_follower::Place>`
#[inline(always)]
pub unsafe fn f72_slots(mut _0: *mut u8, mut _1: usize, mut _2: usize, mut _3: usize) -> T43_generated_5515cc7a453fbe40 {
    let mut _4: T43_generated_5515cc7a453fbe40;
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
    let mut _25: T41_RefSlice;
    let mut _26: T41_RefSlice;
    let mut _27: *mut u8;
    let mut _28: T41_RefSlice;
    let mut _29: T41_RefSlice;
    let mut _30: *mut u8;
    let mut _31: *mut u8;
    let mut _33: usize;
    _11 = size_of::<T39_Slot>();
    _12 = size_of::<T40_Slot>();
    _13 = rt::non_null(_0.cast::<*mut u8>().read());
    _5 = _13;
    _14 = align_of::<usize>();
    _15 = align_of::<T30_Place>();
    _6 = f99_alignment(_14, _15);
    _17 = _5.addr();
    _16 = f100_usable(_17, _2, _6);
    _7 = _5.with_addr(_16);
    _18 = size_of::<usize>();
    _19 = size_of::<T30_Place>();
    _20 = align_of::<T30_Place>();
    _8 = f101_distance_by(_3, _1, _2, _18, _19, _20);
    _21 = _7;
    _24 = _7;
    _23 = _24.addr();
    _22 = rt::Int::add(_23, _8);
    _9 = _21.with_addr(_22);
    _10 = rt::Int::sub(_2, _1);
    _27 = _7;
    _26 = f102_from_raw_parts(_27, _10);
    _33 = _26.f1;
    _31 = _26.f0;
    _25 = T41_RefSlice { f0: rt::non_null_field(_31), f1: _33 };
    _30 = _9;
    _29 = f102_from_raw_parts(_30, _10);
    _33 = _29.f1;
    _31 = _29.f0;
    _28 = T41_RefSlice { f0: rt::non_null_field(_31), f1: _33 };
    _4 = T43_generated_5515cc7a453fbe40 { f0: _25, f1: _28 };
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
pub unsafe fn f73_get(mut _0: *mut u8) -> *mut u8 {
    let mut _1: *mut u8;
    _1 = _0;
    return _1;
}

/// `core::mem::needs_drop<usize, impl core::ops::impl-Drop-for-T<usize>>`
/// `core::mem::needs_drop<u64, impl core::ops::impl-Drop-for-T<u64>>`
#[inline]
pub unsafe fn f75_needs_drop() -> bool {
    let mut _0: bool;
    let mut _1: bool;
    _1 = f104_drops_nothing();
    _0 = !_1;
    return _0;
}

/// `core::mem::needs_drop<demos_follower::Place, impl demos_follower::Place::impl-Drop>`
#[inline]
pub unsafe fn f76_needs_drop() -> bool {
    let mut _0: bool;
    let mut _1: bool;
    _1 = f105_drops_nothing();
    _0 = !_1;
    return _0;
}

/// `std::collections::btree_map::node::impl-Node-K-V-3::clear<usize, demos_follower::Place, impl core::ops::impl-Drop-for-T<usize>, impl demos_follower::Place::impl-Drop>`
pub unsafe fn f77_clear(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: T41_RefSlice;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: T41_RefSlice;
    let mut _10: usize;
    let mut _11: *mut u8;
    let mut _12: ();
    let mut _13: T47_Option;
    let mut _14: *mut u8;
    let mut _15: *mut u8;
    let mut _16: T46_generated_5515cc7a453fbe40;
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
    _3 = f106_deref_mut(_5);
    _4 = 0usize;
    'b0: {
        'l1: loop {
            _7 = _4;
            _22 = _3.f1;
            _20 = _3.f0;
            _9 = T41_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
            _8 = f107_len(_9);
            _6 = _7 < _8;
            if _6 {
                _10 = _4;
                _22 = _3.f1;
                _20 = _3.f0;
                _22 = rt::Int::sub(_22, _10);
                _22 = rt::Int::sub(_22, 1usize);
                _26 = _20.cast::<T5_Node>().wrapping_add(_10).cast::<u8>();
                _11 = _26;
                _12 = f77_clear(_11);
                'b2: {
                    'b3: {
                        {
                            let mut storage = core::mem::MaybeUninit::<T46_generated_5515cc7a453fbe40>::uninit();
                            _15 = (&raw mut storage).cast::<u8>();
                            _14 = _1;
                            _13 = f108_pop_first(_14);
                            _23 = rt::Enum::variant_of(&_13);
                            match _23 as u32 {
                                1 => {
                                }
                                _ => {
                                    break 'b3;
                                }
                            }
                            _16 = rt::field::<_, T46_generated_5515cc7a453fbe40>(&_13, 1, 0);
                            _15.cast::<T46_generated_5515cc7a453fbe40>().write(_16);
                            _20 = _15;
                            _24 = f109_drop(_20);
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
    _17 = f56_new();
    _20 = _1;
    _24 = f110_drop(_20);
    _20.cast::<T6_Row>().write(_17);
    _18 = _2;
    _19 = f111_truncate(_18, 0usize);
    return ();
}

/// `std::collections::btree_map::node::impl-Drop-for-Node-K-V::drop<usize, demos_follower::Place, impl core::ops::impl-Drop-for-T<usize>, impl demos_follower::Place::impl-Drop>`
#[inline(never)]
pub unsafe fn f78_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f110_drop(_1);
    _1 = _0.wrapping_add(const { rt::pick(12, 16) });
    _5 = f112_drop(_1);
    return ();
}

/// `std::collections::btree_map::node::impl-Node-K-V-3::clear<u64, usize, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>>`
pub unsafe fn f80_clear(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: T41_RefSlice;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: T41_RefSlice;
    let mut _10: usize;
    let mut _11: *mut u8;
    let mut _12: ();
    let mut _13: T33_Option;
    let mut _14: *mut u8;
    let mut _15: *mut u8;
    let mut _16: T32_generated_5515cc7a453fbe40;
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
    _3 = f106_deref_mut(_5);
    _4 = 0usize;
    'b0: {
        'l1: loop {
            _7 = _4;
            _22 = _3.f1;
            _20 = _3.f0;
            _9 = T41_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
            _8 = f107_len(_9);
            _6 = _7 < _8;
            if _6 {
                _10 = _4;
                _22 = _3.f1;
                _20 = _3.f0;
                _22 = rt::Int::sub(_22, _10);
                _22 = rt::Int::sub(_22, 1usize);
                _26 = _20.cast::<T5_Node>().wrapping_add(_10).cast::<u8>();
                _11 = _26;
                _12 = f80_clear(_11);
                'b2: {
                    'b3: {
                        {
                            let mut storage = core::mem::MaybeUninit::<T32_generated_5515cc7a453fbe40>::uninit();
                            _15 = (&raw mut storage).cast::<u8>();
                            _14 = _1;
                            _13 = f116_pop_first(_14);
                            _23 = rt::Enum::variant_of(&_13);
                            match _23 as u32 {
                                1 => {
                                }
                                _ => {
                                    break 'b3;
                                }
                            }
                            _16 = rt::field::<_, T32_generated_5515cc7a453fbe40>(&_13, 1, const { rt::pick_layout(4, 8, 8) });
                            _15.cast::<T32_generated_5515cc7a453fbe40>().write(_16);
                            _20 = _15;
                            _24 = f117_drop(_20);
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
    _17 = f56_new();
    _20 = _1;
    _24 = f118_drop(_20);
    _20.cast::<T6_Row>().write(_17);
    _18 = _2;
    _19 = f119_truncate(_18, 0usize);
    return ();
}

/// `std::collections::btree_map::node::impl-Drop-for-Node-K-V::drop<u64, usize, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>>`
#[inline(never)]
pub unsafe fn f81_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f118_drop(_1);
    _1 = _0.wrapping_add(const { rt::pick(12, 16) });
    _5 = f120_drop(_1);
    return ();
}

/// `std::collections::btree_map::block::impl-Block-K-V::empty<usize, demos_follower::Place>`
/// `std::collections::btree_map::block::impl-Block-K-V::empty<u64, usize>`
#[inline]
pub unsafe fn f82_empty() -> T7_Block {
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
pub unsafe fn f83_dangling_address() -> usize {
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
pub unsafe fn f86_get_by(mut _0: *mut u8, mut _1: T7_Block) -> T35_Option {
    let mut _2: T35_Option;
    let mut _3: *mut u8;
    let mut _4: usize;
    _3 = _0;
    _4 = _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().read();
    _2 = f121_look_up(_3, _4, _1);
    return _2;
}

/// `std::collections::btree_map::by_key::impl-RawMap-K-V-2::insert_by<usize, demos_follower::Place, impl core::ops::impl-Drop-for-T<usize>, impl demos_follower::Place::impl-Drop, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<usize, impl core::cmp::scalars::impl-Ord-for-usize>>`
#[inline(never)]
pub unsafe fn f87_insert_by(mut _0: *mut u8, mut _1: usize, mut _2: T30_Place, mut _3: T10_Global) -> T29_Option {
    let mut _4: *mut u8;
    let mut _5: T29_Option;
    let mut _6: *mut u8;
    let mut _7: T56_Result;
    let mut _8: T57_Position;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: T58_generated_6fd323230fcf4bdc;
    let mut _12: *mut u8;
    let mut _13: T11_Trend;
    let mut _14: usize;
    let mut _15: T55_Key;
    let mut _16: *mut u8;
    let mut _17: usize;
    let mut _18: T29_Option;
    let mut _19: T30_Place;
    let mut _20: T34_generated_5515cc7a453fbe40;
    let mut _21: *mut u8;
    let mut _22: *mut u8;
    let mut _23: usize;
    let mut _24: *mut u8;
    let mut _25: T11_Trend;
    let mut _26: T11_Trend;
    let mut _27: bool;
    let mut _28: T57_Position;
    let mut _30: *mut u8;
    let mut _31: T57_Position;
    let mut _32: T46_generated_5515cc7a453fbe40;
    let mut _33: usize;
    let mut _34: T29_Option;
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
        _15 = T55_Key { f0: rt::non_null_field(_16), f1: _3 };
        _11 = f122_find_mut(_12, _13, _14, _15);
        _6 = _11.f0;
        _7 = _11.f1;
        _8 = _11.f2;
        _43 = rt::Enum::variant_of(&_7);
        match _43 as u32 {
            0 => {
                _17 = rt::field::<_, usize>(&_7, 0, const { rt::pick(4, 8) });
                _21 = _6;
                _20 = f123_at_mut(_21, _17);
                _40 = _20.f1;
                _22 = _40;
                _19 = f124_replace(_22, _2);
                _18 = T29_Option::v1(_19);
                _40 = _4;
                _44 = f40_drop(_40);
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
        _10 = f71_len(_24);
        _26 = _0.wrapping_add(const { rt::pick(28, 48) }).cast::<T11_Trend>().read();
        _25 = f125_after(_26, _9, _10);
        _0.wrapping_add(const { rt::pick(28, 48) }).cast::<T11_Trend>().write(_25);
        _27 = _10 >= 63usize;
        if _27 {
            _31 = _8;
            _33 = _4.cast::<usize>().read();
            _32 = T46_generated_5515cc7a453fbe40 { f0: _33, f1: _2 };
            _30 = _0;
            _28 = f126_insert_at(_30, _31, _32);
            _34 = T29_Option::v0();
            return _34;
        }
        _35 = _6;
        _37 = _4.cast::<usize>().read();
        _36 = f127_insert(_35, _9, _37, _2);
        _39 = _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().read();
        _38 = f128_one_more(_39);
        _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().write(_38);
        _5 = T29_Option::v0();
        return _5;
    }
    rt::unreachable()
}

/// `std::collections::btree_map::methods::impl-RawMap-K-V-3::remove_entry<usize, demos_follower::Place, impl core::cmp::scalars::impl-Ord-for-usize, impl core::ops::impl-Drop-for-T<usize>, impl demos_follower::Place::impl-Drop, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>>`
pub unsafe fn f88_remove_entry(mut _0: *mut u8, mut _1: *mut u8) -> T47_Option {
    let mut _2: T47_Option;
    let mut _4: *mut u8;
    let mut _5: T7_Block;
    _5 = T7_Block { f0: rt::non_null_field(_1) };
    _4 = _0;
    _2 = f129_remove_by(_4, _5);
    return _2;
}

/// `std::collections::btree_map::by_key::impl-RawMap-K-V-2::insert_by<u64, usize, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<u64, impl core::cmp::scalars::impl-Ord-for-u64>>`
#[inline(never)]
pub unsafe fn f89_insert_by(mut _0: *mut u8, mut _1: u64, mut _2: usize, mut _3: T10_Global) -> T0_Option {
    let mut _4: *mut u8;
    let mut _5: T0_Option;
    let mut _6: *mut u8;
    let mut _7: T56_Result;
    let mut _8: T57_Position;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: T58_generated_6fd323230fcf4bdc;
    let mut _12: *mut u8;
    let mut _13: T11_Trend;
    let mut _14: usize;
    let mut _15: T55_Key;
    let mut _16: *mut u8;
    let mut _17: usize;
    let mut _18: T0_Option;
    let mut _19: usize;
    let mut _20: T34_generated_5515cc7a453fbe40;
    let mut _21: *mut u8;
    let mut _22: *mut u8;
    let mut _23: usize;
    let mut _24: *mut u8;
    let mut _25: T11_Trend;
    let mut _26: T11_Trend;
    let mut _27: bool;
    let mut _28: T57_Position;
    let mut _30: *mut u8;
    let mut _31: T57_Position;
    let mut _32: T32_generated_5515cc7a453fbe40;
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
        _15 = T55_Key { f0: rt::non_null_field(_16), f1: _3 };
        _11 = f130_find_mut(_12, _13, _14, _15);
        _6 = _11.f0;
        _7 = _11.f1;
        _8 = _11.f2;
        _43 = rt::Enum::variant_of(&_7);
        match _43 as u32 {
            0 => {
                _17 = rt::field::<_, usize>(&_7, 0, const { rt::pick(4, 8) });
                _21 = _6;
                _20 = f131_at_mut(_21, _17);
                _40 = _20.f1;
                _22 = _40;
                _19 = f132_replace(_22, _2);
                _18 = T0_Option::v1(_19);
                _40 = _4;
                _44 = f40_drop(_40);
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
        _10 = f71_len(_24);
        _26 = _0.wrapping_add(const { rt::pick(28, 48) }).cast::<T11_Trend>().read();
        _25 = f125_after(_26, _9, _10);
        _0.wrapping_add(const { rt::pick(28, 48) }).cast::<T11_Trend>().write(_25);
        _27 = _10 >= 63usize;
        if _27 {
            _31 = _8;
            _33 = _4.cast::<u64>().read();
            _32 = T32_generated_5515cc7a453fbe40 { f0: _33, f1: _2 };
            _30 = _0;
            _28 = f133_insert_at(_30, _31, _32);
            _34 = T0_Option::v0();
            return _34;
        }
        _35 = _6;
        _37 = _4.cast::<u64>().read();
        _36 = f134_insert(_35, _9, _37, _2);
        _39 = _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().read();
        _38 = f128_one_more(_39);
        _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().write(_38);
        _5 = T0_Option::v0();
        return _5;
    }
    rt::unreachable()
}

/// `std::collections::btree_map::methods::impl-RawMap-K-V-3::remove_entry<u64, usize, impl core::cmp::scalars::impl-Ord-for-u64, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>>`
pub unsafe fn f90_remove_entry(mut _0: *mut u8, mut _1: *mut u8) -> T33_Option {
    let mut _2: T33_Option;
    let mut _4: *mut u8;
    let mut _5: T7_Block;
    _5 = T7_Block { f0: rt::non_null_field(_1) };
    _4 = _0;
    _2 = f135_remove_by(_4, _5);
    return _2;
}

/// `std::collections::btree_map::block::impl-Block-K-V-2::slots<u64, usize>`
#[inline(always)]
pub unsafe fn f96_slots(mut _0: *mut u8, mut _1: usize, mut _2: usize, mut _3: usize) -> T43_generated_5515cc7a453fbe40 {
    let mut _4: T43_generated_5515cc7a453fbe40;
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
    let mut _25: T41_RefSlice;
    let mut _26: T41_RefSlice;
    let mut _27: *mut u8;
    let mut _28: T41_RefSlice;
    let mut _29: T41_RefSlice;
    let mut _30: *mut u8;
    let mut _31: *mut u8;
    let mut _33: usize;
    _11 = size_of::<T48_Slot>();
    _12 = size_of::<T39_Slot>();
    _13 = rt::non_null(_0.cast::<*mut u8>().read());
    _5 = _13;
    _14 = align_of::<u64>();
    _15 = align_of::<usize>();
    _6 = f99_alignment(_14, _15);
    _17 = _5.addr();
    _16 = f100_usable(_17, _2, _6);
    _7 = _5.with_addr(_16);
    _18 = size_of::<u64>();
    _19 = size_of::<usize>();
    _20 = align_of::<usize>();
    _8 = f101_distance_by(_3, _1, _2, _18, _19, _20);
    _21 = _7;
    _24 = _7;
    _23 = _24.addr();
    _22 = rt::Int::add(_23, _8);
    _9 = _21.with_addr(_22);
    _10 = rt::Int::sub(_2, _1);
    _27 = _7;
    _26 = f102_from_raw_parts(_27, _10);
    _33 = _26.f1;
    _31 = _26.f0;
    _25 = T41_RefSlice { f0: rt::non_null_field(_31), f1: _33 };
    _30 = _9;
    _29 = f102_from_raw_parts(_30, _10);
    _33 = _29.f1;
    _31 = _29.f0;
    _28 = T41_RefSlice { f0: rt::non_null_field(_31), f1: _33 };
    _4 = T43_generated_5515cc7a453fbe40 { f0: _25, f1: _28 };
    return _4;
}

/// `alloc::vec::slot<std::collections::btree_map::node::Node<usize, demos_follower::Place>>`
/// `alloc::vec::slot<std::collections::btree_map::node::Node<u64, usize>>`
#[inline]
pub unsafe fn f98_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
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
pub unsafe fn f99_alignment(mut _0: usize, mut _1: usize) -> usize {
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
pub unsafe fn f100_usable(mut _0: usize, mut _1: usize, mut _2: usize) -> usize {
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
pub unsafe fn f101_distance_by(mut _0: usize, mut _1: usize, mut _2: usize, mut _3: usize, mut _4: usize, mut _5: usize) -> usize {
    let mut _6: usize;
    let mut _7: bool;
    let mut _8: usize;
    _7 = f138_has_shortcut(_3, _4);
    if _7 {
        _8 = _0;
        return _8;
    }
    _6 = f139_distance(_1, _2, _3, _4, _5);
    return _6;
}

/// `core::slice::from_raw_parts<core::slot::Slot<usize>>`
/// `core::slice::from_raw_parts<core::slot::Slot<demos_follower::Place>>`
/// `core::slice::from_raw_parts<core::slot::Slot<u64>>`
#[inline]
pub unsafe fn f102_from_raw_parts(mut _0: *mut u8, mut _1: usize) -> T41_RefSlice {
    let mut _2: T41_RefSlice;
    let mut _3: T41_RefSlice;
    let mut _4: T41_RefSlice;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _8: usize;
    _5 = _0;
    _4 = T41_RefSlice { f0: rt::non_null_field(_5), f1: _1 };
    _8 = _4.f1;
    _6 = _4.f0;
    _3 = T41_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _8 = _3.f1;
    _6 = _3.f0;
    _2 = T41_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    return _2;
}

/// `core::ops::impl-Drop-for-T::drops_nothing<usize>`
/// `core::ops::impl-Drop-for-T::drops_nothing<u64>`
/// `core::slot::impl-Drop-for-Slot-T::drops_nothing<usize>`
/// `core::slot::impl-Drop-for-Slot-T::drops_nothing<demos_follower::Place>`
/// `core::slot::impl-Drop-for-Slot-T::drops_nothing<u64>`
#[inline]
pub unsafe fn f104_drops_nothing() -> bool {
    let mut _0: bool;
    _0 = true;
    return _0;
}

/// `core::ops::Drop::drops_nothing<demos_follower::Place, impl demos_follower::Place::impl-Drop>`
/// `core::ops::Drop::drops_nothing<std::collections::btree_map::node::Node<usize, demos_follower::Place>, impl std::collections::btree_map::node::impl-Drop-for-Node-K-V<usize, demos_follower::Place, impl core::ops::impl-Drop-for-T<usize>, impl demos_follower::Place::impl-Drop>>`
/// `core::ops::Drop::drops_nothing<std::collections::btree_map::node::Node<u64, usize>, impl std::collections::btree_map::node::impl-Drop-for-Node-K-V<u64, usize, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>>>`
#[inline]
pub unsafe fn f105_drops_nothing() -> bool {
    let mut _0: bool;
    _0 = false;
    return _0;
}

/// `alloc::vec::impl-DerefSliceMut-for-Vec-T-A::deref_mut<std::collections::btree_map::node::Node<usize, demos_follower::Place>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::impl-DerefSliceMut-for-Vec-T-A::deref_mut<std::collections::btree_map::node::Node<u64, usize>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f106_deref_mut(mut _0: *mut u8) -> T41_RefSlice {
    let mut _1: T41_RefSlice;
    let mut _2: T41_RefSlice;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T41_RefSlice;
    let mut _6: T41_RefSlice;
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
    _6 = f140_from_raw_parts_mut(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T41_RefSlice { f0: rt::non_null_field(_10), f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T41_RefSlice { f0: rt::non_null_field(_10), f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T41_RefSlice { f0: rt::non_null_field(_10), f1: _12 };
    return _1;
}

/// `core::slice::impl-RefSlice-a-T-3::len<std::collections::btree_map::node::Node<usize, demos_follower::Place>>`
/// `core::slice::impl-RefSlice-a-T-3::len<std::collections::btree_map::node::Node<u64, usize>>`
/// `core::slice::impl-RefSlice-a-T-3::len<usize>`
/// `core::slice::impl-RefSlice-a-T-3::len<u64>`
/// `core::slice::impl-RefSlice-a-T-3::len<core::slot::Slot<usize>>`
/// `core::slice::impl-RefSlice-a-T-3::len<core::slot::Slot<u64>>`
/// `core::slice::impl-RefSlice-a-T-3::len<core::slot::Slot<demos_follower::Place>>`
/// `core::slice::impl-RefSlice-a-T-3::len<u8>`
#[inline]
pub unsafe fn f107_len(mut _0: T41_RefSlice) -> usize {
    let mut _1: usize;
    _1 = _0.f1;
    return _1;
}

/// `std::collections::btree_map::row::impl-Row-K-V::pop_first<usize, demos_follower::Place>`
#[inline]
pub unsafe fn f108_pop_first(mut _0: *mut u8) -> T47_Option {
    let mut _1: T47_Option;
    let mut _2: usize;
    let mut _3: T41_RefSlice;
    let mut _4: T41_RefSlice;
    let mut _5: T46_generated_5515cc7a453fbe40;
    let mut _6: bool;
    let mut _7: u16;
    let mut _8: T47_Option;
    let mut _9: u16;
    let mut _10: T43_generated_5515cc7a453fbe40;
    let mut _12: *mut u8;
    let mut _13: usize;
    let mut _14: usize;
    let mut _15: u16;
    let mut _16: u16;
    let mut _17: usize;
    let mut _18: usize;
    let mut _19: *mut u8;
    let mut _20: T30_Place;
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
        _8 = T47_Option::v0();
        return _8;
    }
    _9 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _2 = _9 as usize;
    _15 = _0.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _13 = _15 as usize;
    _16 = _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _14 = _16 as usize;
    _12 = _0;
    _10 = f141_slots_mut_by(_12, _2, _13, _14);
    _3 = _10.f0;
    _4 = _10.f1;
    _18 = 0usize;
    _40 = _3.f1;
    _38 = _3.f0;
    _40 = rt::Int::sub(_40, _18);
    _40 = rt::Int::sub(_40, 1usize);
    _44 = _38.cast::<T39_Slot>().wrapping_add(_18).cast::<u8>();
    _19 = _44;
    _17 = f142_take(_19);
    _21 = 0usize;
    _40 = _4.f1;
    _38 = _4.f0;
    _40 = rt::Int::sub(_40, _21);
    _40 = rt::Int::sub(_40, 1usize);
    _44 = _38.cast::<T40_Slot>().wrapping_add(_21).cast::<u8>();
    _22 = _44;
    _20 = f143_take(_22);
    _5 = T46_generated_5515cc7a453fbe40 { f0: _17, f1: _20 };
    _25 = rt::Int::add(_2, 1usize);
    _24 = _0;
    _26 = f144_move_start(_24, _2, _25);
    _27 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _28 = rt::Int::add(_27, 1u16);
    _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().write(_28);
    _31 = _0;
    _34 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _32 = _34 as usize;
    _35 = _0.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _33 = _35 as usize;
    _30 = f145_shortcut(_31, _32, _33);
    _29 = rt::exact!(_30, usize, u16);
    _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().write(_29);
    _36 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
    _37 = rt::Int::sub(_36, 1u16);
    _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().write(_37);
    _1 = T47_Option::v1(_5);
    return _1;
}

/// `core::ops::impl-Drop-for-A-B::drop<usize, demos_follower::Place, impl core::ops::impl-Drop-for-T<usize>, impl demos_follower::Place::impl-Drop>`
#[inline]
pub unsafe fn f109_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f40_drop(_1);
    _1 = _0.wrapping_add(const { rt::pick_layout(4, 8, 8) });
    _5 = f146_drop(_1);
    return ();
}

/// `std::collections::btree_map::row::impl-Drop-for-Row-K-V::drop<usize, demos_follower::Place, impl core::ops::impl-Drop-for-T<usize>, impl demos_follower::Place::impl-Drop>`
#[inline]
pub unsafe fn f110_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: usize;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: bool;
    let mut _7: u16;
    let mut _8: T62_generated_2ddfb47c19085556;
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
    let mut _22: T63_generated_6fd323230fcf4bdc;
    let mut _23: bool;
    let mut _24: bool;
    let mut _25: T41_RefSlice;
    let mut _26: T41_RefSlice;
    let mut _27: usize;
    let mut _28: T43_generated_5515cc7a453fbe40;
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
            _43 = f40_drop(_39);
            return ();
        }
        _12 = _1.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
        _9 = _12 as usize;
        _13 = _1.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
        _10 = _13 as usize;
        _14 = _1.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
        _11 = _14 as usize;
        _8 = T62_generated_2ddfb47c19085556 { f0: _9, f1: _10, f2: _11 };
        _2 = _8.f0;
        _3 = _8.f1;
        _4 = _8.f2;
        _15 = _1;
        _16 = f82_empty();
        _17 = f148_replace(_15, _16);
        _5.cast::<T7_Block>().write(_17);
        _22 = T63_generated_6fd323230fcf4bdc { f0: 0u16, f1: 0u16, f2: 0u16, f3: 0u16 };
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
                        _23 = f75_needs_drop();
                        if _23 {
                        } else {
                            break 'b3;
                        }
                        break 'b2;
                    }
                    _24 = f76_needs_drop();
                    if _24 {
                    } else {
                        break 'b1;
                    }
                }
                _29 = _5;
                _28 = f149_slots_mut(_29, _2, _4);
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
                            _45 = _39.cast::<T39_Slot>().wrapping_add(_31).cast::<u8>();
                            _32 = _45;
                            _33 = f150_clear(_32);
                            _34 = _27;
                            _41 = _26.f1;
                            _39 = _26.f0;
                            _41 = rt::Int::sub(_41, _34);
                            _41 = rt::Int::sub(_41, 1usize);
                            _45 = _39.cast::<T40_Slot>().wrapping_add(_34).cast::<u8>();
                            _35 = _45;
                            _36 = f151_clear(_35);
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
        _37 = f152_free(_38, _2, _4);
    }
    _39 = _0;
    _43 = f40_drop(_39);
    return ();
}

/// `alloc::vec::impl-Vec-T-A-2::truncate<std::collections::btree_map::node::Node<usize, demos_follower::Place>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl std::collections::btree_map::node::impl-Drop-for-Node-K-V<usize, demos_follower::Place, impl core::ops::impl-Drop-for-T<usize>, impl demos_follower::Place::impl-Drop>>`
pub unsafe fn f111_truncate(mut _0: *mut u8, mut _1: usize) -> () {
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
    _3 = f105_drops_nothing();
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
                _12 = f98_slot(_5, _6);
                _14 = _12;
                _13 = f78_drop(_14);
                _6 = rt::Int::add(_6, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<std::collections::btree_map::node::Node<usize, demos_follower::Place>, alloc::alloc::Global, impl std::collections::btree_map::node::impl-Drop-for-Node-K-V<usize, demos_follower::Place, impl core::ops::impl-Drop-for-T<usize>, impl demos_follower::Place::impl-Drop>, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f112_drop(mut _0: *mut u8) -> () {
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
    _4 = f111_truncate(_3, 0usize);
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
        _10 = f154_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(const { rt::pick(12, 24) });
        _14 = _5.cast::<T10_Global>().read();
        _12.cast::<T10_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(const { rt::pick(12, 24) });
    _19 = f40_drop(_15);
    return ();
}

/// `std::collections::btree_map::row::impl-Row-K-V::pop_first<u64, usize>`
#[inline]
pub unsafe fn f116_pop_first(mut _0: *mut u8) -> T33_Option {
    let mut _1: T33_Option;
    let mut _2: usize;
    let mut _3: T41_RefSlice;
    let mut _4: T41_RefSlice;
    let mut _5: T32_generated_5515cc7a453fbe40;
    let mut _6: bool;
    let mut _7: u16;
    let mut _8: T33_Option;
    let mut _9: u16;
    let mut _10: T43_generated_5515cc7a453fbe40;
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
        _8 = T33_Option::v0();
        return _8;
    }
    _9 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _2 = _9 as usize;
    _15 = _0.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _13 = _15 as usize;
    _16 = _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _14 = _16 as usize;
    _12 = _0;
    _10 = f157_slots_mut_by(_12, _2, _13, _14);
    _3 = _10.f0;
    _4 = _10.f1;
    _18 = 0usize;
    _40 = _3.f1;
    _38 = _3.f0;
    _40 = rt::Int::sub(_40, _18);
    _40 = rt::Int::sub(_40, 1usize);
    _44 = _38.cast::<T48_Slot>().wrapping_add(_18).cast::<u8>();
    _19 = _44;
    _17 = f158_take(_19);
    _21 = 0usize;
    _40 = _4.f1;
    _38 = _4.f0;
    _40 = rt::Int::sub(_40, _21);
    _40 = rt::Int::sub(_40, 1usize);
    _44 = _38.cast::<T39_Slot>().wrapping_add(_21).cast::<u8>();
    _22 = _44;
    _20 = f142_take(_22);
    _5 = T32_generated_5515cc7a453fbe40 { f0: _17, f1: _20 };
    _25 = rt::Int::add(_2, 1usize);
    _24 = _0;
    _26 = f159_move_start(_24, _2, _25);
    _27 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _28 = rt::Int::add(_27, 1u16);
    _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().write(_28);
    _31 = _0;
    _34 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _32 = _34 as usize;
    _35 = _0.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _33 = _35 as usize;
    _30 = f160_shortcut(_31, _32, _33);
    _29 = rt::exact!(_30, usize, u16);
    _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().write(_29);
    _36 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
    _37 = rt::Int::sub(_36, 1u16);
    _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().write(_37);
    _1 = T33_Option::v1(_5);
    return _1;
}

/// `core::ops::impl-Drop-for-A-B::drop<u64, usize, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>>`
#[inline]
pub unsafe fn f117_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f40_drop(_1);
    _1 = _0.wrapping_add(8);
    _5 = f40_drop(_1);
    return ();
}

/// `std::collections::btree_map::row::impl-Drop-for-Row-K-V::drop<u64, usize, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>>`
#[inline]
pub unsafe fn f118_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: usize;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: bool;
    let mut _7: u16;
    let mut _8: T62_generated_2ddfb47c19085556;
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
    let mut _22: T63_generated_6fd323230fcf4bdc;
    let mut _23: bool;
    let mut _24: bool;
    let mut _25: T41_RefSlice;
    let mut _26: T41_RefSlice;
    let mut _27: usize;
    let mut _28: T43_generated_5515cc7a453fbe40;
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
            _43 = f40_drop(_39);
            return ();
        }
        _12 = _1.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
        _9 = _12 as usize;
        _13 = _1.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
        _10 = _13 as usize;
        _14 = _1.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
        _11 = _14 as usize;
        _8 = T62_generated_2ddfb47c19085556 { f0: _9, f1: _10, f2: _11 };
        _2 = _8.f0;
        _3 = _8.f1;
        _4 = _8.f2;
        _15 = _1;
        _16 = f82_empty();
        _17 = f148_replace(_15, _16);
        _5.cast::<T7_Block>().write(_17);
        _22 = T63_generated_6fd323230fcf4bdc { f0: 0u16, f1: 0u16, f2: 0u16, f3: 0u16 };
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
                        _23 = f75_needs_drop();
                        if _23 {
                        } else {
                            break 'b3;
                        }
                        break 'b2;
                    }
                    _24 = f75_needs_drop();
                    if _24 {
                    } else {
                        break 'b1;
                    }
                }
                _29 = _5;
                _28 = f163_slots_mut(_29, _2, _4);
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
                            _45 = _39.cast::<T48_Slot>().wrapping_add(_31).cast::<u8>();
                            _32 = _45;
                            _33 = f150_clear(_32);
                            _34 = _27;
                            _41 = _26.f1;
                            _39 = _26.f0;
                            _41 = rt::Int::sub(_41, _34);
                            _41 = rt::Int::sub(_41, 1usize);
                            _45 = _39.cast::<T39_Slot>().wrapping_add(_34).cast::<u8>();
                            _35 = _45;
                            _36 = f150_clear(_35);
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
        _37 = f165_free(_38, _2, _4);
    }
    _39 = _0;
    _43 = f40_drop(_39);
    return ();
}

/// `alloc::vec::impl-Vec-T-A-2::truncate<std::collections::btree_map::node::Node<u64, usize>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl std::collections::btree_map::node::impl-Drop-for-Node-K-V<u64, usize, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>>>`
pub unsafe fn f119_truncate(mut _0: *mut u8, mut _1: usize) -> () {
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
    _3 = f105_drops_nothing();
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
                _12 = f98_slot(_5, _6);
                _14 = _12;
                _13 = f81_drop(_14);
                _6 = rt::Int::add(_6, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<std::collections::btree_map::node::Node<u64, usize>, alloc::alloc::Global, impl std::collections::btree_map::node::impl-Drop-for-Node-K-V<u64, usize, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>>, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f120_drop(mut _0: *mut u8) -> () {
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
    _4 = f119_truncate(_3, 0usize);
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
        _10 = f154_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(const { rt::pick(12, 24) });
        _14 = _5.cast::<T10_Global>().read();
        _12.cast::<T10_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(const { rt::pick(12, 24) });
    _19 = f40_drop(_15);
    return ();
}

/// `std::collections::btree_map::by_key::look_up<usize, demos_follower::Place, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<usize, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>>>`
#[inline(always)]
pub unsafe fn f121_look_up(mut _0: *mut u8, mut _1: usize, mut _2: T7_Block) -> T35_Option {
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: T56_Result;
    let mut _7: *mut u8;
    let mut _8: usize;
    let mut _9: T35_Option;
    let mut _10: T34_generated_5515cc7a453fbe40;
    let mut _11: *mut u8;
    let mut _12: usize;
    let mut _13: bool;
    let mut _14: usize;
    let mut _15: *mut u8;
    let mut _16: T35_Option;
    let mut _17: *mut u8;
    let mut _18: *mut u8;
    let mut _22: u32;
    _4 = _0;
    'b0: {
        'l1: loop {
            _7 = _4;
            _6 = f168_search_by(_7, _1, _2);
            _22 = rt::Enum::variant_of(&_6);
            match _22 as u32 {
                0 => {
                    _8 = rt::field::<_, usize>(&_6, 0, const { rt::pick(4, 8) });
                    _11 = _4;
                    _10 = f53_at(_11, _8);
                    _9 = T35_Option::v1(_10);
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
            _14 = f68_len(_15);
            _13 = _14 == 0usize;
            if _13 {
                _16 = T35_Option::v0();
                return _16;
            }
            _18 = _4.wrapping_add(const { rt::pick(12, 16) });
            _17 = f70_at(_18, _5);
            _4 = _17;
        }
    }
    rt::unreachable()
}

/// `std::collections::btree_map::by_key::find_mut<usize, demos_follower::Place, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<usize, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<usize, impl core::cmp::scalars::impl-Ord-for-usize>>>`
#[inline(always)]
pub unsafe fn f122_find_mut(mut _0: *mut u8, mut _1: T11_Trend, mut _2: usize, mut _3: T55_Key) -> T58_generated_6fd323230fcf4bdc {
    let mut _5: *mut u8;
    let mut _6: T66_Path;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _11: T56_Result;
    let mut _12: *mut u8;
    let mut _13: usize;
    let mut _14: T58_generated_6fd323230fcf4bdc;
    let mut _15: *mut u8;
    let mut _16: T56_Result;
    let mut _17: T57_Position;
    let mut _18: T66_Path;
    let mut _19: usize;
    let mut _20: usize;
    let mut _21: T58_generated_6fd323230fcf4bdc;
    let mut _22: *mut u8;
    let mut _23: T56_Result;
    let mut _24: T57_Position;
    let mut _25: *mut u8;
    let mut _26: *mut u8;
    let mut _27: T66_Path;
    let mut _31: u32;
    _5 = _0;
    _6 = f169_root();
    'b0: {
        'l1: loop {
            _10 = _5.wrapping_add(const { rt::pick(12, 16) });
            _9 = f68_len(_10);
            _7 = _9 == 0usize;
            _12 = _5;
            _11 = f170_search_along(_12, _1, _2, _3);
            _31 = rt::Enum::variant_of(&_11);
            match _31 as u32 {
                0 => {
                    _13 = rt::field::<_, usize>(&_11, 0, const { rt::pick(4, 8) });
                    _15 = _5;
                    _16 = T56_Result::v0(_13);
                    _18 = _6;
                    _19 = rt::Int::add(_13, 1usize);
                    _17 = f171_after(_18, _19);
                    _14 = T58_generated_6fd323230fcf4bdc { f0: rt::non_null_field(_15), f1: _16, f2: _17, f3: _7 };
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
                _23 = T56_Result::v1(_8);
                _24 = f171_after(_6, _8);
                _21 = T58_generated_6fd323230fcf4bdc { f0: rt::non_null_field(_22), f1: _23, f2: _24, f3: true };
                return _21;
            }
            _26 = _5.wrapping_add(const { rt::pick(12, 16) });
            _25 = f70_at(_26, _8);
            _5 = _25;
            _27 = f173_to_child(_6, _8);
            _6 = _27;
        }
    }
    rt::unreachable()
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::at_mut<usize, demos_follower::Place>`
#[inline(always)]
pub unsafe fn f123_at_mut(mut _0: *mut u8, mut _1: usize) -> T34_generated_5515cc7a453fbe40 {
    let mut _2: T34_generated_5515cc7a453fbe40;
    let mut _3: T41_RefSlice;
    let mut _4: T41_RefSlice;
    let mut _5: T41_RefSlice;
    let mut _6: T43_generated_5515cc7a453fbe40;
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
    _6 = f141_slots_mut_by(_8, _9, _10, _11);
    _3 = _6.f0;
    _4 = _6.f1;
    _23 = _3.f1;
    _21 = _3.f0;
    _5 = T41_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
    _17 = _1;
    _23 = _5.f1;
    _21 = _5.f0;
    _23 = rt::Int::sub(_23, _17);
    _23 = rt::Int::sub(_23, 1usize);
    _27 = _21.cast::<T39_Slot>().wrapping_add(_17).cast::<u8>();
    _16 = _27;
    _15 = f73_get(_16);
    _19 = _1;
    _23 = _4.f1;
    _21 = _4.f0;
    _23 = rt::Int::sub(_23, _19);
    _23 = rt::Int::sub(_23, 1usize);
    _27 = _21.cast::<T40_Slot>().wrapping_add(_19).cast::<u8>();
    _20 = _27;
    _18 = f73_get(_20);
    _2 = T34_generated_5515cc7a453fbe40 { f0: rt::non_null_field(_15), f1: rt::non_null_field(_18) };
    return _2;
}

/// `core::mem::replace<demos_follower::Place>`
#[inline]
pub unsafe fn f124_replace(mut _0: *mut u8, mut _1: T30_Place) -> T30_Place {
    let mut _2: T30_Place;
    let mut _3: *mut u8;
    let mut _4: T30_Place;
    let mut _5: *mut u8;
    let mut _6: ();
    _3 = _0;
    _5 = _3;
    _4 = _5.cast::<T30_Place>().read();
    _3.cast::<T30_Place>().write(_1);
    _6 = ();
    _2 = _4;
    return _2;
}

/// `std::collections::btree_map::search::impl-Trend::after`
#[inline(always)]
pub unsafe fn f125_after(mut _0: T11_Trend, mut _1: usize, mut _2: usize) -> T11_Trend {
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
pub unsafe fn f126_insert_at(mut _0: *mut u8, mut _1: T57_Position, mut _2: T46_generated_5515cc7a453fbe40) -> T57_Position {
    let mut _3: T57_Position;
    let mut _4: T57_Position;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _9: bool;
    let mut _10: bool;
    let mut _11: *mut u8;
    let mut _12: T57_Position;
    let mut _13: *mut u8;
    let mut _14: ();
    _7 = _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().read();
    _6 = f128_one_more(_7);
    _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().write(_6);
    _8 = _0;
    _4 = f175_insert_at(_8, _1, _2);
    _11 = _0;
    _10 = f176_is_too_full(_11);
    _9 = !_10;
    if _9 {
        _12 = _4;
        return _12;
    }
    _5 = f177_cut_for(_4);
    _13 = _0;
    _14 = f178_grow(_13, _5);
    _3 = f179_after_split(0usize, _5, _4);
    return _3;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::insert<usize, demos_follower::Place>`
#[inline(always)]
pub unsafe fn f127_insert(mut _0: *mut u8, mut _1: usize, mut _2: usize, mut _3: T30_Place) -> () {
    let mut _4: usize;
    let mut _5: T41_RefSlice;
    let mut _6: T41_RefSlice;
    let mut _7: u16;
    let mut _8: bool;
    let mut _9: bool;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: T67_generated_7f443bcd057b90f4;
    let mut _15: T43_generated_5515cc7a453fbe40;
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
    _9 = f180_try_open(_10, _11, _12, _13, _4, _1);
    _8 = !_9;
    if _8 {
        _14 = f181_out_of_memory();
        rt::unreachable();
    }
    _21 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _18 = _21 as usize;
    _22 = _0.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _19 = _22 as usize;
    _23 = _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _20 = _23 as usize;
    _17 = _0;
    _15 = f141_slots_mut_by(_17, _18, _19, _20);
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
    _38 = _32.cast::<T39_Slot>().wrapping_add(_26).cast::<u8>();
    _27 = _38;
    _28 = f182_put(_27, _2);
    _29 = _1;
    _34 = _6.f1;
    _32 = _6.f0;
    _34 = rt::Int::sub(_34, _29);
    _34 = rt::Int::sub(_34, 1usize);
    _38 = _32.cast::<T40_Slot>().wrapping_add(_29).cast::<u8>();
    _30 = _38;
    _31 = f183_put(_30, _3);
    return ();
}

/// `std::collections::btree_map::raw::one_more`
#[inline]
pub unsafe fn f128_one_more(mut _0: usize) -> usize {
    let mut _1: usize;
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: T67_generated_7f443bcd057b90f4;
    _3 = !0usize;
    _2 = _0 == _3;
    if _2 {
        _4 = f181_out_of_memory();
        rt::unreachable();
    }
    _1 = rt::Int::add(_0, 1usize);
    return _1;
}

/// `std::collections::btree_map::by_key::impl-RawMap-K-V-2::remove_by<usize, demos_follower::Place, impl core::ops::impl-Drop-for-T<usize>, impl demos_follower::Place::impl-Drop, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<usize, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>>>`
#[inline]
pub unsafe fn f129_remove_by(mut _0: *mut u8, mut _1: T7_Block) -> T47_Option {
    let mut _2: T47_Option;
    let mut _3: usize;
    let mut _4: *mut u8;
    let mut _5: T56_Result;
    let mut _6: T57_Position;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: bool;
    let mut _11: usize;
    let mut _12: T47_Option;
    let mut _13: *mut u8;
    let mut _14: T58_generated_6fd323230fcf4bdc;
    let mut _15: *mut u8;
    let mut _16: T11_Trend;
    let mut _17: usize;
    let mut _18: T47_Option;
    let mut _19: *mut u8;
    let mut _20: T11_Trend;
    let mut _21: T11_Trend;
    let mut _22: usize;
    let mut _23: bool;
    let mut _24: usize;
    let mut _25: usize;
    let mut _26: T47_Option;
    let mut _27: T46_generated_5515cc7a453fbe40;
    let mut _28: *mut u8;
    let mut _29: T46_generated_5515cc7a453fbe40;
    let mut _30: *mut u8;
    let mut _34: u32;
    _11 = _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().read();
    _10 = _11 == 0usize;
    if _10 {
        _12 = T47_Option::v0();
        return _12;
    }
    _13 = _0;
    _3 = f184_least_in_leaf(_13);
    _15 = _0;
    _16 = _0.wrapping_add(const { rt::pick(30, 50) }).cast::<T11_Trend>().read();
    _17 = _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().read();
    _14 = f185_find_mut(_15, _16, _17, _1);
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
        _18 = T47_Option::v0();
        return _18;
    }
    _19 = _4;
    _9 = f71_len(_19);
    _21 = _0.wrapping_add(const { rt::pick(30, 50) }).cast::<T11_Trend>().read();
    _22 = rt::Int::sub(_9, 1usize);
    _20 = f125_after(_21, _8, _22);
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
            _24 = f186_one_fewer(_25);
            _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().write(_24);
            _28 = _4;
            _27 = f187_remove(_28, _8);
            _26 = T47_Option::v1(_27);
            return _26;
        }
    }
    _30 = _0;
    _29 = f188_remove_at(_30, _6);
    _2 = T47_Option::v1(_29);
    return _2;
}

/// `std::collections::btree_map::by_key::find_mut<u64, usize, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<u64, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<u64, impl core::cmp::scalars::impl-Ord-for-u64>>>`
#[inline(always)]
pub unsafe fn f130_find_mut(mut _0: *mut u8, mut _1: T11_Trend, mut _2: usize, mut _3: T55_Key) -> T58_generated_6fd323230fcf4bdc {
    let mut _5: *mut u8;
    let mut _6: T66_Path;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _11: T56_Result;
    let mut _12: *mut u8;
    let mut _13: usize;
    let mut _14: T58_generated_6fd323230fcf4bdc;
    let mut _15: *mut u8;
    let mut _16: T56_Result;
    let mut _17: T57_Position;
    let mut _18: T66_Path;
    let mut _19: usize;
    let mut _20: usize;
    let mut _21: T58_generated_6fd323230fcf4bdc;
    let mut _22: *mut u8;
    let mut _23: T56_Result;
    let mut _24: T57_Position;
    let mut _25: *mut u8;
    let mut _26: *mut u8;
    let mut _27: T66_Path;
    let mut _31: u32;
    _5 = _0;
    _6 = f169_root();
    'b0: {
        'l1: loop {
            _10 = _5.wrapping_add(const { rt::pick(12, 16) });
            _9 = f68_len(_10);
            _7 = _9 == 0usize;
            _12 = _5;
            _11 = f189_search_along(_12, _1, _2, _3);
            _31 = rt::Enum::variant_of(&_11);
            match _31 as u32 {
                0 => {
                    _13 = rt::field::<_, usize>(&_11, 0, const { rt::pick(4, 8) });
                    _15 = _5;
                    _16 = T56_Result::v0(_13);
                    _18 = _6;
                    _19 = rt::Int::add(_13, 1usize);
                    _17 = f171_after(_18, _19);
                    _14 = T58_generated_6fd323230fcf4bdc { f0: rt::non_null_field(_15), f1: _16, f2: _17, f3: _7 };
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
                _23 = T56_Result::v1(_8);
                _24 = f171_after(_6, _8);
                _21 = T58_generated_6fd323230fcf4bdc { f0: rt::non_null_field(_22), f1: _23, f2: _24, f3: true };
                return _21;
            }
            _26 = _5.wrapping_add(const { rt::pick(12, 16) });
            _25 = f70_at(_26, _8);
            _5 = _25;
            _27 = f173_to_child(_6, _8);
            _6 = _27;
        }
    }
    rt::unreachable()
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::at_mut<u64, usize>`
#[inline(always)]
pub unsafe fn f131_at_mut(mut _0: *mut u8, mut _1: usize) -> T34_generated_5515cc7a453fbe40 {
    let mut _2: T34_generated_5515cc7a453fbe40;
    let mut _3: T41_RefSlice;
    let mut _4: T41_RefSlice;
    let mut _5: T41_RefSlice;
    let mut _6: T43_generated_5515cc7a453fbe40;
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
    _6 = f157_slots_mut_by(_8, _9, _10, _11);
    _3 = _6.f0;
    _4 = _6.f1;
    _23 = _3.f1;
    _21 = _3.f0;
    _5 = T41_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
    _17 = _1;
    _23 = _5.f1;
    _21 = _5.f0;
    _23 = rt::Int::sub(_23, _17);
    _23 = rt::Int::sub(_23, 1usize);
    _27 = _21.cast::<T48_Slot>().wrapping_add(_17).cast::<u8>();
    _16 = _27;
    _15 = f73_get(_16);
    _19 = _1;
    _23 = _4.f1;
    _21 = _4.f0;
    _23 = rt::Int::sub(_23, _19);
    _23 = rt::Int::sub(_23, 1usize);
    _27 = _21.cast::<T39_Slot>().wrapping_add(_19).cast::<u8>();
    _20 = _27;
    _18 = f73_get(_20);
    _2 = T34_generated_5515cc7a453fbe40 { f0: rt::non_null_field(_15), f1: rt::non_null_field(_18) };
    return _2;
}

/// `core::mem::replace<usize>`
#[inline]
pub unsafe fn f132_replace(mut _0: *mut u8, mut _1: usize) -> usize {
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
pub unsafe fn f133_insert_at(mut _0: *mut u8, mut _1: T57_Position, mut _2: T32_generated_5515cc7a453fbe40) -> T57_Position {
    let mut _3: T57_Position;
    let mut _4: T57_Position;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _9: bool;
    let mut _10: bool;
    let mut _11: *mut u8;
    let mut _12: T57_Position;
    let mut _13: *mut u8;
    let mut _14: ();
    _7 = _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().read();
    _6 = f128_one_more(_7);
    _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().write(_6);
    _8 = _0;
    _4 = f192_insert_at(_8, _1, _2);
    _11 = _0;
    _10 = f176_is_too_full(_11);
    _9 = !_10;
    if _9 {
        _12 = _4;
        return _12;
    }
    _5 = f177_cut_for(_4);
    _13 = _0;
    _14 = f194_grow(_13, _5);
    _3 = f179_after_split(0usize, _5, _4);
    return _3;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::insert<u64, usize>`
#[inline(always)]
pub unsafe fn f134_insert(mut _0: *mut u8, mut _1: usize, mut _2: u64, mut _3: usize) -> () {
    let mut _4: usize;
    let mut _5: T41_RefSlice;
    let mut _6: T41_RefSlice;
    let mut _7: u16;
    let mut _8: bool;
    let mut _9: bool;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: T67_generated_7f443bcd057b90f4;
    let mut _15: T43_generated_5515cc7a453fbe40;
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
    _9 = f195_try_open(_10, _11, _12, _13, _4, _1);
    _8 = !_9;
    if _8 {
        _14 = f181_out_of_memory();
        rt::unreachable();
    }
    _21 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _18 = _21 as usize;
    _22 = _0.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _19 = _22 as usize;
    _23 = _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _20 = _23 as usize;
    _17 = _0;
    _15 = f157_slots_mut_by(_17, _18, _19, _20);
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
    _38 = _32.cast::<T48_Slot>().wrapping_add(_26).cast::<u8>();
    _27 = _38;
    _28 = f196_put(_27, _2);
    _29 = _1;
    _34 = _6.f1;
    _32 = _6.f0;
    _34 = rt::Int::sub(_34, _29);
    _34 = rt::Int::sub(_34, 1usize);
    _38 = _32.cast::<T39_Slot>().wrapping_add(_29).cast::<u8>();
    _30 = _38;
    _31 = f182_put(_30, _3);
    return ();
}

/// `std::collections::btree_map::by_key::impl-RawMap-K-V-2::remove_by<u64, usize, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<u64, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>>>`
#[inline]
pub unsafe fn f135_remove_by(mut _0: *mut u8, mut _1: T7_Block) -> T33_Option {
    let mut _2: T33_Option;
    let mut _3: usize;
    let mut _4: *mut u8;
    let mut _5: T56_Result;
    let mut _6: T57_Position;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: bool;
    let mut _11: usize;
    let mut _12: T33_Option;
    let mut _13: *mut u8;
    let mut _14: T58_generated_6fd323230fcf4bdc;
    let mut _15: *mut u8;
    let mut _16: T11_Trend;
    let mut _17: usize;
    let mut _18: T33_Option;
    let mut _19: *mut u8;
    let mut _20: T11_Trend;
    let mut _21: T11_Trend;
    let mut _22: usize;
    let mut _23: bool;
    let mut _24: usize;
    let mut _25: usize;
    let mut _26: T33_Option;
    let mut _27: T32_generated_5515cc7a453fbe40;
    let mut _28: *mut u8;
    let mut _29: T32_generated_5515cc7a453fbe40;
    let mut _30: *mut u8;
    let mut _34: u32;
    _11 = _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().read();
    _10 = _11 == 0usize;
    if _10 {
        _12 = T33_Option::v0();
        return _12;
    }
    _13 = _0;
    _3 = f184_least_in_leaf(_13);
    _15 = _0;
    _16 = _0.wrapping_add(const { rt::pick(30, 50) }).cast::<T11_Trend>().read();
    _17 = _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().read();
    _14 = f198_find_mut(_15, _16, _17, _1);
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
        _18 = T33_Option::v0();
        return _18;
    }
    _19 = _4;
    _9 = f71_len(_19);
    _21 = _0.wrapping_add(const { rt::pick(30, 50) }).cast::<T11_Trend>().read();
    _22 = rt::Int::sub(_9, 1usize);
    _20 = f125_after(_21, _8, _22);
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
            _24 = f186_one_fewer(_25);
            _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().write(_24);
            _28 = _4;
            _27 = f199_remove(_28, _8);
            _26 = T33_Option::v1(_27);
            return _26;
        }
    }
    _30 = _0;
    _29 = f200_remove_at(_30, _6);
    _2 = T33_Option::v1(_29);
    return _2;
}

/// `std::collections::btree_map::block::has_shortcut`
#[inline(always)]
pub unsafe fn f138_has_shortcut(mut _0: usize, mut _1: usize) -> bool {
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
pub unsafe fn f139_distance(mut _0: usize, mut _1: usize, mut _2: usize, mut _3: usize, mut _4: usize) -> usize {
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
    _11 = f201_padding(_1, _2, _4);
    _8 = rt::Int::add(_9, _11);
    _12 = rt::Int::mul(_6, _3);
    _5 = rt::Int::add(_8, _12);
    return _5;
}

/// `core::slice::from_raw_parts_mut<std::collections::btree_map::node::Node<usize, demos_follower::Place>>`
/// `core::slice::from_raw_parts_mut<std::collections::btree_map::node::Node<u64, usize>>`
#[inline]
pub unsafe fn f140_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T41_RefSlice {
    let mut _2: T41_RefSlice;
    let mut _3: T41_RefSlice;
    let mut _4: usize;
    let mut _5: T41_RefSlice;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _9: usize;
    _4 = size_of::<[T5_Node; 0]>();
    _6 = _0;
    _5 = T41_RefSlice { f0: rt::non_null_field(_6), f1: _1 };
    _9 = _5.f1;
    _7 = _5.f0;
    _3 = T41_RefSlice { f0: rt::non_null_field(_7), f1: _9 };
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T41_RefSlice { f0: rt::non_null_field(_7), f1: _9 };
    return _2;
}

/// `std::collections::btree_map::block::impl-Block-K-V::slots_mut_by<usize, demos_follower::Place>`
#[inline(always)]
pub unsafe fn f141_slots_mut_by(mut _0: *mut u8, mut _1: usize, mut _2: usize, mut _3: usize) -> T43_generated_5515cc7a453fbe40 {
    let mut _4: T43_generated_5515cc7a453fbe40;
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
    let mut _25: T41_RefSlice;
    let mut _26: T41_RefSlice;
    let mut _27: *mut u8;
    let mut _28: T41_RefSlice;
    let mut _29: T41_RefSlice;
    let mut _30: *mut u8;
    let mut _31: *mut u8;
    let mut _33: usize;
    _11 = size_of::<[T39_Slot; 0]>();
    _12 = size_of::<[T40_Slot; 0]>();
    _13 = rt::non_null(_0.cast::<*mut u8>().read());
    _5 = _13;
    _14 = align_of::<usize>();
    _15 = align_of::<T30_Place>();
    _6 = f99_alignment(_14, _15);
    _17 = _5.addr();
    _16 = f100_usable(_17, _2, _6);
    _7 = _5.with_addr(_16);
    _18 = size_of::<usize>();
    _19 = size_of::<T30_Place>();
    _20 = align_of::<T30_Place>();
    _8 = f101_distance_by(_3, _1, _2, _18, _19, _20);
    _21 = _7;
    _24 = _7;
    _23 = _24.addr();
    _22 = rt::Int::add(_23, _8);
    _9 = _21.with_addr(_22);
    _10 = rt::Int::sub(_2, _1);
    _27 = _7;
    _26 = f202_from_raw_parts_mut(_27, _10);
    _33 = _26.f1;
    _31 = _26.f0;
    _25 = T41_RefSlice { f0: rt::non_null_field(_31), f1: _33 };
    _30 = _9;
    _29 = f203_from_raw_parts_mut(_30, _10);
    _33 = _29.f1;
    _31 = _29.f0;
    _28 = T41_RefSlice { f0: rt::non_null_field(_31), f1: _33 };
    _4 = T43_generated_5515cc7a453fbe40 { f0: _25, f1: _28 };
    return _4;
}

/// `core::slot::impl-Slot-T-2::take<usize>`
#[inline]
pub unsafe fn f142_take(mut _0: *mut u8) -> usize {
    let mut _1: usize;
    let mut _2: *mut u8;
    _2 = _0;
    _1 = _2.cast::<usize>().read();
    return _1;
}

/// `core::slot::impl-Slot-T-2::take<demos_follower::Place>`
#[inline]
pub unsafe fn f143_take(mut _0: *mut u8) -> T30_Place {
    let mut _1: T30_Place;
    let mut _2: *mut u8;
    _2 = _0;
    _1 = _2.cast::<T30_Place>().read();
    return _1;
}

/// `std::collections::btree_map::block::impl-Block-K-V::move_start<usize, demos_follower::Place>`
#[inline(always)]
pub unsafe fn f144_move_start(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> () {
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
pub unsafe fn f145_shortcut(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> usize {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    _4 = size_of::<usize>();
    _5 = size_of::<T30_Place>();
    _6 = align_of::<T30_Place>();
    _3 = f204_shortcut(_1, _2, _4, _5, _6);
    return _3;
}

/// `demos_follower::Place::impl-Drop::drop`
#[inline]
pub unsafe fn f146_drop(mut _0: *mut u8) -> () {
    let mut _4: u32;
    _4 = <T30_Place as rt::Enum>::variant(_0, true);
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
pub unsafe fn f148_replace(mut _0: *mut u8, mut _1: T7_Block) -> T7_Block {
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
pub unsafe fn f149_slots_mut(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> T43_generated_5515cc7a453fbe40 {
    let mut _3: T43_generated_5515cc7a453fbe40;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    _5 = _0;
    _4 = f145_shortcut(_5, _1, _2);
    _6 = _0;
    _3 = f141_slots_mut_by(_6, _1, _2, _4);
    return _3;
}

/// `core::slot::impl-Slot-T-2::clear<usize, impl core::ops::impl-Drop-for-T<usize>>`
/// `core::slot::impl-Slot-T-2::clear<u64, impl core::ops::impl-Drop-for-T<u64>>`
#[inline]
pub unsafe fn f150_clear(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: ();
    let mut _3: *mut u8;
    _1 = _0;
    _3 = _1;
    _2 = f40_drop(_3);
    return ();
}

/// `core::slot::impl-Slot-T-2::clear<demos_follower::Place, impl demos_follower::Place::impl-Drop>`
#[inline]
pub unsafe fn f151_clear(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: ();
    let mut _3: *mut u8;
    _1 = _0;
    _3 = _1;
    _2 = f146_drop(_3);
    return ();
}

/// `std::collections::btree_map::block::impl-Block-K-V::free<usize, demos_follower::Place>`
#[inline]
pub unsafe fn f152_free(mut _0: T7_Block, mut _1: usize, mut _2: usize) -> () {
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
    _8 = size_of::<T39_Slot>();
    _9 = size_of::<T40_Slot>();
    _4 = _3;
    _11 = _4.addr();
    _13 = size_of::<usize>();
    _12 = rt::Int::mul(_1, _13);
    _10 = rt::Int::sub(_11, _12);
    _5 = _4.with_addr(_10);
    _14 = size_of::<usize>();
    _15 = size_of::<T30_Place>();
    _16 = align_of::<T30_Place>();
    _6 = f205_block_size(_2, _14, _15, _16);
    _18 = align_of::<usize>();
    _19 = align_of::<T30_Place>();
    _17 = f99_alignment(_18, _19);
    _20 = f206_deallocate_bytes(_5, _6, _17);
    return ();
}

/// `alloc::vec::buffer::deallocate_in<std::collections::btree_map::node::Node<usize, demos_follower::Place>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::buffer::deallocate_in<std::collections::btree_map::node::Node<u64, usize>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f154_deallocate_in(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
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
    _8 = f207_deallocate(_0, _6, _3, _7);
    return ();
}

/// `std::collections::btree_map::block::impl-Block-K-V::slots_mut_by<u64, usize>`
#[inline(always)]
pub unsafe fn f157_slots_mut_by(mut _0: *mut u8, mut _1: usize, mut _2: usize, mut _3: usize) -> T43_generated_5515cc7a453fbe40 {
    let mut _4: T43_generated_5515cc7a453fbe40;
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
    let mut _25: T41_RefSlice;
    let mut _26: T41_RefSlice;
    let mut _27: *mut u8;
    let mut _28: T41_RefSlice;
    let mut _29: T41_RefSlice;
    let mut _30: *mut u8;
    let mut _31: *mut u8;
    let mut _33: usize;
    _11 = size_of::<[T48_Slot; 0]>();
    _12 = size_of::<[T39_Slot; 0]>();
    _13 = rt::non_null(_0.cast::<*mut u8>().read());
    _5 = _13;
    _14 = align_of::<u64>();
    _15 = align_of::<usize>();
    _6 = f99_alignment(_14, _15);
    _17 = _5.addr();
    _16 = f100_usable(_17, _2, _6);
    _7 = _5.with_addr(_16);
    _18 = size_of::<u64>();
    _19 = size_of::<usize>();
    _20 = align_of::<usize>();
    _8 = f101_distance_by(_3, _1, _2, _18, _19, _20);
    _21 = _7;
    _24 = _7;
    _23 = _24.addr();
    _22 = rt::Int::add(_23, _8);
    _9 = _21.with_addr(_22);
    _10 = rt::Int::sub(_2, _1);
    _27 = _7;
    _26 = f208_from_raw_parts_mut(_27, _10);
    _33 = _26.f1;
    _31 = _26.f0;
    _25 = T41_RefSlice { f0: rt::non_null_field(_31), f1: _33 };
    _30 = _9;
    _29 = f202_from_raw_parts_mut(_30, _10);
    _33 = _29.f1;
    _31 = _29.f0;
    _28 = T41_RefSlice { f0: rt::non_null_field(_31), f1: _33 };
    _4 = T43_generated_5515cc7a453fbe40 { f0: _25, f1: _28 };
    return _4;
}

/// `core::slot::impl-Slot-T-2::take<u64>`
#[inline]
pub unsafe fn f158_take(mut _0: *mut u8) -> u64 {
    let mut _1: u64;
    let mut _2: *mut u8;
    _2 = _0;
    _1 = _2.cast::<u64>().read();
    return _1;
}

/// `std::collections::btree_map::block::impl-Block-K-V::move_start<u64, usize>`
#[inline(always)]
pub unsafe fn f159_move_start(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> () {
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
pub unsafe fn f160_shortcut(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> usize {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    _4 = size_of::<u64>();
    _5 = size_of::<usize>();
    _6 = align_of::<usize>();
    _3 = f204_shortcut(_1, _2, _4, _5, _6);
    return _3;
}

/// `std::collections::btree_map::block::impl-Block-K-V::slots_mut<u64, usize>`
#[inline(always)]
pub unsafe fn f163_slots_mut(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> T43_generated_5515cc7a453fbe40 {
    let mut _3: T43_generated_5515cc7a453fbe40;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    _5 = _0;
    _4 = f160_shortcut(_5, _1, _2);
    _6 = _0;
    _3 = f157_slots_mut_by(_6, _1, _2, _4);
    return _3;
}

/// `std::collections::btree_map::block::impl-Block-K-V::free<u64, usize>`
#[inline]
pub unsafe fn f165_free(mut _0: T7_Block, mut _1: usize, mut _2: usize) -> () {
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
    _8 = size_of::<T48_Slot>();
    _9 = size_of::<T39_Slot>();
    _4 = _3;
    _11 = _4.addr();
    _13 = size_of::<u64>();
    _12 = rt::Int::mul(_1, _13);
    _10 = rt::Int::sub(_11, _12);
    _5 = _4.with_addr(_10);
    _14 = size_of::<u64>();
    _15 = size_of::<usize>();
    _16 = align_of::<usize>();
    _6 = f205_block_size(_2, _14, _15, _16);
    _18 = align_of::<u64>();
    _19 = align_of::<usize>();
    _17 = f99_alignment(_18, _19);
    _20 = f206_deallocate_bytes(_5, _6, _17);
    return ();
}

/// `std::collections::btree_map::search::search_by<usize, demos_follower::Place, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<usize, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>>>`
#[inline(always)]
pub unsafe fn f168_search_by(mut _0: *mut u8, mut _1: usize, mut _2: T7_Block) -> T56_Result {
    let mut _3: T56_Result;
    let mut _4: T41_RefSlice;
    let mut _5: T41_RefSlice;
    let mut _6: *mut u8;
    let mut _8: usize;
    _5 = f209_keys(_0);
    _8 = _5.f1;
    _6 = _5.f0;
    _4 = T41_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _3 = f210_search(_4, _1, _2);
    return _3;
}

/// `std::collections::btree_map::position::impl-Path::root`
#[inline]
pub unsafe fn f169_root() -> T66_Path {
    let mut _0: T66_Path;
    _0 = T66_Path { f0: 0u64, f1: 57u32 };
    return _0;
}

/// `std::collections::btree_map::search::search_along<usize, demos_follower::Place, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<usize, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<usize, impl core::cmp::scalars::impl-Ord-for-usize>>>`
#[inline(always)]
pub unsafe fn f170_search_along(mut _0: *mut u8, mut _1: T11_Trend, mut _2: usize, mut _3: T55_Key) -> T56_Result {
    let mut _4: T56_Result;
    let mut _5: T41_RefSlice;
    let mut _6: T41_RefSlice;
    let mut _7: *mut u8;
    let mut _9: usize;
    _6 = f209_keys(_0);
    _9 = _6.f1;
    _7 = _6.f0;
    _5 = T41_RefSlice { f0: rt::non_null_field(_7), f1: _9 };
    _4 = f211_follow(_5, _1, _2, _3);
    return _4;
}

/// `std::collections::btree_map::position::impl-Path::after`
#[inline]
pub unsafe fn f171_after(mut _0: T66_Path, mut _1: usize) -> T57_Position {
    let mut _2: T57_Position;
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
    _2 = T57_Position { f0: _3 };
    return _2;
}

/// `std::collections::btree_map::position::impl-Path::to_child`
#[inline]
pub unsafe fn f173_to_child(mut _0: T66_Path, mut _1: usize) -> T66_Path {
    let mut _2: T66_Path;
    let mut _3: u64;
    let mut _4: T57_Position;
    let mut _5: u32;
    let mut _6: u32;
    _4 = f171_after(_0, _1);
    _3 = _4.f0;
    _6 = _0.f1;
    _5 = rt::Int::sub(_6, 6u32);
    _2 = T66_Path { f0: _3, f1: _5 };
    return _2;
}

/// `std::collections::btree_map::editing::impl-Node-K-V-2::insert_at<usize, demos_follower::Place>`
pub unsafe fn f175_insert_at(mut _0: *mut u8, mut _1: T57_Position, mut _2: T46_generated_5515cc7a453fbe40) -> T57_Position {
    let mut _3: T57_Position;
    let mut _4: usize;
    let mut _5: T57_Position;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: T57_Position;
    let mut _9: usize;
    let mut _10: T69_generated_5515cc7a453fbe40;
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _13: bool;
    let mut _14: usize;
    let mut _15: *mut u8;
    let mut _16: *mut u8;
    let mut _17: ();
    let mut _18: T57_Position;
    let mut _19: usize;
    let mut _20: T57_Position;
    let mut _21: *mut u8;
    let mut _22: *mut u8;
    let mut _23: bool;
    let mut _24: bool;
    let mut _25: *mut u8;
    let mut _26: T57_Position;
    let mut _27: bool;
    let mut _29: *mut u8;
    _10 = f212_split(_1);
    _4 = _10.f0;
    _5 = _10.f1;
    _12 = _0;
    _11 = f71_len(_12);
    _6 = f213_min(_4, _11);
    _15 = _0.wrapping_add(const { rt::pick(12, 16) });
    _14 = f68_len(_15);
    _13 = _6 >= _14;
    if _13 {
        _16 = _0;
        _17 = f214_insert_seldom(_16, _6, _2);
        _19 = f215_wrapping_add(_6, 1usize);
        _20 = f216_first();
        _18 = f217_join(_19, _20);
        return _18;
    }
    _21 = _0.wrapping_add(const { rt::pick(12, 16) });
    _7 = f70_at(_21, _6);
    _22 = _7;
    _8 = f175_insert_at(_22, _5, _2);
    _25 = _7;
    _24 = f176_is_too_full(_25);
    _23 = !_24;
    if _23 {
        _26 = f217_join(_6, _8);
        return _26;
    }
    _9 = f177_cut_for(_8);
    _29 = _0;
    _27 = f218_split_child(_29, _6, 63usize, _9);
    _3 = f179_after_split(_6, _9, _8);
    return _3;
}

/// `std::collections::btree_map::node::impl-Node-K-V::is_too_full<usize, demos_follower::Place>`
/// `std::collections::btree_map::node::impl-Node-K-V::is_too_full<u64, usize>`
#[inline]
pub unsafe fn f176_is_too_full(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _2: usize;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = f71_len(_3);
    _1 = _2 > 63usize;
    return _1;
}

/// `std::collections::btree_map::editing::cut_for`
#[inline]
pub unsafe fn f177_cut_for(mut _0: T57_Position) -> usize {
    let mut _1: usize;
    let mut _2: usize;
    let mut _3: T69_generated_5515cc7a453fbe40;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: usize;
    _3 = f212_split(_0);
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
pub unsafe fn f178_grow(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: T6_Row;
    let mut _3: T8_Vec;
    let mut _4: bool;
    let mut _5: T70_generated_5515cc7a453fbe40;
    let mut _6: *mut u8;
    let mut _7: T66_Path;
    let mut _8: T67_generated_7f443bcd057b90f4;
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
    _5 = f219_first_leaf(_6);
    _7 = _5.f1;
    _4 = f220_is_longest(_7);
    if _4 {
        _8 = f181_out_of_memory();
        rt::unreachable();
    }
    _9 = _0;
    _10 = f56_new();
    _2 = f221_replace(_9, _10);
    _11 = _0.wrapping_add(const { rt::pick(12, 16) });
    _12 = f57_new();
    _3 = f222_replace(_11, _12);
    _15 = T5_Node { f0: _2, f1: _3 };
    _14 = _0.wrapping_add(const { rt::pick(12, 16) });
    _16 = f223_push(_14, _15);
    _19 = _0;
    _17 = f218_split_child(_19, 0usize, 63usize, _1);
    return ();
}

/// `std::collections::btree_map::editing::after_split`
pub unsafe fn f179_after_split(mut _0: usize, mut _1: usize, mut _2: T57_Position) -> T57_Position {
    let mut _3: T57_Position;
    let mut _4: T57_Position;
    let mut _5: usize;
    let mut _6: T57_Position;
    let mut _7: bool;
    let mut _8: u64;
    let mut _9: u64;
    let mut _10: T57_Position;
    let mut _11: usize;
    let mut _12: T57_Position;
    let mut _13: u64;
    let mut _14: u64;
    let mut _15: u64;
    _5 = rt::Int::add(_1, 1usize);
    _6 = f216_first();
    _4 = f217_join(_5, _6);
    _8 = _2.f0;
    _9 = _4.f0;
    _7 = _8 < _9;
    if _7 {
        _10 = f217_join(_0, _2);
        return _10;
    }
    _11 = f215_wrapping_add(_0, 1usize);
    _14 = _2.f0;
    _15 = _4.f0;
    _13 = rt::Int::sub(_14, _15);
    _12 = T57_Position { f0: _13 };
    _3 = f217_join(_11, _12);
    return _3;
}

/// `std::collections::btree_map::room::try_open<usize, demos_follower::Place>`
#[inline(always)]
pub unsafe fn f180_try_open(mut _0: *mut u8, mut _1: *mut u8, mut _2: *mut u8, mut _3: *mut u8, mut _4: usize, mut _5: usize) -> bool {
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
                _10 = f224_is_light();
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
            _11 = f225_try_reserve(_13, _15, _17, _18, _4, 1usize);
            return _11;
        }
    }
    _25 = _3;
    _20 = _0;
    _22 = _1;
    _24 = _2;
    _6 = f226_try_shift(_20, _22, _24, _25, _4, _5);
    return _6;
}

/// `alloc::alloc::out_of_memory`
#[inline(never)]
pub unsafe fn f181_out_of_memory() -> T67_generated_7f443bcd057b90f4 {
    rt::abort();
}

/// `core::slot::impl-Slot-T::put<usize>`
#[inline]
pub unsafe fn f182_put(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: *mut u8;
    let mut _3: ();
    _2 = _0;
    _2.cast::<usize>().write(_1);
    _3 = ();
    return ();
}

/// `core::slot::impl-Slot-T::put<demos_follower::Place>`
#[inline]
pub unsafe fn f183_put(mut _0: *mut u8, mut _1: T30_Place) -> () {
    let mut _2: *mut u8;
    let mut _3: ();
    _2 = _0;
    _2.cast::<T30_Place>().write(_1);
    _3 = ();
    return ();
}

/// `std::collections::btree_map::leaves::impl-Node-K-V::least_in_leaf<usize, demos_follower::Place>`
/// `std::collections::btree_map::leaves::impl-Node-K-V::least_in_leaf<u64, usize>`
#[inline(always)]
pub unsafe fn f184_least_in_leaf(mut _0: *mut u8) -> usize {
    let mut _1: usize;
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: *mut u8;
    _4 = _0.wrapping_add(const { rt::pick(12, 16) });
    _3 = f68_len(_4);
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
pub unsafe fn f185_find_mut(mut _0: *mut u8, mut _1: T11_Trend, mut _2: usize, mut _3: T7_Block) -> T58_generated_6fd323230fcf4bdc {
    let mut _5: *mut u8;
    let mut _6: T66_Path;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _11: T56_Result;
    let mut _12: *mut u8;
    let mut _13: usize;
    let mut _14: T58_generated_6fd323230fcf4bdc;
    let mut _15: *mut u8;
    let mut _16: T56_Result;
    let mut _17: T57_Position;
    let mut _18: T66_Path;
    let mut _19: usize;
    let mut _20: usize;
    let mut _21: T58_generated_6fd323230fcf4bdc;
    let mut _22: *mut u8;
    let mut _23: T56_Result;
    let mut _24: T57_Position;
    let mut _25: *mut u8;
    let mut _26: *mut u8;
    let mut _27: T66_Path;
    let mut _31: u32;
    _5 = _0;
    _6 = f169_root();
    'b0: {
        'l1: loop {
            _10 = _5.wrapping_add(const { rt::pick(12, 16) });
            _9 = f68_len(_10);
            _7 = _9 == 0usize;
            _12 = _5;
            _11 = f227_search_along(_12, _1, _2, _3);
            _31 = rt::Enum::variant_of(&_11);
            match _31 as u32 {
                0 => {
                    _13 = rt::field::<_, usize>(&_11, 0, const { rt::pick(4, 8) });
                    _15 = _5;
                    _16 = T56_Result::v0(_13);
                    _18 = _6;
                    _19 = rt::Int::add(_13, 1usize);
                    _17 = f171_after(_18, _19);
                    _14 = T58_generated_6fd323230fcf4bdc { f0: rt::non_null_field(_15), f1: _16, f2: _17, f3: _7 };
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
                _23 = T56_Result::v1(_8);
                _24 = f171_after(_6, _8);
                _21 = T58_generated_6fd323230fcf4bdc { f0: rt::non_null_field(_22), f1: _23, f2: _24, f3: true };
                return _21;
            }
            _26 = _5.wrapping_add(const { rt::pick(12, 16) });
            _25 = f70_at(_26, _8);
            _5 = _25;
            _27 = f173_to_child(_6, _8);
            _6 = _27;
        }
    }
    rt::unreachable()
}

/// `std::collections::btree_map::raw::one_fewer`
#[inline]
pub unsafe fn f186_one_fewer(mut _0: usize) -> usize {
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
pub unsafe fn f187_remove(mut _0: *mut u8, mut _1: usize) -> T46_generated_5515cc7a453fbe40 {
    let mut _2: T46_generated_5515cc7a453fbe40;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: T41_RefSlice;
    let mut _6: T41_RefSlice;
    let mut _7: usize;
    let mut _8: T30_Place;
    let mut _9: T71_generated_5515cc7a453fbe40;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: u16;
    let mut _14: u16;
    let mut _15: T43_generated_5515cc7a453fbe40;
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
    _9 = T71_generated_5515cc7a453fbe40 { f0: _10, f1: _11 };
    _3 = _9.f0;
    _4 = _9.f1;
    _20 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _18 = _20 as usize;
    _21 = _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _19 = _21 as usize;
    _17 = _0;
    _15 = f141_slots_mut_by(_17, _18, _3, _19);
    _5 = _15.f0;
    _6 = _15.f1;
    _22 = _1;
    _34 = _5.f1;
    _32 = _5.f0;
    _34 = rt::Int::sub(_34, _22);
    _34 = rt::Int::sub(_34, 1usize);
    _38 = _32.cast::<T39_Slot>().wrapping_add(_22).cast::<u8>();
    _23 = _38;
    _7 = f142_take(_23);
    _24 = _1;
    _34 = _6.f1;
    _32 = _6.f0;
    _34 = rt::Int::sub(_34, _24);
    _34 = rt::Int::sub(_34, 1usize);
    _38 = _32.cast::<T40_Slot>().wrapping_add(_24).cast::<u8>();
    _25 = _38;
    _8 = f143_take(_25);
    _26 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
    _27 = rt::Int::sub(_26, 1u16);
    _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().write(_27);
    _28 = _0;
    _29 = _0.wrapping_add(const { rt::pick(6, 10) });
    _30 = _0.wrapping_add(const { rt::pick(10, 14) });
    _31 = f228_close(_28, _29, _3, _30, _4, _1);
    _2 = T46_generated_5515cc7a453fbe40 { f0: _7, f1: _8 };
    return _2;
}

/// `std::collections::btree_map::by_position::impl-RawMap-K-V-2::remove_at<usize, demos_follower::Place, impl core::ops::impl-Drop-for-T<usize>, impl demos_follower::Place::impl-Drop>`
pub unsafe fn f188_remove_at(mut _0: *mut u8, mut _1: T57_Position) -> T46_generated_5515cc7a453fbe40 {
    let mut _2: T46_generated_5515cc7a453fbe40;
    let mut _3: T46_generated_5515cc7a453fbe40;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: ();
    _4 = _0;
    _3 = f229_remove_at(_4, _1);
    _5 = _0;
    _6 = _0.wrapping_add(const { rt::pick(24, 40) });
    _7 = f230_lose_one(_5, _6);
    _2 = _3;
    return _2;
}

/// `std::collections::btree_map::search::search_along<u64, usize, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<u64, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<u64, impl core::cmp::scalars::impl-Ord-for-u64>>>`
#[inline(always)]
pub unsafe fn f189_search_along(mut _0: *mut u8, mut _1: T11_Trend, mut _2: usize, mut _3: T55_Key) -> T56_Result {
    let mut _4: T56_Result;
    let mut _5: T41_RefSlice;
    let mut _6: T41_RefSlice;
    let mut _7: *mut u8;
    let mut _9: usize;
    _6 = f231_keys(_0);
    _9 = _6.f1;
    _7 = _6.f0;
    _5 = T41_RefSlice { f0: rt::non_null_field(_7), f1: _9 };
    _4 = f232_follow(_5, _1, _2, _3);
    return _4;
}

/// `std::collections::btree_map::editing::impl-Node-K-V-2::insert_at<u64, usize>`
pub unsafe fn f192_insert_at(mut _0: *mut u8, mut _1: T57_Position, mut _2: T32_generated_5515cc7a453fbe40) -> T57_Position {
    let mut _3: T57_Position;
    let mut _4: usize;
    let mut _5: T57_Position;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: T57_Position;
    let mut _9: usize;
    let mut _10: T69_generated_5515cc7a453fbe40;
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _13: bool;
    let mut _14: usize;
    let mut _15: *mut u8;
    let mut _16: *mut u8;
    let mut _17: ();
    let mut _18: T57_Position;
    let mut _19: usize;
    let mut _20: T57_Position;
    let mut _21: *mut u8;
    let mut _22: *mut u8;
    let mut _23: bool;
    let mut _24: bool;
    let mut _25: *mut u8;
    let mut _26: T57_Position;
    let mut _27: bool;
    let mut _29: *mut u8;
    _10 = f212_split(_1);
    _4 = _10.f0;
    _5 = _10.f1;
    _12 = _0;
    _11 = f71_len(_12);
    _6 = f213_min(_4, _11);
    _15 = _0.wrapping_add(const { rt::pick(12, 16) });
    _14 = f68_len(_15);
    _13 = _6 >= _14;
    if _13 {
        _16 = _0;
        _17 = f233_insert_seldom(_16, _6, _2);
        _19 = f215_wrapping_add(_6, 1usize);
        _20 = f216_first();
        _18 = f217_join(_19, _20);
        return _18;
    }
    _21 = _0.wrapping_add(const { rt::pick(12, 16) });
    _7 = f70_at(_21, _6);
    _22 = _7;
    _8 = f192_insert_at(_22, _5, _2);
    _25 = _7;
    _24 = f176_is_too_full(_25);
    _23 = !_24;
    if _23 {
        _26 = f217_join(_6, _8);
        return _26;
    }
    _9 = f177_cut_for(_8);
    _29 = _0;
    _27 = f234_split_child(_29, _6, 63usize, _9);
    _3 = f179_after_split(_6, _9, _8);
    return _3;
}

/// `std::collections::btree_map::node::impl-Node-K-V::grow<u64, usize>`
pub unsafe fn f194_grow(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: T6_Row;
    let mut _3: T8_Vec;
    let mut _4: bool;
    let mut _5: T70_generated_5515cc7a453fbe40;
    let mut _6: *mut u8;
    let mut _7: T66_Path;
    let mut _8: T67_generated_7f443bcd057b90f4;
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
    _5 = f219_first_leaf(_6);
    _7 = _5.f1;
    _4 = f220_is_longest(_7);
    if _4 {
        _8 = f181_out_of_memory();
        rt::unreachable();
    }
    _9 = _0;
    _10 = f56_new();
    _2 = f221_replace(_9, _10);
    _11 = _0.wrapping_add(const { rt::pick(12, 16) });
    _12 = f57_new();
    _3 = f222_replace(_11, _12);
    _15 = T5_Node { f0: _2, f1: _3 };
    _14 = _0.wrapping_add(const { rt::pick(12, 16) });
    _16 = f223_push(_14, _15);
    _19 = _0;
    _17 = f234_split_child(_19, 0usize, 63usize, _1);
    return ();
}

/// `std::collections::btree_map::room::try_open<u64, usize>`
#[inline(always)]
pub unsafe fn f195_try_open(mut _0: *mut u8, mut _1: *mut u8, mut _2: *mut u8, mut _3: *mut u8, mut _4: usize, mut _5: usize) -> bool {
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
                _10 = f239_is_light();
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
            _11 = f240_try_reserve(_13, _15, _17, _18, _4, 1usize);
            return _11;
        }
    }
    _25 = _3;
    _20 = _0;
    _22 = _1;
    _24 = _2;
    _6 = f241_try_shift(_20, _22, _24, _25, _4, _5);
    return _6;
}

/// `core::slot::impl-Slot-T::put<u64>`
#[inline]
pub unsafe fn f196_put(mut _0: *mut u8, mut _1: u64) -> () {
    let mut _2: *mut u8;
    let mut _3: ();
    _2 = _0;
    _2.cast::<u64>().write(_1);
    _3 = ();
    return ();
}

/// `std::collections::btree_map::by_key::find_mut<u64, usize, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<u64, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>>>`
#[inline(always)]
pub unsafe fn f198_find_mut(mut _0: *mut u8, mut _1: T11_Trend, mut _2: usize, mut _3: T7_Block) -> T58_generated_6fd323230fcf4bdc {
    let mut _5: *mut u8;
    let mut _6: T66_Path;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _11: T56_Result;
    let mut _12: *mut u8;
    let mut _13: usize;
    let mut _14: T58_generated_6fd323230fcf4bdc;
    let mut _15: *mut u8;
    let mut _16: T56_Result;
    let mut _17: T57_Position;
    let mut _18: T66_Path;
    let mut _19: usize;
    let mut _20: usize;
    let mut _21: T58_generated_6fd323230fcf4bdc;
    let mut _22: *mut u8;
    let mut _23: T56_Result;
    let mut _24: T57_Position;
    let mut _25: *mut u8;
    let mut _26: *mut u8;
    let mut _27: T66_Path;
    let mut _31: u32;
    _5 = _0;
    _6 = f169_root();
    'b0: {
        'l1: loop {
            _10 = _5.wrapping_add(const { rt::pick(12, 16) });
            _9 = f68_len(_10);
            _7 = _9 == 0usize;
            _12 = _5;
            _11 = f242_search_along(_12, _1, _2, _3);
            _31 = rt::Enum::variant_of(&_11);
            match _31 as u32 {
                0 => {
                    _13 = rt::field::<_, usize>(&_11, 0, const { rt::pick(4, 8) });
                    _15 = _5;
                    _16 = T56_Result::v0(_13);
                    _18 = _6;
                    _19 = rt::Int::add(_13, 1usize);
                    _17 = f171_after(_18, _19);
                    _14 = T58_generated_6fd323230fcf4bdc { f0: rt::non_null_field(_15), f1: _16, f2: _17, f3: _7 };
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
                _23 = T56_Result::v1(_8);
                _24 = f171_after(_6, _8);
                _21 = T58_generated_6fd323230fcf4bdc { f0: rt::non_null_field(_22), f1: _23, f2: _24, f3: true };
                return _21;
            }
            _26 = _5.wrapping_add(const { rt::pick(12, 16) });
            _25 = f70_at(_26, _8);
            _5 = _25;
            _27 = f173_to_child(_6, _8);
            _6 = _27;
        }
    }
    rt::unreachable()
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::remove<u64, usize>`
#[inline(always)]
pub unsafe fn f199_remove(mut _0: *mut u8, mut _1: usize) -> T32_generated_5515cc7a453fbe40 {
    let mut _2: T32_generated_5515cc7a453fbe40;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: T41_RefSlice;
    let mut _6: T41_RefSlice;
    let mut _7: u64;
    let mut _8: usize;
    let mut _9: T71_generated_5515cc7a453fbe40;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: u16;
    let mut _14: u16;
    let mut _15: T43_generated_5515cc7a453fbe40;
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
    _9 = T71_generated_5515cc7a453fbe40 { f0: _10, f1: _11 };
    _3 = _9.f0;
    _4 = _9.f1;
    _20 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _18 = _20 as usize;
    _21 = _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _19 = _21 as usize;
    _17 = _0;
    _15 = f157_slots_mut_by(_17, _18, _3, _19);
    _5 = _15.f0;
    _6 = _15.f1;
    _22 = _1;
    _34 = _5.f1;
    _32 = _5.f0;
    _34 = rt::Int::sub(_34, _22);
    _34 = rt::Int::sub(_34, 1usize);
    _38 = _32.cast::<T48_Slot>().wrapping_add(_22).cast::<u8>();
    _23 = _38;
    _7 = f158_take(_23);
    _24 = _1;
    _34 = _6.f1;
    _32 = _6.f0;
    _34 = rt::Int::sub(_34, _24);
    _34 = rt::Int::sub(_34, 1usize);
    _38 = _32.cast::<T39_Slot>().wrapping_add(_24).cast::<u8>();
    _25 = _38;
    _8 = f142_take(_25);
    _26 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
    _27 = rt::Int::sub(_26, 1u16);
    _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().write(_27);
    _28 = _0;
    _29 = _0.wrapping_add(const { rt::pick(6, 10) });
    _30 = _0.wrapping_add(const { rt::pick(10, 14) });
    _31 = f243_close(_28, _29, _3, _30, _4, _1);
    _2 = T32_generated_5515cc7a453fbe40 { f0: _7, f1: _8 };
    return _2;
}

/// `std::collections::btree_map::by_position::impl-RawMap-K-V-2::remove_at<u64, usize, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>>`
pub unsafe fn f200_remove_at(mut _0: *mut u8, mut _1: T57_Position) -> T32_generated_5515cc7a453fbe40 {
    let mut _2: T32_generated_5515cc7a453fbe40;
    let mut _3: T32_generated_5515cc7a453fbe40;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: ();
    _4 = _0;
    _3 = f244_remove_at(_4, _1);
    _5 = _0;
    _6 = _0.wrapping_add(const { rt::pick(24, 40) });
    _7 = f245_lose_one(_5, _6);
    _2 = _3;
    return _2;
}

/// `std::collections::btree_map::block::padding`
#[inline(always)]
pub unsafe fn f201_padding(mut _0: usize, mut _1: usize, mut _2: usize) -> usize {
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
pub unsafe fn f202_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T41_RefSlice {
    let mut _2: T41_RefSlice;
    let mut _3: T41_RefSlice;
    let mut _4: usize;
    let mut _5: T41_RefSlice;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _9: usize;
    _4 = size_of::<[T39_Slot; 0]>();
    _6 = _0;
    _5 = T41_RefSlice { f0: rt::non_null_field(_6), f1: _1 };
    _9 = _5.f1;
    _7 = _5.f0;
    _3 = T41_RefSlice { f0: rt::non_null_field(_7), f1: _9 };
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T41_RefSlice { f0: rt::non_null_field(_7), f1: _9 };
    return _2;
}

/// `core::slice::from_raw_parts_mut<core::slot::Slot<demos_follower::Place>>`
#[inline]
pub unsafe fn f203_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T41_RefSlice {
    let mut _2: T41_RefSlice;
    let mut _3: T41_RefSlice;
    let mut _4: usize;
    let mut _5: T41_RefSlice;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _9: usize;
    _4 = size_of::<[T40_Slot; 0]>();
    _6 = _0;
    _5 = T41_RefSlice { f0: rt::non_null_field(_6), f1: _1 };
    _9 = _5.f1;
    _7 = _5.f0;
    _3 = T41_RefSlice { f0: rt::non_null_field(_7), f1: _9 };
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T41_RefSlice { f0: rt::non_null_field(_7), f1: _9 };
    return _2;
}

/// `std::collections::btree_map::block::shortcut`
#[inline(always)]
pub unsafe fn f204_shortcut(mut _0: usize, mut _1: usize, mut _2: usize, mut _3: usize, mut _4: usize) -> usize {
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: bool;
    _7 = f138_has_shortcut(_2, _3);
    _6 = !_7;
    if _6 {
        return 0usize;
    }
    _5 = f139_distance(_0, _1, _2, _3, _4);
    return _5;
}

/// `std::collections::btree_map::block::block_size`
#[inline(always)]
pub unsafe fn f205_block_size(mut _0: usize, mut _1: usize, mut _2: usize, mut _3: usize) -> usize {
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: usize;
    _6 = rt::Int::mul(_0, _1);
    _7 = f201_padding(_0, _1, _3);
    _5 = rt::Int::add(_6, _7);
    _8 = rt::Int::mul(_0, _2);
    _4 = rt::Int::add(_5, _8);
    return _4;
}

/// `alloc::alloc::deallocate_bytes`
#[inline]
pub unsafe fn f206_deallocate_bytes(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> () {
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: ();
    _4 = S0_LEDGER.get();
    _3 = _4;
    _5 = f246_give_back(_0, _1, _2);
    return ();
}

/// `alloc::alloc::impl-Allocator-for-Global::deallocate`
#[inline]
pub unsafe fn f207_deallocate(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> () {
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: ();
    _5 = S0_LEDGER.get();
    _4 = _5;
    _6 = f246_give_back(_1, _2, _3);
    return ();
}

/// `core::slice::from_raw_parts_mut<core::slot::Slot<u64>>`
#[inline]
pub unsafe fn f208_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T41_RefSlice {
    let mut _2: T41_RefSlice;
    let mut _3: T41_RefSlice;
    let mut _4: usize;
    let mut _5: T41_RefSlice;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _9: usize;
    _4 = size_of::<[T48_Slot; 0]>();
    _6 = _0;
    _5 = T41_RefSlice { f0: rt::non_null_field(_6), f1: _1 };
    _9 = _5.f1;
    _7 = _5.f0;
    _3 = T41_RefSlice { f0: rt::non_null_field(_7), f1: _9 };
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T41_RefSlice { f0: rt::non_null_field(_7), f1: _9 };
    return _2;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::keys<usize, demos_follower::Place>`
#[inline(always)]
pub unsafe fn f209_keys(mut _0: *mut u8) -> T41_RefSlice {
    let mut _1: T41_RefSlice;
    let mut _2: T41_RefSlice;
    let mut _3: T41_RefSlice;
    let mut _4: T43_generated_5515cc7a453fbe40;
    let mut _5: *mut u8;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: u16;
    let mut _10: u16;
    let mut _11: u16;
    let mut _12: T41_RefSlice;
    let mut _13: T41_RefSlice;
    let mut _14: *mut u8;
    let mut _15: T41_RefSlice;
    let mut _16: usize;
    let mut _17: u16;
    let mut _18: T43_generated_5515cc7a453fbe40;
    let mut _19: *mut u8;
    let mut _21: usize;
    _5 = _0;
    _9 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _6 = _9 as usize;
    _10 = _0.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _7 = _10 as usize;
    _11 = _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _8 = _11 as usize;
    _4 = f72_slots(_5, _6, _7, _8);
    _3 = _4.f0;
    {
        let mut storage = core::mem::MaybeUninit::<T43_generated_5515cc7a453fbe40>::uninit();
        _14 = (&raw mut storage).cast::<u8>();
        _15 = _3;
        _17 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
        _16 = _17 as usize;
        _18 = f247_split_at(_15, _16);
        _14.cast::<T43_generated_5515cc7a453fbe40>().write(_18);
        _21 = _14.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
        _19 = rt::non_null(_14.cast::<*mut u8>().read());
        _13 = T41_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
        _12 = f248_values(_13);
        _21 = _12.f1;
        _19 = _12.f0;
        _2 = T41_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
    }
    _21 = _2.f1;
    _19 = _2.f0;
    _1 = T41_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
    return _1;
}

/// `std::collections::btree_map::search::search<usize, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<usize, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>>>`
#[inline(always)]
pub unsafe fn f210_search(mut _0: T41_RefSlice, mut _1: usize, mut _2: T7_Block) -> T56_Result {
    let mut _3: T56_Result;
    let mut _4: bool;
    let mut _5: T56_Result;
    let mut _6: T41_RefSlice;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: bool;
    let mut _10: usize;
    let mut _11: T56_Result;
    let mut _12: T41_RefSlice;
    let mut _13: bool;
    let mut _14: bool;
    let mut _15: bool;
    let mut _16: usize;
    let mut _17: T75_Ordering;
    let mut _18: T41_RefSlice;
    let mut _19: *mut u8;
    let mut _20: T41_RefSlice;
    let mut _21: T74_Result;
    let mut _22: usize;
    let mut _23: T56_Result;
    let mut _24: usize;
    let mut _25: T56_Result;
    let mut _26: T41_RefSlice;
    let mut _27: *mut u8;
    let mut _29: usize;
    let mut _30: u32;
    _4 = f249_is_like_number();
    if _4 {
        _29 = _0.f1;
        _27 = _0.f0;
        _6 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _5 = f250_narrow(_6, _2);
        return _5;
    }
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _7 = f251_is_like_text();
                    if _7 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _10 = f107_len(_0);
                _8 = _10 >= 16usize;
                if _8 {
                } else {
                    break 'b1;
                }
                _9 = f253_is_spread(_1);
                if _9 {
                } else {
                    break 'b1;
                }
            }
            _29 = _0.f1;
            _27 = _0.f0;
            _12 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
            _11 = f254_scan(_12, _2);
            return _11;
        }
    }
    'b4: {
        'b5: {
            _13 = f255_is_plain();
            if _13 {
            } else {
                break 'b5;
            }
            _16 = f107_len(_0);
            _14 = _16 >= 16usize;
            if _14 {
            } else {
                break 'b5;
            }
            _29 = _0.f1;
            _27 = _0.f0;
            _18 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
            _17 = f256_probe(_18, 3usize, _2);
            _15 = f257_is_lt(_17);
            if _15 {
            } else {
                break 'b5;
            }
            {
                let mut storage = core::mem::MaybeUninit::<T74_Result>::uninit();
                _19 = (&raw mut storage).cast::<u8>();
                _29 = _0.f1;
                _27 = _0.f0;
                _20 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
                _21 = f258_stride(_20, 0usize, 3usize, 0usize, _2);
                _19.cast::<T74_Result>().write(_21);
                _30 = <T74_Result as rt::Enum>::variant(_19, true);
                match _30 as u32 {
                    0 => {
                        _22 = _19.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                        _23 = T56_Result::v0(_22);
                        return _23;
                    }
                    1 => {
                        _24 = _19.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                        _25 = T56_Result::v1(_24);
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
    _26 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _3 = f259_halve(_26, _2);
    return _3;
}

/// `std::collections::btree_map::search::follow<usize, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<usize, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<usize, impl core::cmp::scalars::impl-Ord-for-usize>>>`
#[inline(always)]
pub unsafe fn f211_follow(mut _0: T41_RefSlice, mut _1: T11_Trend, mut _2: usize, mut _3: T55_Key) -> T56_Result {
    let mut _4: T56_Result;
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: u16;
    let mut _10: u16;
    let mut _11: usize;
    let mut _12: bool;
    let mut _13: u16;
    let mut _14: T75_Ordering;
    let mut _15: T41_RefSlice;
    let mut _17: bool;
    let mut _18: T56_Result;
    let mut _19: T56_Result;
    let mut _21: bool;
    let mut _22: usize;
    let mut _23: T56_Result;
    let mut _24: T41_RefSlice;
    let mut _25: *mut u8;
    let mut _27: usize;
    let mut _28: u32;
    _5 = f107_len(_0);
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
            _15 = T41_RefSlice { f0: rt::non_null_field(_25), f1: _27 };
            _14 = f260_probe(_15, _11, _3);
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
                            _18 = T56_Result::v1(0usize);
                            return _18;
                        }
                    }
                    1 => {
                        'b6: {
                            _19 = T56_Result::v0(_11);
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
                            _23 = T56_Result::v1(_5);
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
    _24 = T41_RefSlice { f0: rt::non_null_field(_25), f1: _27 };
    _4 = f261_search(_24, _2, _3);
    return _4;
}

/// `std::collections::btree_map::position::impl-Position::split`
#[inline]
pub unsafe fn f212_split(mut _0: T57_Position) -> T69_generated_5515cc7a453fbe40 {
    let mut _1: T69_generated_5515cc7a453fbe40;
    let mut _2: usize;
    let mut _3: u64;
    let mut _4: u64;
    let mut _5: T57_Position;
    let mut _6: u64;
    let mut _7: u64;
    let mut _8: u64;
    _4 = _0.f0;
    _3 = rt::Int::shr(_4, 57u32 as u64);
    _2 = rt::exact!(_3, u64, usize);
    _8 = _0.f0;
    _7 = rt::Int::shl(_8, 6u32 as u64);
    _6 = _7 & 9223372036854775807u64;
    _5 = T57_Position { f0: _6 };
    _1 = T69_generated_5515cc7a453fbe40 { f0: _2, f1: _5 };
    return _1;
}

/// `core::cmp::impl-usize::min`
#[inline]
pub unsafe fn f213_min(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize;
    _2 = Ord::min(_0, _1);
    return _2;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::insert_seldom<usize, demos_follower::Place>`
#[inline(never)]
pub unsafe fn f214_insert_seldom(mut _0: *mut u8, mut _1: usize, mut _2: T46_generated_5515cc7a453fbe40) -> () {
    let mut _3: usize;
    let mut _4: T30_Place;
    let mut _5: *mut u8;
    let mut _6: ();
    _3 = _2.f0;
    _4 = _2.f1;
    _5 = _0;
    _6 = f127_insert(_5, _1, _3, _4);
    return ();
}

/// `core::num::unsigned::arithmetic::impl-usize::wrapping_add`
#[inline]
pub unsafe fn f215_wrapping_add(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize;
    _2 = _0.wrapping_add(_1);
    return _2;
}

/// `std::collections::btree_map::position::impl-Position::first`
#[inline]
pub unsafe fn f216_first() -> T57_Position {
    let mut _0: T57_Position;
    _0 = T57_Position { f0: 0u64 };
    return _0;
}

/// `std::collections::btree_map::position::impl-Position::join`
#[inline]
pub unsafe fn f217_join(mut _0: usize, mut _1: T57_Position) -> T57_Position {
    let mut _2: T57_Position;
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
    _2 = T57_Position { f0: _3 };
    return _2;
}

/// `std::collections::btree_map::node::impl-Node-K-V::split_child<usize, demos_follower::Place>`
pub unsafe fn f218_split_child(mut _0: *mut u8, mut _1: usize, mut _2: usize, mut _3: usize) -> bool {
    let mut _4: bool;
    let mut _5: T46_generated_5515cc7a453fbe40;
    let mut _6: T5_Node;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: T76_Option;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _15: *mut u8;
    let mut _16: usize;
    let mut _17: T5_Node;
    let mut _18: ();
    let mut _19: T78_Location;
    let mut _23: u32;
    'b0: {
        'b1: {
            {
                let mut storage = core::mem::MaybeUninit::<T76_Option>::uninit();
                _7 = (&raw mut storage).cast::<u8>();
                _9 = _0.wrapping_add(const { rt::pick(12, 16) });
                _8 = f70_at(_9, _1);
                _10 = _8;
                _11 = f262_split(_10, _2, _3);
                _7.cast::<T76_Option>().write(_11);
                _23 = <T76_Option as rt::Enum>::variant(_7, true);
                match _23 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b1;
                    }
                }
                _5 = _7.cast::<T46_generated_5515cc7a453fbe40>().read();
                _6 = _7.wrapping_add(const { rt::pick_layout(16, 24, 24) }).cast::<T5_Node>().read();
            }
            break 'b0;
        }
        return false;
    }
    _12 = _0;
    _13 = f214_insert_seldom(_12, _1, _5);
    _16 = rt::Int::add(_1, 1usize);
    _17 = _6;
    _15 = _0.wrapping_add(const { rt::pick(12, 16) });
    _19 = T78_Location::v0();
    _18 = f263_insert(_15, _16, _17, _19);
    _4 = true;
    return _4;
}

/// `std::collections::btree_map::position::impl-Node-K-V::first_leaf<usize, demos_follower::Place>`
/// `std::collections::btree_map::position::impl-Node-K-V::first_leaf<u64, usize>`
pub unsafe fn f219_first_leaf(mut _0: *mut u8) -> T70_generated_5515cc7a453fbe40 {
    let mut _1: T70_generated_5515cc7a453fbe40;
    let mut _2: *mut u8;
    let mut _3: T66_Path;
    let mut _4: T70_generated_5515cc7a453fbe40;
    let mut _5: T66_Path;
    let mut _6: T79_Option;
    let mut _7: T70_generated_5515cc7a453fbe40;
    let mut _8: *mut u8;
    let mut _9: T66_Path;
    let mut _10: T66_Path;
    let mut _14: u32;
    _5 = f169_root();
    _4 = T70_generated_5515cc7a453fbe40 { f0: rt::non_null_field(_0), f1: _5 };
    _2 = _4.f0;
    _3 = _4.f1;
    'b0: {
        'l1: loop {
            'b2: {
                'b3: {
                    _6 = f264_child(_2, _3, 0usize);
                    _14 = rt::Enum::variant_of(&_6);
                    match _14 as u32 {
                        1 => {
                        }
                        _ => {
                            break 'b3;
                        }
                    }
                    _7 = rt::field::<_, T70_generated_5515cc7a453fbe40>(&_6, 1, 0);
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
    _1 = T70_generated_5515cc7a453fbe40 { f0: rt::non_null_field(_2), f1: _3 };
    return _1;
}

/// `std::collections::btree_map::position::impl-Path::is_longest`
#[inline]
pub unsafe fn f220_is_longest(mut _0: T66_Path) -> bool {
    let mut _1: bool;
    let mut _2: u32;
    _2 = _0.f1;
    _1 = _2 < 6u32;
    return _1;
}

/// `core::mem::replace<std::collections::btree_map::row::Row<usize, demos_follower::Place>>`
/// `core::mem::replace<std::collections::btree_map::row::Row<u64, usize>>`
#[inline]
pub unsafe fn f221_replace(mut _0: *mut u8, mut _1: T6_Row) -> T6_Row {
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
pub unsafe fn f222_replace(mut _0: *mut u8, mut _1: T8_Vec) -> T8_Vec {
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
pub unsafe fn f223_push(mut _0: *mut u8, mut _1: T5_Node) -> () {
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
        _7 = f265_doubled(_4, _8);
        _10 = _0.wrapping_add(const { rt::pick(12, 24) });
        _11 = rt::non_null(_2.cast::<*mut u8>().read());
        _9 = f266_grow_to(_10, _11, _4, _7);
        _2.cast::<*mut u8>().write(_9);
        _2.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().write(_7);
    }
    _13 = rt::non_null(_2.cast::<*mut u8>().read());
    _12 = f98_slot(_13, _4);
    _12.cast::<T5_Node>().write(_1);
    _14 = ();
    _15 = rt::Int::add(_4, 1usize);
    _2.wrapping_add(const { rt::pick(8, 16) }).cast::<usize>().write(_15);
    return ();
}

/// `std::collections::btree_map::shifting::is_light<usize, demos_follower::Place>`
#[inline(always)]
pub unsafe fn f224_is_light() -> bool {
    let mut _0: bool;
    let mut _1: usize;
    let mut _2: usize;
    let mut _3: usize;
    _2 = f267_size_of();
    _3 = f268_size_of();
    _1 = f215_wrapping_add(_2, _3);
    _0 = _1 <= 16usize;
    return _0;
}

/// `std::collections::btree_map::room::try_reserve<usize, demos_follower::Place>`
#[inline(always)]
pub unsafe fn f225_try_reserve(mut _0: *mut u8, mut _1: *mut u8, mut _2: *mut u8, mut _3: *mut u8, mut _4: usize, mut _5: usize) -> bool {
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
    let mut _22: T80_Spare;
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
    _22 = T80_Spare::v0();
    _15 = _0;
    _17 = _1;
    _19 = _2;
    _21 = _3;
    _6 = f269_try_make_room(_15, _17, _19, _21, _4, _5, _22);
    return _6;
}

/// `std::collections::btree_map::room::try_shift<usize, demos_follower::Place>`
#[inline(always)]
pub unsafe fn f226_try_shift(mut _0: *mut u8, mut _1: *mut u8, mut _2: *mut u8, mut _3: *mut u8, mut _4: usize, mut _5: usize) -> bool {
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: T41_RefSlice;
    let mut _10: T41_RefSlice;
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
    let mut _27: T80_Spare;
    let mut _29: *mut u8;
    let mut _31: *mut u8;
    let mut _32: usize;
    let mut _33: *mut u8;
    let mut _34: ();
    let mut _35: u16;
    let mut _36: bool;
    let mut _37: T80_Spare;
    let mut _38: bool;
    let mut _39: bool;
    let mut _40: bool;
    let mut _42: *mut u8;
    let mut _44: *mut u8;
    let mut _46: *mut u8;
    let mut _47: *mut u8;
    let mut _48: T80_Spare;
    let mut _49: T43_generated_5515cc7a453fbe40;
    let mut _51: *mut u8;
    let mut _52: usize;
    let mut _53: usize;
    let mut _54: usize;
    let mut _55: u16;
    let mut _56: u16;
    let mut _57: u16;
    let mut _59: T41_RefSlice;
    let mut _60: T41_RefSlice;
    let mut _61: ();
    let mut _62: *mut u8;
    let mut _64: usize;
    _11 = _1.cast::<u16>().read();
    _7 = _11 as usize;
    _14 = _2.cast::<u16>().read();
    _13 = _14 as usize;
    _12 = rt::Int::sub(_13, _7);
    _8 = rt::Int::sub(_12, _4);
    _15 = f270_opens_front(_5, _4, _7, _8);
    if _15 {
        'b0: {
            'b1: {
                _16 = _7 == 0usize;
                if _16 {
                } else {
                    break 'b1;
                }
                _27 = T80_Spare::v1();
                _20 = _0;
                _22 = _1;
                _24 = _2;
                _26 = _3;
                _18 = f269_try_make_room(_20, _22, _24, _26, _4, 1usize, _27);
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
        _34 = f271_open_front(_29, _31, _32, _33, _4, _5);
        return true;
    }
    _36 = _8 == 0usize;
    if _36 {
        _38 = f272_is_two_sided(_4);
        if _38 {
            _37 = T80_Spare::v2();
        } else {
            _37 = T80_Spare::v0();
        }
        _47 = _3;
        _48 = _37;
        _42 = _0;
        _44 = _1;
        _46 = _2;
        _40 = f269_try_make_room(_42, _44, _46, _47, _4, 1usize, _48);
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
    _49 = f141_slots_mut_by(_51, _52, _53, _54);
    _9 = _49.f0;
    _10 = _49.f1;
    _64 = _10.f1;
    _62 = _10.f0;
    _60 = T41_RefSlice { f0: rt::non_null_field(_62), f1: _64 };
    _64 = _9.f1;
    _62 = _9.f0;
    _59 = T41_RefSlice { f0: rt::non_null_field(_62), f1: _64 };
    _61 = f273_open(_59, _60, _5, _4);
    _6 = true;
    return _6;
}

/// `std::collections::btree_map::search::search_along<usize, demos_follower::Place, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<usize, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>>>`
#[inline(always)]
pub unsafe fn f227_search_along(mut _0: *mut u8, mut _1: T11_Trend, mut _2: usize, mut _3: T7_Block) -> T56_Result {
    let mut _4: T56_Result;
    let mut _5: T41_RefSlice;
    let mut _6: T41_RefSlice;
    let mut _7: *mut u8;
    let mut _9: usize;
    _6 = f209_keys(_0);
    _9 = _6.f1;
    _7 = _6.f0;
    _5 = T41_RefSlice { f0: rt::non_null_field(_7), f1: _9 };
    _4 = f274_follow(_5, _1, _2, _3);
    return _4;
}

/// `std::collections::btree_map::room::close<usize, demos_follower::Place>`
#[inline]
pub unsafe fn f228_close(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: *mut u8, mut _4: usize, mut _5: usize) -> () {
    let mut _6: usize;
    let mut _7: T41_RefSlice;
    let mut _8: T41_RefSlice;
    let mut _9: u16;
    let mut _10: T43_generated_5515cc7a453fbe40;
    let mut _12: *mut u8;
    let mut _13: usize;
    let mut _14: u16;
    let mut _15: bool;
    let mut _16: bool;
    let mut _17: usize;
    let mut _19: T41_RefSlice;
    let mut _20: T41_RefSlice;
    let mut _21: ();
    let mut _23: T41_RefSlice;
    let mut _24: T41_RefSlice;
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
    _10 = f141_slots_mut_by(_12, _6, _2, _13);
    _7 = _10.f0;
    _8 = _10.f1;
    _17 = rt::Int::add(_4, 1usize);
    _16 = f275_is_near_front(_5, _17);
    _15 = !_16;
    if _15 {
        _38 = _8.f1;
        _36 = _8.f0;
        _20 = T41_RefSlice { f0: rt::non_null_field(_36), f1: _38 };
        _38 = _7.f1;
        _36 = _7.f0;
        _19 = T41_RefSlice { f0: rt::non_null_field(_36), f1: _38 };
        _21 = f276_close(_19, _20, _5, _4);
        return ();
    }
    _38 = _8.f1;
    _36 = _8.f0;
    _24 = T41_RefSlice { f0: rt::non_null_field(_36), f1: _38 };
    _38 = _7.f1;
    _36 = _7.f0;
    _23 = T41_RefSlice { f0: rt::non_null_field(_36), f1: _38 };
    _25 = f277_raise(_23, _24, 0usize, 0usize, _5);
    _28 = rt::Int::add(_6, 1usize);
    _27 = _0;
    _29 = f144_move_start(_27, _6, _28);
    _30 = _1.cast::<u16>().read();
    _31 = rt::Int::add(_30, 1u16);
    _1.cast::<u16>().write(_31);
    _34 = _0;
    _35 = rt::Int::add(_6, 1usize);
    _33 = f145_shortcut(_34, _35, _2);
    _32 = rt::exact!(_33, usize, u16);
    _3.cast::<u16>().write(_32);
    return ();
}

/// `std::collections::btree_map::editing::impl-Node-K-V::remove_at<usize, demos_follower::Place, impl core::ops::impl-Drop-for-T<usize>, impl demos_follower::Place::impl-Drop>`
pub unsafe fn f229_remove_at(mut _0: *mut u8, mut _1: T57_Position) -> T46_generated_5515cc7a453fbe40 {
    let mut _2: T46_generated_5515cc7a453fbe40;
    let mut _3: usize;
    let mut _4: T57_Position;
    let mut _5: usize;
    let mut _6: T46_generated_5515cc7a453fbe40;
    let mut _7: T69_generated_5515cc7a453fbe40;
    let mut _8: bool;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _11: T67_generated_7f443bcd057b90f4;
    let mut _12: bool;
    let mut _13: u64;
    let mut _14: T46_generated_5515cc7a453fbe40;
    let mut _15: *mut u8;
    let mut _16: T41_RefSlice;
    let mut _17: *mut u8;
    let mut _18: T41_RefSlice;
    let mut _19: *mut u8;
    let mut _20: *mut u8;
    let mut _21: ();
    let mut _22: T46_generated_5515cc7a453fbe40;
    let mut _23: bool;
    let mut _24: T67_generated_7f443bcd057b90f4;
    let mut _25: *mut u8;
    let mut _26: *mut u8;
    let mut _27: *mut u8;
    let mut _28: ();
    let mut _29: *mut u8;
    let mut _31: usize;
    _7 = f212_split(_1);
    _3 = _7.f0;
    _4 = _7.f1;
    _10 = _0;
    _9 = f71_len(_10);
    _8 = _3 <= _9;
    if _8 {
    } else {
        _11 = f278_abort();
        rt::unreachable();
    }
    _13 = _4.f0;
    _12 = _13 != 0u64;
    if _12 {
        _17 = _0.wrapping_add(const { rt::pick(12, 16) });
        _16 = f279_as_mut_slice(_17);
        _31 = _16.f1;
        _29 = _16.f0;
        _18 = T41_RefSlice { f0: rt::non_null_field(_29), f1: _31 };
        _15 = f280_checked_index_mut(_18, _3);
        _19 = _15;
        _14 = f229_remove_at(_19, _4);
        _20 = _0;
        _21 = f281_mend(_20, _3);
        _22 = _14;
        return _22;
    }
    _23 = 0usize < _3;
    if _23 {
    } else {
        _24 = f278_abort();
        rt::unreachable();
    }
    _5 = rt::Int::sub(_3, 1usize);
    _25 = _0;
    _26 = _0.wrapping_add(const { rt::pick(12, 16) });
    _6 = f282_take_own(_25, _26, _5);
    _27 = _0;
    _28 = f281_mend(_27, _5);
    _2 = _6;
    return _2;
}

/// `std::collections::btree_map::raw::lose_one<usize, demos_follower::Place, impl core::ops::impl-Drop-for-T<usize>, impl demos_follower::Place::impl-Drop>`
#[inline]
pub unsafe fn f230_lose_one(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _2: bool;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    _3 = _0;
    _2 = f283_shrink(_3);
    _5 = _1.cast::<usize>().read();
    _4 = f186_one_fewer(_5);
    _1.cast::<usize>().write(_4);
    return ();
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::keys<u64, usize>`
#[inline(always)]
pub unsafe fn f231_keys(mut _0: *mut u8) -> T41_RefSlice {
    let mut _1: T41_RefSlice;
    let mut _2: T41_RefSlice;
    let mut _3: T41_RefSlice;
    let mut _4: T43_generated_5515cc7a453fbe40;
    let mut _5: *mut u8;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: u16;
    let mut _10: u16;
    let mut _11: u16;
    let mut _12: T41_RefSlice;
    let mut _13: T41_RefSlice;
    let mut _14: *mut u8;
    let mut _15: T41_RefSlice;
    let mut _16: usize;
    let mut _17: u16;
    let mut _18: T43_generated_5515cc7a453fbe40;
    let mut _19: *mut u8;
    let mut _21: usize;
    _5 = _0;
    _9 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _6 = _9 as usize;
    _10 = _0.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _7 = _10 as usize;
    _11 = _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _8 = _11 as usize;
    _4 = f96_slots(_5, _6, _7, _8);
    _3 = _4.f0;
    {
        let mut storage = core::mem::MaybeUninit::<T43_generated_5515cc7a453fbe40>::uninit();
        _14 = (&raw mut storage).cast::<u8>();
        _15 = _3;
        _17 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
        _16 = _17 as usize;
        _18 = f284_split_at(_15, _16);
        _14.cast::<T43_generated_5515cc7a453fbe40>().write(_18);
        _21 = _14.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
        _19 = rt::non_null(_14.cast::<*mut u8>().read());
        _13 = T41_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
        _12 = f285_values(_13);
        _21 = _12.f1;
        _19 = _12.f0;
        _2 = T41_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
    }
    _21 = _2.f1;
    _19 = _2.f0;
    _1 = T41_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
    return _1;
}

/// `std::collections::btree_map::search::follow<u64, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<u64, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<u64, impl core::cmp::scalars::impl-Ord-for-u64>>>`
#[inline(always)]
pub unsafe fn f232_follow(mut _0: T41_RefSlice, mut _1: T11_Trend, mut _2: usize, mut _3: T55_Key) -> T56_Result {
    let mut _4: T56_Result;
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: u16;
    let mut _10: u16;
    let mut _11: usize;
    let mut _12: bool;
    let mut _13: u16;
    let mut _14: T75_Ordering;
    let mut _15: T41_RefSlice;
    let mut _17: bool;
    let mut _18: T56_Result;
    let mut _19: T56_Result;
    let mut _21: bool;
    let mut _22: usize;
    let mut _23: T56_Result;
    let mut _24: T41_RefSlice;
    let mut _25: *mut u8;
    let mut _27: usize;
    let mut _28: u32;
    _5 = f107_len(_0);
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
            _15 = T41_RefSlice { f0: rt::non_null_field(_25), f1: _27 };
            _14 = f287_probe(_15, _11, _3);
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
                            _18 = T56_Result::v1(0usize);
                            return _18;
                        }
                    }
                    1 => {
                        'b6: {
                            _19 = T56_Result::v0(_11);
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
                            _23 = T56_Result::v1(_5);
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
    _24 = T41_RefSlice { f0: rt::non_null_field(_25), f1: _27 };
    _4 = f288_search(_24, _2, _3);
    return _4;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::insert_seldom<u64, usize>`
#[inline(never)]
pub unsafe fn f233_insert_seldom(mut _0: *mut u8, mut _1: usize, mut _2: T32_generated_5515cc7a453fbe40) -> () {
    let mut _3: u64;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: ();
    _3 = _2.f0;
    _4 = _2.f1;
    _5 = _0;
    _6 = f134_insert(_5, _1, _3, _4);
    return ();
}

/// `std::collections::btree_map::node::impl-Node-K-V::split_child<u64, usize>`
pub unsafe fn f234_split_child(mut _0: *mut u8, mut _1: usize, mut _2: usize, mut _3: usize) -> bool {
    let mut _4: bool;
    let mut _5: T32_generated_5515cc7a453fbe40;
    let mut _6: T5_Node;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: T82_Option;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _15: *mut u8;
    let mut _16: usize;
    let mut _17: T5_Node;
    let mut _18: ();
    let mut _19: T78_Location;
    let mut _23: u32;
    'b0: {
        'b1: {
            {
                let mut storage = core::mem::MaybeUninit::<T82_Option>::uninit();
                _7 = (&raw mut storage).cast::<u8>();
                _9 = _0.wrapping_add(const { rt::pick(12, 16) });
                _8 = f70_at(_9, _1);
                _10 = _8;
                _11 = f289_split(_10, _2, _3);
                _7.cast::<T82_Option>().write(_11);
                _23 = <T82_Option as rt::Enum>::variant(_7, true);
                match _23 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b1;
                    }
                }
                _5 = _7.cast::<T32_generated_5515cc7a453fbe40>().read();
                _6 = _7.wrapping_add(const { rt::pick_layout(12, 16, 16) }).cast::<T5_Node>().read();
            }
            break 'b0;
        }
        return false;
    }
    _12 = _0;
    _13 = f233_insert_seldom(_12, _1, _5);
    _16 = rt::Int::add(_1, 1usize);
    _17 = _6;
    _15 = _0.wrapping_add(const { rt::pick(12, 16) });
    _19 = T78_Location::v0();
    _18 = f263_insert(_15, _16, _17, _19);
    _4 = true;
    return _4;
}

/// `std::collections::btree_map::shifting::is_light<u64, usize>`
#[inline(always)]
pub unsafe fn f239_is_light() -> bool {
    let mut _0: bool;
    let mut _1: usize;
    let mut _2: usize;
    let mut _3: usize;
    _2 = f293_size_of();
    _3 = f267_size_of();
    _1 = f215_wrapping_add(_2, _3);
    _0 = _1 <= 16usize;
    return _0;
}

/// `std::collections::btree_map::room::try_reserve<u64, usize>`
#[inline(always)]
pub unsafe fn f240_try_reserve(mut _0: *mut u8, mut _1: *mut u8, mut _2: *mut u8, mut _3: *mut u8, mut _4: usize, mut _5: usize) -> bool {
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
    let mut _22: T80_Spare;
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
    _22 = T80_Spare::v0();
    _15 = _0;
    _17 = _1;
    _19 = _2;
    _21 = _3;
    _6 = f294_try_make_room(_15, _17, _19, _21, _4, _5, _22);
    return _6;
}

/// `std::collections::btree_map::room::try_shift<u64, usize>`
#[inline(always)]
pub unsafe fn f241_try_shift(mut _0: *mut u8, mut _1: *mut u8, mut _2: *mut u8, mut _3: *mut u8, mut _4: usize, mut _5: usize) -> bool {
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: T41_RefSlice;
    let mut _10: T41_RefSlice;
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
    let mut _27: T80_Spare;
    let mut _29: *mut u8;
    let mut _31: *mut u8;
    let mut _32: usize;
    let mut _33: *mut u8;
    let mut _34: ();
    let mut _35: u16;
    let mut _36: bool;
    let mut _37: T80_Spare;
    let mut _38: bool;
    let mut _39: bool;
    let mut _40: bool;
    let mut _42: *mut u8;
    let mut _44: *mut u8;
    let mut _46: *mut u8;
    let mut _47: *mut u8;
    let mut _48: T80_Spare;
    let mut _49: T43_generated_5515cc7a453fbe40;
    let mut _51: *mut u8;
    let mut _52: usize;
    let mut _53: usize;
    let mut _54: usize;
    let mut _55: u16;
    let mut _56: u16;
    let mut _57: u16;
    let mut _59: T41_RefSlice;
    let mut _60: T41_RefSlice;
    let mut _61: ();
    let mut _62: *mut u8;
    let mut _64: usize;
    _11 = _1.cast::<u16>().read();
    _7 = _11 as usize;
    _14 = _2.cast::<u16>().read();
    _13 = _14 as usize;
    _12 = rt::Int::sub(_13, _7);
    _8 = rt::Int::sub(_12, _4);
    _15 = f295_opens_front(_5, _4, _7, _8);
    if _15 {
        'b0: {
            'b1: {
                _16 = _7 == 0usize;
                if _16 {
                } else {
                    break 'b1;
                }
                _27 = T80_Spare::v1();
                _20 = _0;
                _22 = _1;
                _24 = _2;
                _26 = _3;
                _18 = f294_try_make_room(_20, _22, _24, _26, _4, 1usize, _27);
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
        _34 = f296_open_front(_29, _31, _32, _33, _4, _5);
        return true;
    }
    _36 = _8 == 0usize;
    if _36 {
        _38 = f297_is_two_sided(_4);
        if _38 {
            _37 = T80_Spare::v2();
        } else {
            _37 = T80_Spare::v0();
        }
        _47 = _3;
        _48 = _37;
        _42 = _0;
        _44 = _1;
        _46 = _2;
        _40 = f294_try_make_room(_42, _44, _46, _47, _4, 1usize, _48);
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
    _49 = f157_slots_mut_by(_51, _52, _53, _54);
    _9 = _49.f0;
    _10 = _49.f1;
    _64 = _10.f1;
    _62 = _10.f0;
    _60 = T41_RefSlice { f0: rt::non_null_field(_62), f1: _64 };
    _64 = _9.f1;
    _62 = _9.f0;
    _59 = T41_RefSlice { f0: rt::non_null_field(_62), f1: _64 };
    _61 = f298_open(_59, _60, _5, _4);
    _6 = true;
    return _6;
}

/// `std::collections::btree_map::search::search_along<u64, usize, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<u64, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>>>`
#[inline(always)]
pub unsafe fn f242_search_along(mut _0: *mut u8, mut _1: T11_Trend, mut _2: usize, mut _3: T7_Block) -> T56_Result {
    let mut _4: T56_Result;
    let mut _5: T41_RefSlice;
    let mut _6: T41_RefSlice;
    let mut _7: *mut u8;
    let mut _9: usize;
    _6 = f231_keys(_0);
    _9 = _6.f1;
    _7 = _6.f0;
    _5 = T41_RefSlice { f0: rt::non_null_field(_7), f1: _9 };
    _4 = f299_follow(_5, _1, _2, _3);
    return _4;
}

/// `std::collections::btree_map::room::close<u64, usize>`
#[inline]
pub unsafe fn f243_close(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: *mut u8, mut _4: usize, mut _5: usize) -> () {
    let mut _6: usize;
    let mut _7: T41_RefSlice;
    let mut _8: T41_RefSlice;
    let mut _9: u16;
    let mut _10: T43_generated_5515cc7a453fbe40;
    let mut _12: *mut u8;
    let mut _13: usize;
    let mut _14: u16;
    let mut _15: bool;
    let mut _16: bool;
    let mut _17: usize;
    let mut _19: T41_RefSlice;
    let mut _20: T41_RefSlice;
    let mut _21: ();
    let mut _23: T41_RefSlice;
    let mut _24: T41_RefSlice;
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
    _10 = f157_slots_mut_by(_12, _6, _2, _13);
    _7 = _10.f0;
    _8 = _10.f1;
    _17 = rt::Int::add(_4, 1usize);
    _16 = f300_is_near_front(_5, _17);
    _15 = !_16;
    if _15 {
        _38 = _8.f1;
        _36 = _8.f0;
        _20 = T41_RefSlice { f0: rt::non_null_field(_36), f1: _38 };
        _38 = _7.f1;
        _36 = _7.f0;
        _19 = T41_RefSlice { f0: rt::non_null_field(_36), f1: _38 };
        _21 = f301_close(_19, _20, _5, _4);
        return ();
    }
    _38 = _8.f1;
    _36 = _8.f0;
    _24 = T41_RefSlice { f0: rt::non_null_field(_36), f1: _38 };
    _38 = _7.f1;
    _36 = _7.f0;
    _23 = T41_RefSlice { f0: rt::non_null_field(_36), f1: _38 };
    _25 = f302_raise(_23, _24, 0usize, 0usize, _5);
    _28 = rt::Int::add(_6, 1usize);
    _27 = _0;
    _29 = f159_move_start(_27, _6, _28);
    _30 = _1.cast::<u16>().read();
    _31 = rt::Int::add(_30, 1u16);
    _1.cast::<u16>().write(_31);
    _34 = _0;
    _35 = rt::Int::add(_6, 1usize);
    _33 = f160_shortcut(_34, _35, _2);
    _32 = rt::exact!(_33, usize, u16);
    _3.cast::<u16>().write(_32);
    return ();
}

/// `std::collections::btree_map::editing::impl-Node-K-V::remove_at<u64, usize, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>>`
pub unsafe fn f244_remove_at(mut _0: *mut u8, mut _1: T57_Position) -> T32_generated_5515cc7a453fbe40 {
    let mut _2: T32_generated_5515cc7a453fbe40;
    let mut _3: usize;
    let mut _4: T57_Position;
    let mut _5: usize;
    let mut _6: T32_generated_5515cc7a453fbe40;
    let mut _7: T69_generated_5515cc7a453fbe40;
    let mut _8: bool;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _11: T67_generated_7f443bcd057b90f4;
    let mut _12: bool;
    let mut _13: u64;
    let mut _14: T32_generated_5515cc7a453fbe40;
    let mut _15: *mut u8;
    let mut _16: T41_RefSlice;
    let mut _17: *mut u8;
    let mut _18: T41_RefSlice;
    let mut _19: *mut u8;
    let mut _20: *mut u8;
    let mut _21: ();
    let mut _22: T32_generated_5515cc7a453fbe40;
    let mut _23: bool;
    let mut _24: T67_generated_7f443bcd057b90f4;
    let mut _25: *mut u8;
    let mut _26: *mut u8;
    let mut _27: *mut u8;
    let mut _28: ();
    let mut _29: *mut u8;
    let mut _31: usize;
    _7 = f212_split(_1);
    _3 = _7.f0;
    _4 = _7.f1;
    _10 = _0;
    _9 = f71_len(_10);
    _8 = _3 <= _9;
    if _8 {
    } else {
        _11 = f278_abort();
        rt::unreachable();
    }
    _13 = _4.f0;
    _12 = _13 != 0u64;
    if _12 {
        _17 = _0.wrapping_add(const { rt::pick(12, 16) });
        _16 = f279_as_mut_slice(_17);
        _31 = _16.f1;
        _29 = _16.f0;
        _18 = T41_RefSlice { f0: rt::non_null_field(_29), f1: _31 };
        _15 = f280_checked_index_mut(_18, _3);
        _19 = _15;
        _14 = f244_remove_at(_19, _4);
        _20 = _0;
        _21 = f305_mend(_20, _3);
        _22 = _14;
        return _22;
    }
    _23 = 0usize < _3;
    if _23 {
    } else {
        _24 = f278_abort();
        rt::unreachable();
    }
    _5 = rt::Int::sub(_3, 1usize);
    _25 = _0;
    _26 = _0.wrapping_add(const { rt::pick(12, 16) });
    _6 = f306_take_own(_25, _26, _5);
    _27 = _0;
    _28 = f305_mend(_27, _5);
    _2 = _6;
    return _2;
}

/// `std::collections::btree_map::raw::lose_one<u64, usize, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>>`
#[inline]
pub unsafe fn f245_lose_one(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _2: bool;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    _3 = _0;
    _2 = f307_shrink(_3);
    _5 = _1.cast::<usize>().read();
    _4 = f186_one_fewer(_5);
    _1.cast::<usize>().write(_4);
    return ();
}

/// `alloc::alloc::LEDGER`
pub static S0_LEDGER: rt::Static<T84_Ledger> = rt::Static::new(unsafe { T84_Ledger { f0: 0u8 } });

/// `alloc::alloc::give_back`
#[inline]
pub unsafe fn f246_give_back(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> () {
    let mut _3: bool;
    let mut _4: ();
    _3 = _1 == 0usize;
    if _3 {
        return ();
    }
    _4 = f308_extern_deallocate(_0, _1, _2);
    return ();
}

/// `core::slice::impl-RefSlice-a-T::split_at<core::slot::Slot<usize>>`
/// `core::slice::impl-MutSlice-a-T::split_at_mut<core::slot::Slot<usize>>`
#[inline]
pub unsafe fn f247_split_at(mut _0: T41_RefSlice, mut _1: usize) -> T43_generated_5515cc7a453fbe40 {
    let mut _2: T43_generated_5515cc7a453fbe40;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: T41_RefSlice;
    let mut _7: T41_RefSlice;
    let mut _8: T41_RefSlice;
    let mut _9: T41_RefSlice;
    let mut _10: *mut u8;
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _14: usize;
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = f309_element(_3, _1);
    _7 = T41_RefSlice { f0: rt::non_null_field(_3), f1: _1 };
    _14 = _7.f1;
    _12 = _7.f0;
    _6 = T41_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
    _10 = _5;
    _11 = rt::Int::sub(_4, _1);
    _9 = T41_RefSlice { f0: rt::non_null_field(_10), f1: _11 };
    _14 = _9.f1;
    _12 = _9.f0;
    _8 = T41_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
    _2 = T43_generated_5515cc7a453fbe40 { f0: _6, f1: _8 };
    return _2;
}

/// `core::slice::slots::values<usize>`
#[inline]
pub unsafe fn f248_values(mut _0: T41_RefSlice) -> T41_RefSlice {
    let mut _1: T41_RefSlice;
    let mut _2: T41_RefSlice;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: T41_RefSlice;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _10: usize;
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = size_of::<T39_Slot>();
    _7 = _3;
    _6 = T41_RefSlice { f0: rt::non_null_field(_7), f1: _4 };
    _10 = _6.f1;
    _8 = _6.f0;
    _2 = T41_RefSlice { f0: rt::non_null_field(_8), f1: _10 };
    _10 = _2.f1;
    _8 = _2.f0;
    _1 = T41_RefSlice { f0: rt::non_null_field(_8), f1: _10 };
    return _1;
}

/// `std::collections::btree_map::search::is_like_number<usize>`
#[inline(always)]
pub unsafe fn f249_is_like_number() -> bool {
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
            _4 = f267_size_of();
            _1 = _4 <= 8usize;
            if _1 {
            } else {
                break 'b1;
            }
            _5 = f267_size_of();
            _6 = f310_align_of();
            _2 = _5 == _6;
            if _2 {
            } else {
                break 'b1;
            }
            _7 = f311_has_pointer();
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
pub unsafe fn f250_narrow(mut _0: T41_RefSlice, mut _1: T7_Block) -> T56_Result {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: T71_generated_5515cc7a453fbe40;
    let mut _6: usize;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: T41_RefSlice;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: usize;
    let mut _15: usize;
    let mut _16: T41_RefSlice;
    let mut _17: usize;
    let mut _18: T41_RefSlice;
    let mut _19: bool;
    let mut _20: T56_Result;
    let mut _21: bool;
    let mut _22: usize;
    let mut _23: T41_RefSlice;
    let mut _24: usize;
    let mut _25: usize;
    let mut _26: usize;
    let mut _27: usize;
    let mut _28: usize;
    let mut _29: T75_Ordering;
    let mut _30: T41_RefSlice;
    let mut _31: T56_Result;
    let mut _32: T56_Result;
    let mut _33: T56_Result;
    let mut _34: usize;
    let mut _35: *mut u8;
    let mut _37: usize;
    let mut _38: u32;
    _6 = f107_len(_0);
    _5 = T71_generated_5515cc7a453fbe40 { f0: 0usize, f1: _6 };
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
            _11 = T41_RefSlice { f0: rt::non_null_field(_35), f1: _37 };
            _13 = rt::Int::add(_4, 3usize);
            _12 = rt::Int::div(_13, 4usize);
            _10 = f312_quarter(_11, 0usize, _12, _1);
            _14 = rt::Int::sub(_4, 16usize);
            _9 = f213_min(_10, _14);
            _3 = _9;
            _37 = _0.f1;
            _35 = _0.f0;
            _16 = T41_RefSlice { f0: rt::non_null_field(_35), f1: _37 };
            _15 = f312_quarter(_16, _3, 4usize, _1);
            _3 = _15;
            _37 = _0.f1;
            _35 = _0.f0;
            _18 = T41_RefSlice { f0: rt::non_null_field(_35), f1: _37 };
            _17 = f312_quarter(_18, _3, 1usize, _1);
            _3 = _17;
            break 'b0;
        }
        _19 = _4 == 0usize;
        if _19 {
            _20 = T56_Result::v1(0usize);
            return _20;
        } else {
            'b2: {
                'l3: loop {
                    _21 = _4 > 1usize;
                    if _21 {
                        _37 = _0.f1;
                        _35 = _0.f0;
                        _23 = T41_RefSlice { f0: rt::non_null_field(_35), f1: _37 };
                        _24 = _3;
                        _26 = _3;
                        _27 = rt::Int::div(_4, 2usize);
                        _25 = rt::Int::add(_26, _27);
                        _22 = f313_pick(_23, _24, _25, _1);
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
    _30 = T41_RefSlice { f0: rt::non_null_field(_35), f1: _37 };
    _29 = f256_probe(_30, _3, _1);
    _38 = rt::Enum::variant_of(&_29);
    match _38 as u32 {
        0 => {
            _31 = T56_Result::v1(_3);
            return _31;
        }
        1 => {
            _32 = T56_Result::v0(_3);
            return _32;
        }
        2 => {
            _34 = rt::Int::add(_3, 1usize);
            _33 = T56_Result::v1(_34);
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
pub unsafe fn f251_is_like_text() -> bool {
    let mut _0: bool;
    let mut _1: bool;
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: usize;
    'b0: {
        'b1: {
            _4 = f267_size_of();
            _1 = 8usize < _4;
            if _1 {
            } else {
                break 'b1;
            }
            _5 = f267_size_of();
            _2 = _5 <= 24usize;
            if _2 {
            } else {
                break 'b1;
            }
            _3 = f311_has_pointer();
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
pub unsafe fn f253_is_spread(mut _0: usize) -> bool {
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
                    _5 = f267_size_of();
                    _3 = _5 > 8usize;
                    if _3 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _4 = f311_has_pointer();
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
pub unsafe fn f254_scan(mut _0: T41_RefSlice, mut _1: T7_Block) -> T56_Result {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: T71_generated_5515cc7a453fbe40;
    let mut _8: T74_Result;
    let mut _9: T41_RefSlice;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: T56_Result;
    let mut _13: T71_generated_5515cc7a453fbe40;
    let mut _14: T71_generated_5515cc7a453fbe40;
    let mut _15: T74_Result;
    let mut _16: T41_RefSlice;
    let mut _17: usize;
    let mut _18: T56_Result;
    let mut _19: T71_generated_5515cc7a453fbe40;
    let mut _20: *mut u8;
    let mut _21: T41_RefSlice;
    let mut _22: T74_Result;
    let mut _23: usize;
    let mut _24: T56_Result;
    let mut _25: usize;
    let mut _26: T56_Result;
    let mut _27: *mut u8;
    let mut _29: usize;
    let mut _30: u32;
    _29 = _0.f1;
    _27 = _0.f0;
    _9 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _10 = f107_len(_0);
    _8 = f258_stride(_9, 0usize, _10, 15usize, _1);
    _30 = rt::Enum::variant_of(&_8);
    match _30 as u32 {
        0 => {
            _11 = rt::field::<_, usize>(&_8, 0, const { rt::pick(4, 8) });
            _12 = T56_Result::v0(_11);
            return _12;
        }
        1 => {
            _13 = rt::field::<_, T71_generated_5515cc7a453fbe40>(&_8, 1, const { rt::pick(4, 8) });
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
    _16 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _15 = f258_stride(_16, _3, _4, 3usize, _1);
    _30 = rt::Enum::variant_of(&_15);
    match _30 as u32 {
        0 => {
            _17 = rt::field::<_, usize>(&_15, 0, const { rt::pick(4, 8) });
            _18 = T56_Result::v0(_17);
            return _18;
        }
        1 => {
            _19 = rt::field::<_, T71_generated_5515cc7a453fbe40>(&_15, 1, const { rt::pick(4, 8) });
            _14 = _19;
        }
        _ => {
            rt::unreachable();
        }
    }
    _5 = _14.f0;
    _6 = _14.f1;
    {
        let mut storage = core::mem::MaybeUninit::<T74_Result>::uninit();
        _20 = (&raw mut storage).cast::<u8>();
        _29 = _0.f1;
        _27 = _0.f0;
        _21 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _22 = f258_stride(_21, _5, _6, 0usize, _1);
        _20.cast::<T74_Result>().write(_22);
        _30 = <T74_Result as rt::Enum>::variant(_20, true);
        match _30 as u32 {
            0 => {
                _23 = _20.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                _24 = T56_Result::v0(_23);
                return _24;
            }
            1 => {
                _25 = _20.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                _26 = T56_Result::v1(_25);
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
pub unsafe fn f255_is_plain() -> bool {
    let mut _0: bool;
    let mut _1: bool;
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: bool;
    'b0: {
        'b1: {
            _3 = f267_size_of();
            _1 = _3 <= 24usize;
            if _1 {
            } else {
                break 'b1;
            }
            _4 = f311_has_pointer();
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
pub unsafe fn f256_probe(mut _0: T41_RefSlice, mut _1: usize, mut _2: T7_Block) -> T75_Ordering {
    let mut _3: T75_Ordering;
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
    _3 = f314_against(_4, _5);
    return _3;
}

/// `core::cmp::impl-Ordering::is_lt`
#[inline]
pub unsafe fn f257_is_lt(mut _0: T75_Ordering) -> bool {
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
pub unsafe fn f258_stride(mut _0: T41_RefSlice, mut _1: usize, mut _2: usize, mut _3: usize, mut _4: T7_Block) -> T74_Result {
    let mut _5: T74_Result;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: T75_Ordering;
    let mut _10: T41_RefSlice;
    let mut _11: bool;
    let mut _12: bool;
    let mut _13: bool;
    let mut _14: T74_Result;
    let mut _15: T74_Result;
    let mut _16: T71_generated_5515cc7a453fbe40;
    let mut _17: T71_generated_5515cc7a453fbe40;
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
                _10 = T41_RefSlice { f0: rt::non_null_field(_18), f1: _20 };
                _9 = f256_probe(_10, _8, _4);
                _12 = f315_is_gt(_9);
                _11 = !_12;
                if _11 {
                    _13 = f316_is_eq(_9);
                    if _13 {
                        _14 = T74_Result::v0(_8);
                        return _14;
                    }
                    _16 = T71_generated_5515cc7a453fbe40 { f0: _1, f1: _8 };
                    _15 = T74_Result::v1(_16);
                    return _15;
                }
                _1 = rt::Int::add(_8, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    _17 = T71_generated_5515cc7a453fbe40 { f0: _1, f1: _2 };
    _5 = T74_Result::v1(_17);
    return _5;
}

/// `std::collections::btree_map::search::halve<usize, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<usize, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>>>`
#[inline(always)]
pub unsafe fn f259_halve(mut _0: T41_RefSlice, mut _1: T7_Block) -> T56_Result {
    let mut _2: T56_Result;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: T71_generated_5515cc7a453fbe40;
    let mut _6: usize;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: T75_Ordering;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: T41_RefSlice;
    let mut _15: usize;
    let mut _16: bool;
    let mut _17: T56_Result;
    let mut _18: usize;
    let mut _19: bool;
    let mut _20: *mut u8;
    let mut _22: usize;
    _6 = f107_len(_0);
    _5 = T71_generated_5515cc7a453fbe40 { f0: 0usize, f1: _6 };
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
                _14 = T41_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                _15 = rt::Int::sub(_8, 1usize);
                _9 = f256_probe(_14, _15, _1);
                _16 = f316_is_eq(_9);
                if _16 {
                    _18 = rt::Int::sub(_8, 1usize);
                    _17 = T56_Result::v0(_18);
                    return _17;
                }
                _19 = f315_is_gt(_9);
                if _19 {
                    _3 = _8;
                }
                _4 = rt::Int::div(_4, 2usize);
            } else {
                break 'b0;
            }
        }
    }
    _2 = T56_Result::v1(_3);
    return _2;
}

/// `std::collections::btree_map::search::probe<usize, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<usize, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<usize, impl core::cmp::scalars::impl-Ord-for-usize>>>`
#[inline(always)]
pub unsafe fn f260_probe(mut _0: T41_RefSlice, mut _1: usize, mut _2: T55_Key) -> T75_Ordering {
    let mut _3: T75_Ordering;
    let mut _4: T55_Key;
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
    _3 = f317_against(_4, _5);
    return _3;
}

/// `std::collections::btree_map::search::search<usize, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<usize, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<usize, impl core::cmp::scalars::impl-Ord-for-usize>>>`
#[inline(always)]
pub unsafe fn f261_search(mut _0: T41_RefSlice, mut _1: usize, mut _2: T55_Key) -> T56_Result {
    let mut _3: T56_Result;
    let mut _4: bool;
    let mut _5: T56_Result;
    let mut _6: T41_RefSlice;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: bool;
    let mut _10: usize;
    let mut _11: T56_Result;
    let mut _12: T41_RefSlice;
    let mut _13: bool;
    let mut _14: bool;
    let mut _15: bool;
    let mut _16: usize;
    let mut _17: T75_Ordering;
    let mut _18: T41_RefSlice;
    let mut _19: *mut u8;
    let mut _20: T41_RefSlice;
    let mut _21: T74_Result;
    let mut _22: usize;
    let mut _23: T56_Result;
    let mut _24: usize;
    let mut _25: T56_Result;
    let mut _26: T41_RefSlice;
    let mut _27: *mut u8;
    let mut _29: usize;
    let mut _30: u32;
    _4 = f249_is_like_number();
    if _4 {
        _29 = _0.f1;
        _27 = _0.f0;
        _6 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _5 = f318_narrow(_6, _2);
        return _5;
    }
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _7 = f251_is_like_text();
                    if _7 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _10 = f107_len(_0);
                _8 = _10 >= 16usize;
                if _8 {
                } else {
                    break 'b1;
                }
                _9 = f253_is_spread(_1);
                if _9 {
                } else {
                    break 'b1;
                }
            }
            _29 = _0.f1;
            _27 = _0.f0;
            _12 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
            _11 = f319_scan(_12, _2);
            return _11;
        }
    }
    'b4: {
        'b5: {
            _13 = f255_is_plain();
            if _13 {
            } else {
                break 'b5;
            }
            _16 = f107_len(_0);
            _14 = _16 >= 16usize;
            if _14 {
            } else {
                break 'b5;
            }
            _29 = _0.f1;
            _27 = _0.f0;
            _18 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
            _17 = f260_probe(_18, 3usize, _2);
            _15 = f257_is_lt(_17);
            if _15 {
            } else {
                break 'b5;
            }
            {
                let mut storage = core::mem::MaybeUninit::<T74_Result>::uninit();
                _19 = (&raw mut storage).cast::<u8>();
                _29 = _0.f1;
                _27 = _0.f0;
                _20 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
                _21 = f320_stride(_20, 0usize, 3usize, 0usize, _2);
                _19.cast::<T74_Result>().write(_21);
                _30 = <T74_Result as rt::Enum>::variant(_19, true);
                match _30 as u32 {
                    0 => {
                        _22 = _19.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                        _23 = T56_Result::v0(_22);
                        return _23;
                    }
                    1 => {
                        _24 = _19.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                        _25 = T56_Result::v1(_24);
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
    _26 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _3 = f321_halve(_26, _2);
    return _3;
}

/// `std::collections::btree_map::node::impl-Node-K-V::split<usize, demos_follower::Place>`
pub unsafe fn f262_split(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> T76_Option {
    let mut _3: T76_Option;
    let mut _4: usize;
    let mut _5: T6_Row;
    let mut _6: T8_Vec;
    let mut _7: T46_generated_5515cc7a453fbe40;
    let mut _8: bool;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _11: T76_Option;
    let mut _13: *mut u8;
    let mut _14: usize;
    let mut _15: *mut u8;
    let mut _16: usize;
    let mut _17: T47_Option;
    let mut _18: *mut u8;
    let mut _19: T77_generated_5515cc7a453fbe40;
    let mut _20: T46_generated_5515cc7a453fbe40;
    let mut _21: T5_Node;
    _10 = _0;
    _9 = f71_len(_10);
    _8 = _9 <= _1;
    if _8 {
        _11 = T76_Option::v0();
        return _11;
    }
    _4 = rt::Int::add(_2, 1usize);
    _14 = f322_room_after(_2);
    _13 = _0;
    _5 = f323_split_off(_13, _4, _14);
    _15 = _0.wrapping_add(const { rt::pick(12, 16) });
    _16 = rt::Int::add(63usize, 2usize);
    _6 = f324_tail(_15, _4, _16);
    _18 = _0;
    _17 = f325_pop_last(_18);
    _7 = f326_unwrap_unchecked(_17);
    _20 = _7;
    _21 = T5_Node { f0: _5, f1: _6 };
    _19 = T77_generated_5515cc7a453fbe40 { f0: _20, f1: _21 };
    _3 = T76_Option::v1(_19);
    return _3;
}

/// `alloc::vec::editing::impl-Vec-T-A::insert<std::collections::btree_map::node::Node<usize, demos_follower::Place>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::editing::impl-Vec-T-A::insert<std::collections::btree_map::node::Node<u64, usize>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f263_insert(mut _0: *mut u8, mut _1: usize, mut _2: T5_Node, mut _3: T78_Location) -> () {
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: T86_RefStr;
    let mut _8: *mut u8;
    let mut _9: T41_RefSlice;
    let mut _10: T67_generated_7f443bcd057b90f4;
    let mut _11: *mut u8;
    let mut _12: ();
    let mut _15: usize;
    _6 = _0;
    _5 = f68_len(_6);
    _4 = _5 < _1;
    if _4 {
        _8 = S1_string_0.get();
        _15 = 19usize;
        _9 = T41_RefSlice { f0: rt::non_null_field(_8), f1: _15 };
        _7 = T86_RefStr { f0: _9 };
        _10 = f327_abort(_7, _3);
        rt::unreachable();
    }
    _11 = _0;
    _12 = f328_insert_at(_11, _1, _2);
    return ();
}

/// `std::collections::btree_map::position::impl-Node-K-V::child<usize, demos_follower::Place>`
/// `std::collections::btree_map::position::impl-Node-K-V::child<u64, usize>`
#[inline]
pub unsafe fn f264_child(mut _0: *mut u8, mut _1: T66_Path, mut _2: usize) -> T79_Option {
    let mut _3: T79_Option;
    let mut _4: bool;
    let mut _5: bool;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: u32;
    let mut _9: T79_Option;
    let mut _10: T70_generated_5515cc7a453fbe40;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: T66_Path;
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _7 = _0.wrapping_add(const { rt::pick(12, 16) });
                    _6 = f68_len(_7);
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
            _9 = T79_Option::v0();
            return _9;
        }
    }
    _12 = _0.wrapping_add(const { rt::pick(12, 16) });
    _11 = f70_at(_12, _2);
    _13 = f173_to_child(_1, _2);
    _10 = T70_generated_5515cc7a453fbe40 { f0: rt::non_null_field(_11), f1: _13 };
    _3 = T79_Option::v1(_10);
    return _3;
}

/// `alloc::vec::buffer::doubled`
#[inline]
pub unsafe fn f265_doubled(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize;
    let mut _3: usize;
    let mut _4: usize;
    _3 = rt::Int::mul(2usize, _0);
    _4 = f329_least_capacity(_1);
    _2 = f330_max(_3, _4);
    return _2;
}

/// `alloc::vec::buffer::grow_to<std::collections::btree_map::node::Node<usize, demos_follower::Place>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::buffer::grow_to<std::collections::btree_map::node::Node<u64, usize>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f266_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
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
        _8 = f331_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T10_Global>().read();
        _0.cast::<T10_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `core::mem::size_of<usize>`
#[inline]
pub unsafe fn f267_size_of() -> usize {
    let mut _0: usize;
    _0 = size_of::<usize>();
    return _0;
}

/// `core::mem::size_of<demos_follower::Place>`
#[inline]
pub unsafe fn f268_size_of() -> usize {
    let mut _0: usize;
    _0 = size_of::<T30_Place>();
    return _0;
}

/// `std::collections::btree_map::room::try_make_room<usize, demos_follower::Place>`
#[inline(never)]
pub unsafe fn f269_try_make_room(mut _0: *mut u8, mut _1: *mut u8, mut _2: *mut u8, mut _3: *mut u8, mut _4: usize, mut _5: usize, mut _6: T80_Spare) -> bool {
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: *mut u8;
    let mut _12: u16;
    let mut _13: bool;
    let mut _14: bool;
    let mut _15: T87_generated_2ddfb47c19085556;
    let mut _16: u16;
    let mut _17: usize;
    let mut _18: usize;
    let mut _19: *mut u8;
    let mut _20: bool;
    let mut _21: T88_generated_5515cc7a453fbe40;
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
    _8 = f332_size_of();
    'b0: {
        'b1: {
            {
                let mut storage = core::mem::MaybeUninit::<T87_generated_2ddfb47c19085556>::uninit();
                _11 = (&raw mut storage).cast::<u8>();
                _12 = _2.cast::<u16>().read();
                _15 = T87_generated_2ddfb47c19085556 { f0: _12, f1: _5, f2: _6 };
                _11.cast::<T87_generated_2ddfb47c19085556>().write(_15);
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
                _51 = <T80_Spare as rt::Enum>::variant(_11.wrapping_add(const { rt::pick(8, 16) }), true);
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
                    _18 = f333_step_for(1usize, _8);
                    _21 = f334_try_new(_18);
                    _22 = _21.f0;
                    _19.cast::<T7_Block>().write(_22);
                    _47 = true;
                    _20 = _21.f1;
                    if _20 {
                        _23 = _19.cast::<T7_Block>().read();
                        _47 = false;
                        _48 = _0;
                        _52 = f40_drop(_48);
                        _48.cast::<T7_Block>().write(_23);
                        _24 = rt::exact!(_18, usize, u16);
                        _2.cast::<u16>().write(_24);
                        _27 = _0;
                        _26 = f145_shortcut(_27, 0usize, _18);
                        _25 = rt::exact!(_26, usize, u16);
                        _3.cast::<u16>().write(_25);
                    }
                    _28 = _20;
                    if _47 {
                        _48 = _19;
                        _52 = f40_drop(_48);
                    }
                    _47 = false;
                    return _28;
                }
            }
        }
    }
    _29 = rt::Int::add(_4, _5);
    _30 = _2.cast::<u16>().read();
    _9 = f335_capacity_for(_29, _30, _8);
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
    _35 = f336_relocate(_37, _38, _39, _10, _9, _4);
    _34 = !_35;
    if _34 {
        return false;
    }
    _42 = rt::exact!(_10, usize, u16);
    _1.cast::<u16>().write(_42);
    _43 = rt::exact!(_9, usize, u16);
    _2.cast::<u16>().write(_43);
    _46 = _0;
    _45 = f145_shortcut(_46, _10, _9);
    _44 = rt::exact!(_45, usize, u16);
    _3.cast::<u16>().write(_44);
    _7 = true;
    return _7;
}

/// `std::collections::btree_map::room::opens_front<usize, demos_follower::Place>`
#[inline(always)]
pub unsafe fn f270_opens_front(mut _0: usize, mut _1: usize, mut _2: usize, mut _3: usize) -> bool {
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
    _5 = f337_is_heavy();
    if _5 {
        'b0: {
            'b1: {
                _10 = f215_wrapping_add(_2, _3);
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
        _15 = f215_wrapping_add(_1, 1usize);
        _14 = f275_is_near_front(_0, _15);
        return _14;
    }
    'b4: {
        'b5: {
            _16 = f272_is_two_sided(_1);
            if _16 {
            } else {
                break 'b5;
            }
            _20 = f215_wrapping_add(_2, _3);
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
    _4 = f275_is_near_front(_0, _1);
    return _4;
}

/// `std::collections::btree_map::room::open_front<usize, demos_follower::Place>`
#[inline(always)]
pub unsafe fn f271_open_front(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: *mut u8, mut _4: usize, mut _5: usize) -> () {
    let mut _6: T41_RefSlice;
    let mut _7: T41_RefSlice;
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
    let mut _23: T43_generated_5515cc7a453fbe40;
    let mut _25: *mut u8;
    let mut _26: usize;
    let mut _27: usize;
    let mut _28: u16;
    let mut _29: u16;
    let mut _31: T41_RefSlice;
    let mut _32: T41_RefSlice;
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
    _15 = f144_move_start(_11, _12, _14);
    _20 = _0;
    _22 = _1.cast::<u16>().read();
    _21 = _22 as usize;
    _19 = f145_shortcut(_20, _21, _2);
    _18 = rt::exact!(_19, usize, u16);
    _3.cast::<u16>().write(_18);
    _28 = _1.cast::<u16>().read();
    _26 = _28 as usize;
    _29 = _3.cast::<u16>().read();
    _27 = _29 as usize;
    _25 = _0;
    _23 = f141_slots_mut_by(_25, _26, _2, _27);
    _6 = _23.f0;
    _7 = _23.f1;
    _36 = _7.f1;
    _34 = _7.f0;
    _32 = T41_RefSlice { f0: rt::non_null_field(_34), f1: _36 };
    _36 = _6.f1;
    _34 = _6.f0;
    _31 = T41_RefSlice { f0: rt::non_null_field(_34), f1: _36 };
    _33 = f338_lower(_31, _32, 0usize, 0usize, _5);
    return ();
}

/// `std::collections::btree_map::room::is_two_sided<usize, demos_follower::Place>`
#[inline(always)]
pub unsafe fn f272_is_two_sided(mut _0: usize) -> bool {
    let mut _1: bool;
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: bool;
    let mut _6: bool;
    _2 = f337_is_heavy();
    if _2 {
        _3 = _0 > 4usize;
        return _3;
    }
    'b0: {
        'b1: {
            _6 = f224_is_light();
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
pub unsafe fn f273_open(mut _0: T41_RefSlice, mut _1: T41_RefSlice, mut _2: usize, mut _3: usize) -> () {
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: T41_RefSlice;
    let mut _11: T41_RefSlice;
    let mut _12: ();
    let mut _13: T41_RefSlice;
    let mut _14: ();
    let mut _15: bool;
    let mut _17: T41_RefSlice;
    let mut _18: T41_RefSlice;
    let mut _19: ();
    let mut _20: *mut u8;
    let mut _22: usize;
    _4 = f224_is_light();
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
            _10 = T41_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
            _9 = f107_len(_10);
            _8 = rt::Int::sub(_9, _2);
            _7 = _8 > 16usize;
            if _7 {
            } else {
                break 'b1;
            }
            _22 = _0.f1;
            _20 = _0.f0;
            _11 = T41_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
            _12 = f340_raise_chunks(_11, _2);
            _22 = _1.f1;
            _20 = _1.f0;
            _13 = T41_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
            _14 = f341_raise_chunks(_13, _2);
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
    _18 = T41_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
    _22 = _0.f1;
    _20 = _0.f0;
    _17 = T41_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
    _19 = f277_raise(_17, _18, _5, _2, _3);
    return ();
}

/// `std::collections::btree_map::search::follow<usize, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<usize, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>>>`
#[inline(always)]
pub unsafe fn f274_follow(mut _0: T41_RefSlice, mut _1: T11_Trend, mut _2: usize, mut _3: T7_Block) -> T56_Result {
    let mut _4: T56_Result;
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: u16;
    let mut _10: u16;
    let mut _11: usize;
    let mut _12: bool;
    let mut _13: u16;
    let mut _14: T75_Ordering;
    let mut _15: T41_RefSlice;
    let mut _17: bool;
    let mut _18: T56_Result;
    let mut _19: T56_Result;
    let mut _21: bool;
    let mut _22: usize;
    let mut _23: T56_Result;
    let mut _24: T41_RefSlice;
    let mut _25: *mut u8;
    let mut _27: usize;
    let mut _28: u32;
    _5 = f107_len(_0);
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
            _15 = T41_RefSlice { f0: rt::non_null_field(_25), f1: _27 };
            _14 = f256_probe(_15, _11, _3);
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
                            _18 = T56_Result::v1(0usize);
                            return _18;
                        }
                    }
                    1 => {
                        'b6: {
                            _19 = T56_Result::v0(_11);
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
                            _23 = T56_Result::v1(_5);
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
    _24 = T41_RefSlice { f0: rt::non_null_field(_25), f1: _27 };
    _4 = f210_search(_24, _2, _3);
    return _4;
}

/// `std::collections::btree_map::room::is_near_front<usize, demos_follower::Place>`
#[inline(always)]
pub unsafe fn f275_is_near_front(mut _0: usize, mut _1: usize) -> bool {
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: bool;
    _3 = f272_is_two_sided(_1);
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
pub unsafe fn f276_close(mut _0: T41_RefSlice, mut _1: T41_RefSlice, mut _2: usize, mut _3: usize) -> () {
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: bool;
    let mut _10: bool;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: T41_RefSlice;
    let mut _14: T41_RefSlice;
    let mut _15: ();
    let mut _16: T41_RefSlice;
    let mut _17: ();
    let mut _18: bool;
    let mut _20: T41_RefSlice;
    let mut _21: T41_RefSlice;
    let mut _22: ();
    let mut _23: *mut u8;
    let mut _25: usize;
    'b0: {
        'b1: {
            _6 = f224_is_light();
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
            _13 = T41_RefSlice { f0: rt::non_null_field(_23), f1: _25 };
            _12 = f107_len(_13);
            _11 = rt::Int::sub(_12, _2);
            _10 = _11 > 16usize;
            if _10 {
            } else {
                break 'b5;
            }
            _25 = _0.f1;
            _23 = _0.f0;
            _14 = T41_RefSlice { f0: rt::non_null_field(_23), f1: _25 };
            _15 = f342_lower_chunks(_14, _2);
            _25 = _1.f1;
            _23 = _1.f0;
            _16 = T41_RefSlice { f0: rt::non_null_field(_23), f1: _25 };
            _17 = f343_lower_chunks(_16, _2);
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
    _21 = T41_RefSlice { f0: rt::non_null_field(_23), f1: _25 };
    _25 = _0.f1;
    _23 = _0.f0;
    _20 = T41_RefSlice { f0: rt::non_null_field(_23), f1: _25 };
    _22 = f338_lower(_20, _21, _5, _2, _3);
    return ();
}

/// `std::collections::btree_map::shifting::raise<usize, demos_follower::Place>`
#[inline(always)]
pub unsafe fn f277_raise(mut _0: T41_RefSlice, mut _1: T41_RefSlice, mut _2: usize, mut _3: usize, mut _4: usize) -> () {
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: bool;
    let mut _12: T41_RefSlice;
    let mut _13: usize;
    let mut _14: ();
    let mut _16: T41_RefSlice;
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
                _12 = T41_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
                _14 = f344_carry(_12, _7, _13, true);
                _17 = _5;
                _21 = _1.f1;
                _19 = _1.f0;
                _16 = T41_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
                _18 = f345_carry(_16, _7, _17, true);
                _5 = rt::Int::sub(_5, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `core::process::abort`
pub unsafe fn f278_abort() -> T67_generated_7f443bcd057b90f4 {
    rt::abort();
}

/// `alloc::vec::impl-Vec-T-A-2::as_mut_slice<std::collections::btree_map::node::Node<usize, demos_follower::Place>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::impl-Vec-T-A-2::as_mut_slice<std::collections::btree_map::node::Node<u64, usize>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f279_as_mut_slice(mut _0: *mut u8) -> T41_RefSlice {
    let mut _1: T41_RefSlice;
    let mut _2: T41_RefSlice;
    let mut _3: T41_RefSlice;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _7: usize;
    _4 = _0;
    _3 = f106_deref_mut(_4);
    _7 = _3.f1;
    _5 = _3.f0;
    _2 = T41_RefSlice { f0: rt::non_null_field(_5), f1: _7 };
    _7 = _2.f1;
    _5 = _2.f0;
    _1 = T41_RefSlice { f0: rt::non_null_field(_5), f1: _7 };
    return _1;
}

/// `core::slice::checked_index_mut<std::collections::btree_map::node::Node<usize, demos_follower::Place>>`
/// `core::slice::checked_index_mut<std::collections::btree_map::node::Node<u64, usize>>`
#[inline]
pub unsafe fn f280_checked_index_mut(mut _0: T41_RefSlice, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: T41_RefSlice;
    let mut _6: T86_RefStr;
    let mut _7: *mut u8;
    let mut _8: T41_RefSlice;
    let mut _9: T67_generated_7f443bcd057b90f4;
    let mut _10: T78_Location;
    let mut _11: T41_RefSlice;
    let mut _12: *mut u8;
    let mut _14: usize;
    _14 = _0.f1;
    _12 = _0.f0;
    _5 = T41_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
    _4 = f107_len(_5);
    _3 = _1 >= _4;
    if _3 {
        _7 = S2_string_0.get();
        _14 = 19usize;
        _8 = T41_RefSlice { f0: rt::non_null_field(_7), f1: _14 };
        _6 = T86_RefStr { f0: _8 };
        _10 = T78_Location::v0();
        _9 = f327_abort(_6, _10);
        rt::unreachable();
    }
    _14 = _0.f1;
    _12 = _0.f0;
    _11 = T41_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
    _2 = f346_index_mut(_11, _1);
    return _2;
}

/// `std::collections::btree_map::node::impl-Node-K-V-2::mend<usize, demos_follower::Place, impl core::ops::impl-Drop-for-T<usize>, impl demos_follower::Place::impl-Drop>`
#[inline]
pub unsafe fn f281_mend(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: bool;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: *mut u8;
    _3 = _0;
    _2 = f347_is_sparse(_3, _1);
    if _2 {
        _5 = _0;
        _4 = f348_refill(_5, _1);
    }
    return ();
}

/// `std::collections::btree_map::node::take_own<usize, demos_follower::Place, impl core::ops::impl-Drop-for-T<usize>, impl demos_follower::Place::impl-Drop>`
pub unsafe fn f282_take_own(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> T46_generated_5515cc7a453fbe40 {
    let mut _3: T46_generated_5515cc7a453fbe40;
    let mut _4: T46_generated_5515cc7a453fbe40;
    let mut _5: bool;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: T46_generated_5515cc7a453fbe40;
    let mut _9: *mut u8;
    let mut _10: T47_Option;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    _7 = _1;
    _6 = f68_len(_7);
    _5 = _6 == 0usize;
    if _5 {
        _9 = _0;
        _8 = f349_remove_seldom(_9, _2);
        return _8;
    }
    _12 = _1;
    _11 = f70_at(_12, _2);
    _13 = _11;
    _10 = f350_pop_last(_13);
    _4 = f326_unwrap_unchecked(_10);
    _14 = _0;
    _3 = f351_replace(_14, _2, _4);
    return _3;
}

/// `std::collections::btree_map::node::impl-Node-K-V-2::shrink<usize, demos_follower::Place, impl core::ops::impl-Drop-for-T<usize>, impl demos_follower::Place::impl-Drop>`
#[inline]
pub unsafe fn f283_shrink(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: T5_Node;
    let mut _9: *mut u8;
    let mut _10: T78_Location;
    let mut _11: *mut u8;
    let mut _15: ();
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _5 = _0;
                    _4 = f71_len(_5);
                    _2 = _4 > 0usize;
                    if _2 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _7 = _0.wrapping_add(const { rt::pick(12, 16) });
                _6 = f68_len(_7);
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
    _10 = T78_Location::v0();
    _8 = f352_swap_remove(_9, 0usize, _10);
    _11 = _0;
    _15 = f78_drop(_11);
    _11.cast::<T5_Node>().write(_8);
    _1 = true;
    return _1;
}

/// `core::slice::impl-RefSlice-a-T::split_at<core::slot::Slot<u64>>`
/// `core::slice::impl-MutSlice-a-T::split_at_mut<core::slot::Slot<u64>>`
#[inline]
pub unsafe fn f284_split_at(mut _0: T41_RefSlice, mut _1: usize) -> T43_generated_5515cc7a453fbe40 {
    let mut _2: T43_generated_5515cc7a453fbe40;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: T41_RefSlice;
    let mut _7: T41_RefSlice;
    let mut _8: T41_RefSlice;
    let mut _9: T41_RefSlice;
    let mut _10: *mut u8;
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _14: usize;
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = f353_element(_3, _1);
    _7 = T41_RefSlice { f0: rt::non_null_field(_3), f1: _1 };
    _14 = _7.f1;
    _12 = _7.f0;
    _6 = T41_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
    _10 = _5;
    _11 = rt::Int::sub(_4, _1);
    _9 = T41_RefSlice { f0: rt::non_null_field(_10), f1: _11 };
    _14 = _9.f1;
    _12 = _9.f0;
    _8 = T41_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
    _2 = T43_generated_5515cc7a453fbe40 { f0: _6, f1: _8 };
    return _2;
}

/// `core::slice::slots::values<u64>`
#[inline]
pub unsafe fn f285_values(mut _0: T41_RefSlice) -> T41_RefSlice {
    let mut _1: T41_RefSlice;
    let mut _2: T41_RefSlice;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: T41_RefSlice;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _10: usize;
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = size_of::<T48_Slot>();
    _7 = _3;
    _6 = T41_RefSlice { f0: rt::non_null_field(_7), f1: _4 };
    _10 = _6.f1;
    _8 = _6.f0;
    _2 = T41_RefSlice { f0: rt::non_null_field(_8), f1: _10 };
    _10 = _2.f1;
    _8 = _2.f0;
    _1 = T41_RefSlice { f0: rt::non_null_field(_8), f1: _10 };
    return _1;
}

/// `std::collections::btree_map::search::probe<u64, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<u64, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<u64, impl core::cmp::scalars::impl-Ord-for-u64>>>`
#[inline(always)]
pub unsafe fn f287_probe(mut _0: T41_RefSlice, mut _1: usize, mut _2: T55_Key) -> T75_Ordering {
    let mut _3: T75_Ordering;
    let mut _4: T55_Key;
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
    _3 = f354_against(_4, _5);
    return _3;
}

/// `std::collections::btree_map::search::search<u64, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<u64, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<u64, impl core::cmp::scalars::impl-Ord-for-u64>>>`
#[inline(always)]
pub unsafe fn f288_search(mut _0: T41_RefSlice, mut _1: usize, mut _2: T55_Key) -> T56_Result {
    let mut _3: T56_Result;
    let mut _4: bool;
    let mut _5: T56_Result;
    let mut _6: T41_RefSlice;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: bool;
    let mut _10: usize;
    let mut _11: T56_Result;
    let mut _12: T41_RefSlice;
    let mut _13: bool;
    let mut _14: bool;
    let mut _15: bool;
    let mut _16: usize;
    let mut _17: T75_Ordering;
    let mut _18: T41_RefSlice;
    let mut _19: *mut u8;
    let mut _20: T41_RefSlice;
    let mut _21: T74_Result;
    let mut _22: usize;
    let mut _23: T56_Result;
    let mut _24: usize;
    let mut _25: T56_Result;
    let mut _26: T41_RefSlice;
    let mut _27: *mut u8;
    let mut _29: usize;
    let mut _30: u32;
    _4 = f355_is_like_number();
    if _4 {
        _29 = _0.f1;
        _27 = _0.f0;
        _6 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _5 = f356_narrow(_6, _2);
        return _5;
    }
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _7 = f357_is_like_text();
                    if _7 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _10 = f107_len(_0);
                _8 = _10 >= 16usize;
                if _8 {
                } else {
                    break 'b1;
                }
                _9 = f358_is_spread(_1);
                if _9 {
                } else {
                    break 'b1;
                }
            }
            _29 = _0.f1;
            _27 = _0.f0;
            _12 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
            _11 = f359_scan(_12, _2);
            return _11;
        }
    }
    'b4: {
        'b5: {
            _13 = f360_is_plain();
            if _13 {
            } else {
                break 'b5;
            }
            _16 = f107_len(_0);
            _14 = _16 >= 16usize;
            if _14 {
            } else {
                break 'b5;
            }
            _29 = _0.f1;
            _27 = _0.f0;
            _18 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
            _17 = f287_probe(_18, 3usize, _2);
            _15 = f257_is_lt(_17);
            if _15 {
            } else {
                break 'b5;
            }
            {
                let mut storage = core::mem::MaybeUninit::<T74_Result>::uninit();
                _19 = (&raw mut storage).cast::<u8>();
                _29 = _0.f1;
                _27 = _0.f0;
                _20 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
                _21 = f361_stride(_20, 0usize, 3usize, 0usize, _2);
                _19.cast::<T74_Result>().write(_21);
                _30 = <T74_Result as rt::Enum>::variant(_19, true);
                match _30 as u32 {
                    0 => {
                        _22 = _19.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                        _23 = T56_Result::v0(_22);
                        return _23;
                    }
                    1 => {
                        _24 = _19.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                        _25 = T56_Result::v1(_24);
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
    _26 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _3 = f362_halve(_26, _2);
    return _3;
}

/// `std::collections::btree_map::node::impl-Node-K-V::split<u64, usize>`
pub unsafe fn f289_split(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> T82_Option {
    let mut _3: T82_Option;
    let mut _4: usize;
    let mut _5: T6_Row;
    let mut _6: T8_Vec;
    let mut _7: T32_generated_5515cc7a453fbe40;
    let mut _8: bool;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _11: T82_Option;
    let mut _13: *mut u8;
    let mut _14: usize;
    let mut _15: *mut u8;
    let mut _16: usize;
    let mut _17: T33_Option;
    let mut _18: *mut u8;
    let mut _19: T83_generated_5515cc7a453fbe40;
    let mut _20: T32_generated_5515cc7a453fbe40;
    let mut _21: T5_Node;
    _10 = _0;
    _9 = f71_len(_10);
    _8 = _9 <= _1;
    if _8 {
        _11 = T82_Option::v0();
        return _11;
    }
    _4 = rt::Int::add(_2, 1usize);
    _14 = f322_room_after(_2);
    _13 = _0;
    _5 = f363_split_off(_13, _4, _14);
    _15 = _0.wrapping_add(const { rt::pick(12, 16) });
    _16 = rt::Int::add(63usize, 2usize);
    _6 = f324_tail(_15, _4, _16);
    _18 = _0;
    _17 = f365_pop_last(_18);
    _7 = f366_unwrap_unchecked(_17);
    _20 = _7;
    _21 = T5_Node { f0: _5, f1: _6 };
    _19 = T83_generated_5515cc7a453fbe40 { f0: _20, f1: _21 };
    _3 = T82_Option::v1(_19);
    return _3;
}

/// `core::mem::size_of<u64>`
#[inline]
pub unsafe fn f293_size_of() -> usize {
    let mut _0: usize;
    _0 = size_of::<u64>();
    return _0;
}

/// `std::collections::btree_map::room::try_make_room<u64, usize>`
#[inline(never)]
pub unsafe fn f294_try_make_room(mut _0: *mut u8, mut _1: *mut u8, mut _2: *mut u8, mut _3: *mut u8, mut _4: usize, mut _5: usize, mut _6: T80_Spare) -> bool {
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: *mut u8;
    let mut _12: u16;
    let mut _13: bool;
    let mut _14: bool;
    let mut _15: T87_generated_2ddfb47c19085556;
    let mut _16: u16;
    let mut _17: usize;
    let mut _18: usize;
    let mut _19: *mut u8;
    let mut _20: bool;
    let mut _21: T88_generated_5515cc7a453fbe40;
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
    _8 = f368_size_of();
    'b0: {
        'b1: {
            {
                let mut storage = core::mem::MaybeUninit::<T87_generated_2ddfb47c19085556>::uninit();
                _11 = (&raw mut storage).cast::<u8>();
                _12 = _2.cast::<u16>().read();
                _15 = T87_generated_2ddfb47c19085556 { f0: _12, f1: _5, f2: _6 };
                _11.cast::<T87_generated_2ddfb47c19085556>().write(_15);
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
                _51 = <T80_Spare as rt::Enum>::variant(_11.wrapping_add(const { rt::pick(8, 16) }), true);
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
                    _18 = f333_step_for(1usize, _8);
                    _21 = f369_try_new(_18);
                    _22 = _21.f0;
                    _19.cast::<T7_Block>().write(_22);
                    _47 = true;
                    _20 = _21.f1;
                    if _20 {
                        _23 = _19.cast::<T7_Block>().read();
                        _47 = false;
                        _48 = _0;
                        _52 = f40_drop(_48);
                        _48.cast::<T7_Block>().write(_23);
                        _24 = rt::exact!(_18, usize, u16);
                        _2.cast::<u16>().write(_24);
                        _27 = _0;
                        _26 = f160_shortcut(_27, 0usize, _18);
                        _25 = rt::exact!(_26, usize, u16);
                        _3.cast::<u16>().write(_25);
                    }
                    _28 = _20;
                    if _47 {
                        _48 = _19;
                        _52 = f40_drop(_48);
                    }
                    _47 = false;
                    return _28;
                }
            }
        }
    }
    _29 = rt::Int::add(_4, _5);
    _30 = _2.cast::<u16>().read();
    _9 = f335_capacity_for(_29, _30, _8);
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
    _35 = f370_relocate(_37, _38, _39, _10, _9, _4);
    _34 = !_35;
    if _34 {
        return false;
    }
    _42 = rt::exact!(_10, usize, u16);
    _1.cast::<u16>().write(_42);
    _43 = rt::exact!(_9, usize, u16);
    _2.cast::<u16>().write(_43);
    _46 = _0;
    _45 = f160_shortcut(_46, _10, _9);
    _44 = rt::exact!(_45, usize, u16);
    _3.cast::<u16>().write(_44);
    _7 = true;
    return _7;
}

/// `std::collections::btree_map::room::opens_front<u64, usize>`
#[inline(always)]
pub unsafe fn f295_opens_front(mut _0: usize, mut _1: usize, mut _2: usize, mut _3: usize) -> bool {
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
    _5 = f371_is_heavy();
    if _5 {
        'b0: {
            'b1: {
                _10 = f215_wrapping_add(_2, _3);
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
        _15 = f215_wrapping_add(_1, 1usize);
        _14 = f300_is_near_front(_0, _15);
        return _14;
    }
    'b4: {
        'b5: {
            _16 = f297_is_two_sided(_1);
            if _16 {
            } else {
                break 'b5;
            }
            _20 = f215_wrapping_add(_2, _3);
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
    _4 = f300_is_near_front(_0, _1);
    return _4;
}

/// `std::collections::btree_map::room::open_front<u64, usize>`
#[inline(always)]
pub unsafe fn f296_open_front(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: *mut u8, mut _4: usize, mut _5: usize) -> () {
    let mut _6: T41_RefSlice;
    let mut _7: T41_RefSlice;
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
    let mut _23: T43_generated_5515cc7a453fbe40;
    let mut _25: *mut u8;
    let mut _26: usize;
    let mut _27: usize;
    let mut _28: u16;
    let mut _29: u16;
    let mut _31: T41_RefSlice;
    let mut _32: T41_RefSlice;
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
    _15 = f159_move_start(_11, _12, _14);
    _20 = _0;
    _22 = _1.cast::<u16>().read();
    _21 = _22 as usize;
    _19 = f160_shortcut(_20, _21, _2);
    _18 = rt::exact!(_19, usize, u16);
    _3.cast::<u16>().write(_18);
    _28 = _1.cast::<u16>().read();
    _26 = _28 as usize;
    _29 = _3.cast::<u16>().read();
    _27 = _29 as usize;
    _25 = _0;
    _23 = f157_slots_mut_by(_25, _26, _2, _27);
    _6 = _23.f0;
    _7 = _23.f1;
    _36 = _7.f1;
    _34 = _7.f0;
    _32 = T41_RefSlice { f0: rt::non_null_field(_34), f1: _36 };
    _36 = _6.f1;
    _34 = _6.f0;
    _31 = T41_RefSlice { f0: rt::non_null_field(_34), f1: _36 };
    _33 = f372_lower(_31, _32, 0usize, 0usize, _5);
    return ();
}

/// `std::collections::btree_map::room::is_two_sided<u64, usize>`
#[inline(always)]
pub unsafe fn f297_is_two_sided(mut _0: usize) -> bool {
    let mut _1: bool;
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: bool;
    let mut _6: bool;
    _2 = f371_is_heavy();
    if _2 {
        _3 = _0 > 4usize;
        return _3;
    }
    'b0: {
        'b1: {
            _6 = f239_is_light();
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
pub unsafe fn f298_open(mut _0: T41_RefSlice, mut _1: T41_RefSlice, mut _2: usize, mut _3: usize) -> () {
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: T41_RefSlice;
    let mut _11: T41_RefSlice;
    let mut _12: ();
    let mut _13: T41_RefSlice;
    let mut _14: ();
    let mut _15: bool;
    let mut _17: T41_RefSlice;
    let mut _18: T41_RefSlice;
    let mut _19: ();
    let mut _20: *mut u8;
    let mut _22: usize;
    _4 = f239_is_light();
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
            _10 = T41_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
            _9 = f107_len(_10);
            _8 = rt::Int::sub(_9, _2);
            _7 = _8 > 16usize;
            if _7 {
            } else {
                break 'b1;
            }
            _22 = _0.f1;
            _20 = _0.f0;
            _11 = T41_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
            _12 = f374_raise_chunks(_11, _2);
            _22 = _1.f1;
            _20 = _1.f0;
            _13 = T41_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
            _14 = f340_raise_chunks(_13, _2);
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
    _18 = T41_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
    _22 = _0.f1;
    _20 = _0.f0;
    _17 = T41_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
    _19 = f302_raise(_17, _18, _5, _2, _3);
    return ();
}

/// `std::collections::btree_map::search::follow<u64, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<u64, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>>>`
#[inline(always)]
pub unsafe fn f299_follow(mut _0: T41_RefSlice, mut _1: T11_Trend, mut _2: usize, mut _3: T7_Block) -> T56_Result {
    let mut _4: T56_Result;
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: u16;
    let mut _10: u16;
    let mut _11: usize;
    let mut _12: bool;
    let mut _13: u16;
    let mut _14: T75_Ordering;
    let mut _15: T41_RefSlice;
    let mut _17: bool;
    let mut _18: T56_Result;
    let mut _19: T56_Result;
    let mut _21: bool;
    let mut _22: usize;
    let mut _23: T56_Result;
    let mut _24: T41_RefSlice;
    let mut _25: *mut u8;
    let mut _27: usize;
    let mut _28: u32;
    _5 = f107_len(_0);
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
            _15 = T41_RefSlice { f0: rt::non_null_field(_25), f1: _27 };
            _14 = f375_probe(_15, _11, _3);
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
                            _18 = T56_Result::v1(0usize);
                            return _18;
                        }
                    }
                    1 => {
                        'b6: {
                            _19 = T56_Result::v0(_11);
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
                            _23 = T56_Result::v1(_5);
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
    _24 = T41_RefSlice { f0: rt::non_null_field(_25), f1: _27 };
    _4 = f376_search(_24, _2, _3);
    return _4;
}

/// `std::collections::btree_map::room::is_near_front<u64, usize>`
#[inline(always)]
pub unsafe fn f300_is_near_front(mut _0: usize, mut _1: usize) -> bool {
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: bool;
    _3 = f297_is_two_sided(_1);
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
pub unsafe fn f301_close(mut _0: T41_RefSlice, mut _1: T41_RefSlice, mut _2: usize, mut _3: usize) -> () {
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: bool;
    let mut _10: bool;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: T41_RefSlice;
    let mut _14: T41_RefSlice;
    let mut _15: ();
    let mut _16: T41_RefSlice;
    let mut _17: ();
    let mut _18: bool;
    let mut _20: T41_RefSlice;
    let mut _21: T41_RefSlice;
    let mut _22: ();
    let mut _23: *mut u8;
    let mut _25: usize;
    'b0: {
        'b1: {
            _6 = f239_is_light();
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
            _13 = T41_RefSlice { f0: rt::non_null_field(_23), f1: _25 };
            _12 = f107_len(_13);
            _11 = rt::Int::sub(_12, _2);
            _10 = _11 > 16usize;
            if _10 {
            } else {
                break 'b5;
            }
            _25 = _0.f1;
            _23 = _0.f0;
            _14 = T41_RefSlice { f0: rt::non_null_field(_23), f1: _25 };
            _15 = f377_lower_chunks(_14, _2);
            _25 = _1.f1;
            _23 = _1.f0;
            _16 = T41_RefSlice { f0: rt::non_null_field(_23), f1: _25 };
            _17 = f342_lower_chunks(_16, _2);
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
    _21 = T41_RefSlice { f0: rt::non_null_field(_23), f1: _25 };
    _25 = _0.f1;
    _23 = _0.f0;
    _20 = T41_RefSlice { f0: rt::non_null_field(_23), f1: _25 };
    _22 = f372_lower(_20, _21, _5, _2, _3);
    return ();
}

/// `std::collections::btree_map::shifting::raise<u64, usize>`
#[inline(always)]
pub unsafe fn f302_raise(mut _0: T41_RefSlice, mut _1: T41_RefSlice, mut _2: usize, mut _3: usize, mut _4: usize) -> () {
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: bool;
    let mut _12: T41_RefSlice;
    let mut _13: usize;
    let mut _14: ();
    let mut _16: T41_RefSlice;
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
                _12 = T41_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
                _14 = f378_carry(_12, _7, _13, true);
                _17 = _5;
                _21 = _1.f1;
                _19 = _1.f0;
                _16 = T41_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
                _18 = f344_carry(_16, _7, _17, true);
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
pub unsafe fn f305_mend(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: bool;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: *mut u8;
    _3 = _0;
    _2 = f347_is_sparse(_3, _1);
    if _2 {
        _5 = _0;
        _4 = f381_refill(_5, _1);
    }
    return ();
}

/// `std::collections::btree_map::node::take_own<u64, usize, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>>`
pub unsafe fn f306_take_own(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> T32_generated_5515cc7a453fbe40 {
    let mut _3: T32_generated_5515cc7a453fbe40;
    let mut _4: T32_generated_5515cc7a453fbe40;
    let mut _5: bool;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: T32_generated_5515cc7a453fbe40;
    let mut _9: *mut u8;
    let mut _10: T33_Option;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    _7 = _1;
    _6 = f68_len(_7);
    _5 = _6 == 0usize;
    if _5 {
        _9 = _0;
        _8 = f382_remove_seldom(_9, _2);
        return _8;
    }
    _12 = _1;
    _11 = f70_at(_12, _2);
    _13 = _11;
    _10 = f383_pop_last(_13);
    _4 = f366_unwrap_unchecked(_10);
    _14 = _0;
    _3 = f384_replace(_14, _2, _4);
    return _3;
}

/// `std::collections::btree_map::node::impl-Node-K-V-2::shrink<u64, usize, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>>`
#[inline]
pub unsafe fn f307_shrink(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: T5_Node;
    let mut _9: *mut u8;
    let mut _10: T78_Location;
    let mut _11: *mut u8;
    let mut _15: ();
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _5 = _0;
                    _4 = f71_len(_5);
                    _2 = _4 > 0usize;
                    if _2 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _7 = _0.wrapping_add(const { rt::pick(12, 16) });
                _6 = f68_len(_7);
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
    _10 = T78_Location::v0();
    _8 = f352_swap_remove(_9, 0usize, _10);
    _11 = _0;
    _15 = f81_drop(_11);
    _11.cast::<T5_Node>().write(_8);
    _1 = true;
    return _1;
}

/// `global::extern-deallocate`
#[inline(always)]
pub unsafe fn f308_extern_deallocate(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> () {
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: ();
    _4 = S3_HEAP.get();
    _3 = _4;
    _5 = f386_deallocate(_3, _0, _1, _2);
    return ();
}

/// `core::slice::element<core::slot::Slot<usize>>`
#[inline]
pub unsafe fn f309_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: *mut u8;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T39_Slot>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _8 = _3.with_addr(_4);
    _2 = _8;
    return _2;
}

#[cfg(target_pointer_width = "32")]
pub use self::f267_size_of as f310_align_of;
#[cfg(target_pointer_width = "64")]
/// `core::mem::align_of<usize>`
#[inline]
pub unsafe fn f310_align_of() -> usize {
    let mut _0: usize;
    _0 = align_of::<usize>();
    return _0;
}

/// `std::collections::btree_map::search::has_pointer<usize>`
#[inline(always)]
pub unsafe fn f311_has_pointer() -> bool {
    let mut _0: bool;
    let mut _1: bool;
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    'b0: {
        'b1: {
            _3 = f387_size_of();
            _4 = f267_size_of();
            _1 = _3 == _4;
            if _1 {
            } else {
                break 'b1;
            }
            _5 = f388_size_of();
            _6 = f267_size_of();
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
pub unsafe fn f312_quarter(mut _0: T41_RefSlice, mut _1: usize, mut _2: usize, mut _3: T7_Block) -> usize {
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: T41_RefSlice;
    let mut _8: usize;
    let mut _9: T41_RefSlice;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: T41_RefSlice;
    let mut _13: usize;
    let mut _14: usize;
    let mut _15: *mut u8;
    let mut _17: usize;
    _17 = _0.f1;
    _15 = _0.f0;
    _7 = T41_RefSlice { f0: rt::non_null_field(_15), f1: _17 };
    _8 = rt::Int::add(_1, _2);
    _5 = f313_pick(_7, _1, _8, _3);
    _17 = _0.f1;
    _15 = _0.f0;
    _9 = T41_RefSlice { f0: rt::non_null_field(_15), f1: _17 };
    _11 = rt::Int::mul(2usize, _2);
    _10 = rt::Int::add(_1, _11);
    _6 = f313_pick(_9, _5, _10, _3);
    _17 = _0.f1;
    _15 = _0.f0;
    _12 = T41_RefSlice { f0: rt::non_null_field(_15), f1: _17 };
    _14 = rt::Int::mul(3usize, _2);
    _13 = rt::Int::add(_1, _14);
    _4 = f313_pick(_12, _6, _13, _3);
    return _4;
}

/// `std::collections::btree_map::search::pick<usize, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<usize, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>>>`
#[inline(always)]
pub unsafe fn f313_pick(mut _0: T41_RefSlice, mut _1: usize, mut _2: usize, mut _3: T7_Block) -> usize {
    let mut _4: usize;
    let mut _5: bool;
    let mut _6: T75_Ordering;
    let mut _7: T41_RefSlice;
    let mut _8: *mut u8;
    let mut _10: usize;
    _10 = _0.f1;
    _8 = _0.f0;
    _7 = T41_RefSlice { f0: rt::non_null_field(_8), f1: _10 };
    _6 = f256_probe(_7, _2, _3);
    _5 = f257_is_lt(_6);
    if _5 {
        _4 = _1;
    } else {
        _4 = _2;
    }
    return _4;
}

/// `std::collections::ord_key::impl-Sought-K-for-Query-Q::against<usize, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>>`
#[inline(always)]
pub unsafe fn f314_against(mut _0: T7_Block, mut _1: *mut u8) -> T75_Ordering {
    let mut _2: T75_Ordering;
    let mut _3: *mut u8;
    _3 = _0.f0;
    _2 = f389_against(_3, _1);
    return _2;
}

/// `core::cmp::impl-Ordering::is_gt`
#[inline]
pub unsafe fn f315_is_gt(mut _0: T75_Ordering) -> bool {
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
pub unsafe fn f316_is_eq(mut _0: T75_Ordering) -> bool {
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
pub unsafe fn f317_against(mut _0: T55_Key, mut _1: *mut u8) -> T75_Ordering {
    let mut _2: T75_Ordering;
    let mut _3: T10_Global;
    let mut _4: *mut u8;
    _3 = _0.f1;
    _4 = _0.f0;
    _2 = f390_compare(_3, _4, _1);
    return _2;
}

/// `std::collections::btree_map::search::narrow<usize, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<usize, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<usize, impl core::cmp::scalars::impl-Ord-for-usize>>>`
#[inline(always)]
pub unsafe fn f318_narrow(mut _0: T41_RefSlice, mut _1: T55_Key) -> T56_Result {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: T71_generated_5515cc7a453fbe40;
    let mut _6: usize;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: T41_RefSlice;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: usize;
    let mut _15: usize;
    let mut _16: T41_RefSlice;
    let mut _17: usize;
    let mut _18: T41_RefSlice;
    let mut _19: bool;
    let mut _20: T56_Result;
    let mut _21: bool;
    let mut _22: usize;
    let mut _23: T41_RefSlice;
    let mut _24: usize;
    let mut _25: usize;
    let mut _26: usize;
    let mut _27: usize;
    let mut _28: usize;
    let mut _29: T75_Ordering;
    let mut _30: T41_RefSlice;
    let mut _31: T56_Result;
    let mut _32: T56_Result;
    let mut _33: T56_Result;
    let mut _34: usize;
    let mut _35: *mut u8;
    let mut _37: usize;
    let mut _38: u32;
    _6 = f107_len(_0);
    _5 = T71_generated_5515cc7a453fbe40 { f0: 0usize, f1: _6 };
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
            _11 = T41_RefSlice { f0: rt::non_null_field(_35), f1: _37 };
            _13 = rt::Int::add(_4, 3usize);
            _12 = rt::Int::div(_13, 4usize);
            _10 = f391_quarter(_11, 0usize, _12, _1);
            _14 = rt::Int::sub(_4, 16usize);
            _9 = f213_min(_10, _14);
            _3 = _9;
            _37 = _0.f1;
            _35 = _0.f0;
            _16 = T41_RefSlice { f0: rt::non_null_field(_35), f1: _37 };
            _15 = f391_quarter(_16, _3, 4usize, _1);
            _3 = _15;
            _37 = _0.f1;
            _35 = _0.f0;
            _18 = T41_RefSlice { f0: rt::non_null_field(_35), f1: _37 };
            _17 = f391_quarter(_18, _3, 1usize, _1);
            _3 = _17;
            break 'b0;
        }
        _19 = _4 == 0usize;
        if _19 {
            _20 = T56_Result::v1(0usize);
            return _20;
        } else {
            'b2: {
                'l3: loop {
                    _21 = _4 > 1usize;
                    if _21 {
                        _37 = _0.f1;
                        _35 = _0.f0;
                        _23 = T41_RefSlice { f0: rt::non_null_field(_35), f1: _37 };
                        _24 = _3;
                        _26 = _3;
                        _27 = rt::Int::div(_4, 2usize);
                        _25 = rt::Int::add(_26, _27);
                        _22 = f392_pick(_23, _24, _25, _1);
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
    _30 = T41_RefSlice { f0: rt::non_null_field(_35), f1: _37 };
    _29 = f260_probe(_30, _3, _1);
    _38 = rt::Enum::variant_of(&_29);
    match _38 as u32 {
        0 => {
            _31 = T56_Result::v1(_3);
            return _31;
        }
        1 => {
            _32 = T56_Result::v0(_3);
            return _32;
        }
        2 => {
            _34 = rt::Int::add(_3, 1usize);
            _33 = T56_Result::v1(_34);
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
pub unsafe fn f319_scan(mut _0: T41_RefSlice, mut _1: T55_Key) -> T56_Result {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: T71_generated_5515cc7a453fbe40;
    let mut _8: T74_Result;
    let mut _9: T41_RefSlice;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: T56_Result;
    let mut _13: T71_generated_5515cc7a453fbe40;
    let mut _14: T71_generated_5515cc7a453fbe40;
    let mut _15: T74_Result;
    let mut _16: T41_RefSlice;
    let mut _17: usize;
    let mut _18: T56_Result;
    let mut _19: T71_generated_5515cc7a453fbe40;
    let mut _20: *mut u8;
    let mut _21: T41_RefSlice;
    let mut _22: T74_Result;
    let mut _23: usize;
    let mut _24: T56_Result;
    let mut _25: usize;
    let mut _26: T56_Result;
    let mut _27: *mut u8;
    let mut _29: usize;
    let mut _30: u32;
    _29 = _0.f1;
    _27 = _0.f0;
    _9 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _10 = f107_len(_0);
    _8 = f320_stride(_9, 0usize, _10, 15usize, _1);
    _30 = rt::Enum::variant_of(&_8);
    match _30 as u32 {
        0 => {
            _11 = rt::field::<_, usize>(&_8, 0, const { rt::pick(4, 8) });
            _12 = T56_Result::v0(_11);
            return _12;
        }
        1 => {
            _13 = rt::field::<_, T71_generated_5515cc7a453fbe40>(&_8, 1, const { rt::pick(4, 8) });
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
    _16 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _15 = f320_stride(_16, _3, _4, 3usize, _1);
    _30 = rt::Enum::variant_of(&_15);
    match _30 as u32 {
        0 => {
            _17 = rt::field::<_, usize>(&_15, 0, const { rt::pick(4, 8) });
            _18 = T56_Result::v0(_17);
            return _18;
        }
        1 => {
            _19 = rt::field::<_, T71_generated_5515cc7a453fbe40>(&_15, 1, const { rt::pick(4, 8) });
            _14 = _19;
        }
        _ => {
            rt::unreachable();
        }
    }
    _5 = _14.f0;
    _6 = _14.f1;
    {
        let mut storage = core::mem::MaybeUninit::<T74_Result>::uninit();
        _20 = (&raw mut storage).cast::<u8>();
        _29 = _0.f1;
        _27 = _0.f0;
        _21 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _22 = f320_stride(_21, _5, _6, 0usize, _1);
        _20.cast::<T74_Result>().write(_22);
        _30 = <T74_Result as rt::Enum>::variant(_20, true);
        match _30 as u32 {
            0 => {
                _23 = _20.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                _24 = T56_Result::v0(_23);
                return _24;
            }
            1 => {
                _25 = _20.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                _26 = T56_Result::v1(_25);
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
pub unsafe fn f320_stride(mut _0: T41_RefSlice, mut _1: usize, mut _2: usize, mut _3: usize, mut _4: T55_Key) -> T74_Result {
    let mut _5: T74_Result;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: T75_Ordering;
    let mut _10: T41_RefSlice;
    let mut _11: bool;
    let mut _12: bool;
    let mut _13: bool;
    let mut _14: T74_Result;
    let mut _15: T74_Result;
    let mut _16: T71_generated_5515cc7a453fbe40;
    let mut _17: T71_generated_5515cc7a453fbe40;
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
                _10 = T41_RefSlice { f0: rt::non_null_field(_18), f1: _20 };
                _9 = f260_probe(_10, _8, _4);
                _12 = f315_is_gt(_9);
                _11 = !_12;
                if _11 {
                    _13 = f316_is_eq(_9);
                    if _13 {
                        _14 = T74_Result::v0(_8);
                        return _14;
                    }
                    _16 = T71_generated_5515cc7a453fbe40 { f0: _1, f1: _8 };
                    _15 = T74_Result::v1(_16);
                    return _15;
                }
                _1 = rt::Int::add(_8, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    _17 = T71_generated_5515cc7a453fbe40 { f0: _1, f1: _2 };
    _5 = T74_Result::v1(_17);
    return _5;
}

/// `std::collections::btree_map::search::halve<usize, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<usize, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<usize, impl core::cmp::scalars::impl-Ord-for-usize>>>`
#[inline(always)]
pub unsafe fn f321_halve(mut _0: T41_RefSlice, mut _1: T55_Key) -> T56_Result {
    let mut _2: T56_Result;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: T71_generated_5515cc7a453fbe40;
    let mut _6: usize;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: T75_Ordering;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: T41_RefSlice;
    let mut _15: usize;
    let mut _16: bool;
    let mut _17: T56_Result;
    let mut _18: usize;
    let mut _19: bool;
    let mut _20: *mut u8;
    let mut _22: usize;
    _6 = f107_len(_0);
    _5 = T71_generated_5515cc7a453fbe40 { f0: 0usize, f1: _6 };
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
                _14 = T41_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                _15 = rt::Int::sub(_8, 1usize);
                _9 = f260_probe(_14, _15, _1);
                _16 = f316_is_eq(_9);
                if _16 {
                    _18 = rt::Int::sub(_8, 1usize);
                    _17 = T56_Result::v0(_18);
                    return _17;
                }
                _19 = f315_is_gt(_9);
                if _19 {
                    _3 = _8;
                }
                _4 = rt::Int::div(_4, 2usize);
            } else {
                break 'b0;
            }
        }
    }
    _2 = T56_Result::v1(_3);
    return _2;
}

/// `std::collections::btree_map::node::room_after`
#[inline]
pub unsafe fn f322_room_after(mut _0: usize) -> usize {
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
pub unsafe fn f323_split_off(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> T6_Row {
    let mut _3: T6_Row;
    let mut _4: *mut u8;
    let mut _5: T6_Row;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: ();
    {
        let mut storage = core::mem::MaybeUninit::<T6_Row>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _5 = f393_with_capacity(_2);
        _4.cast::<T6_Row>().write(_5);
        _8 = _4;
        _7 = _0;
        _9 = f394_move_tail(_7, _1, _8);
        _3 = _4.cast::<T6_Row>().read();
    }
    return _3;
}

/// `std::collections::btree_map::node::tail<std::collections::btree_map::node::Node<usize, demos_follower::Place>>`
/// `std::collections::btree_map::node::tail<std::collections::btree_map::node::Node<u64, usize>>`
pub unsafe fn f324_tail(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> T8_Vec {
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
        _6 = f68_len(_7);
        _5 = _6 <= _1;
        if _5 {
            _8 = f57_new();
            return _8;
        }
        _9 = f395_with_capacity(_2);
        _4.cast::<T8_Vec>().write(_9);
        _12 = _4;
        _11 = _0;
        _13 = f396_move_tail(_11, _1, _12);
        _3 = _4.cast::<T8_Vec>().read();
    }
    return _3;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::pop_last<usize, demos_follower::Place>`
#[inline]
pub unsafe fn f325_pop_last(mut _0: *mut u8) -> T47_Option {
    let mut _1: T47_Option;
    let mut _2: usize;
    let mut _3: T41_RefSlice;
    let mut _4: T41_RefSlice;
    let mut _5: bool;
    let mut _6: u16;
    let mut _7: T47_Option;
    let mut _8: u16;
    let mut _9: u16;
    let mut _10: u16;
    let mut _11: T43_generated_5515cc7a453fbe40;
    let mut _13: *mut u8;
    let mut _14: usize;
    let mut _15: usize;
    let mut _16: usize;
    let mut _17: u16;
    let mut _18: u16;
    let mut _19: u16;
    let mut _20: T46_generated_5515cc7a453fbe40;
    let mut _21: usize;
    let mut _22: usize;
    let mut _23: *mut u8;
    let mut _24: T30_Place;
    let mut _25: usize;
    let mut _26: *mut u8;
    let mut _27: *mut u8;
    let mut _29: usize;
    let mut _33: *mut u8;
    _6 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
    _5 = _6 == 0u16;
    if _5 {
        _7 = T47_Option::v0();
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
    _11 = f141_slots_mut_by(_13, _14, _15, _16);
    _3 = _11.f0;
    _4 = _11.f1;
    _22 = _2;
    _29 = _3.f1;
    _27 = _3.f0;
    _29 = rt::Int::sub(_29, _22);
    _29 = rt::Int::sub(_29, 1usize);
    _33 = _27.cast::<T39_Slot>().wrapping_add(_22).cast::<u8>();
    _23 = _33;
    _21 = f142_take(_23);
    _25 = _2;
    _29 = _4.f1;
    _27 = _4.f0;
    _29 = rt::Int::sub(_29, _25);
    _29 = rt::Int::sub(_29, 1usize);
    _33 = _27.cast::<T40_Slot>().wrapping_add(_25).cast::<u8>();
    _26 = _33;
    _24 = f143_take(_26);
    _20 = T46_generated_5515cc7a453fbe40 { f0: _21, f1: _24 };
    _1 = T47_Option::v1(_20);
    return _1;
}

/// `core::option::unchecked::impl-Option-T::unwrap_unchecked<generated_5515cc7a453fbe40<usize, demos_follower::Place>>`
#[inline]
pub unsafe fn f326_unwrap_unchecked(mut _0: T47_Option) -> T46_generated_5515cc7a453fbe40 {
    let mut _1: T46_generated_5515cc7a453fbe40;
    let mut _2: T46_generated_5515cc7a453fbe40;
    let mut _3: T67_generated_7f443bcd057b90f4;
    let mut _7: u32;
    _7 = rt::Enum::variant_of(&_0);
    match _7 as u32 {
        1 => {
            _2 = rt::field::<_, T46_generated_5515cc7a453fbe40>(&_0, 1, 0);
            _1 = _2;
        }
        0 => {
            _3 = f397_unreachable_unchecked();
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
pub unsafe fn f327_abort(mut _0: T86_RefStr, mut _1: T78_Location) -> T67_generated_7f443bcd057b90f4 {
    let mut _2: T67_generated_7f443bcd057b90f4;
    let mut _3: T86_RefStr;
    let mut _4: T41_RefSlice;
    let mut _5: T41_RefSlice;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T78_Location;
    let mut _11: T90_LocationText;
    let mut _12: *mut u8;
    let mut _14: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T90_LocationText>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T78_Location>::uninit();
            _9 = (&raw mut storage).cast::<u8>();
            _3 = _0;
            _10 = f398_aborting_caller(_1);
            _9.cast::<T78_Location>().write(_10);
            _8 = _9;
            _11 = f399_text(_8);
            _7.cast::<T90_LocationText>().write(_11);
            _6 = _7;
            _5 = f400_as_bytes(_6);
            _14 = _5.f1;
            _12 = _5.f0;
            _4 = T41_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _2 = f401_abort_at(_3, _4);
        }
    }
    return _2;
}

/// `alloc::vec::shifting::impl-Vec-T-A::insert_at<std::collections::btree_map::node::Node<usize, demos_follower::Place>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::shifting::impl-Vec-T-A::insert_at<std::collections::btree_map::node::Node<u64, usize>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f328_insert_at(mut _0: *mut u8, mut _1: usize, mut _2: T5_Node) -> () {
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
    _8 = f402_make_room(_3, _7, 1usize);
    _5 = _3.wrapping_add(const { rt::pick(8, 16) }).cast::<usize>().read();
    _9 = rt::non_null(_3.cast::<*mut u8>().read());
    _6 = f98_slot(_9, _1);
    _10 = _6;
    _12 = rt::non_null(_3.cast::<*mut u8>().read());
    _13 = rt::Int::add(_1, 1usize);
    _11 = f98_slot(_12, _13);
    _14 = rt::Int::sub(_5, _1);
    _15 = f403_copy(_10, _11, _14);
    _6.cast::<T5_Node>().write(_2);
    _16 = ();
    _17 = rt::Int::add(_5, 1usize);
    _3.wrapping_add(const { rt::pick(8, 16) }).cast::<usize>().write(_17);
    return ();
}

/// `alloc::vec::buffer::least_capacity`
#[inline]
pub unsafe fn f329_least_capacity(mut _0: usize) -> usize {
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
pub unsafe fn f330_max(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize;
    _2 = Ord::max(_0, _1);
    return _2;
}

/// `alloc::vec::buffer::resize_or_abort<alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline(never)]
pub unsafe fn f331_resize_or_abort(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize, mut _4: usize, mut _5: usize) -> *mut u8 {
    let mut _6: *mut u8;
    let mut _7: T91_Result;
    let mut _8: *mut u8;
    let mut _9: T67_generated_7f443bcd057b90f4;
    let mut _13: u32;
    _7 = f404_resize(_0, _1, _2, _3, _4, _5);
    _13 = rt::Enum::variant_of(&_7);
    match _13 as u32 {
        0 => {
            _8 = rt::field::<_, *mut u8>(&_7, 0, const { rt::pick(4, 8) });
            _6 = _8;
        }
        1 => {
            _9 = f181_out_of_memory();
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
pub unsafe fn f332_size_of() -> usize {
    let mut _0: usize;
    _0 = size_of::<T46_generated_5515cc7a453fbe40>();
    return _0;
}

/// `std::collections::btree_map::room::step_for`
#[inline]
pub unsafe fn f333_step_for(mut _0: usize, mut _1: usize) -> usize {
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
            _2 = f405_rounded(_0, 16usize);
            break 'b0;
        }
    }
    return _2;
}

/// `std::collections::btree_map::block::impl-Block-K-V::try_new<usize, demos_follower::Place>`
#[inline]
pub unsafe fn f334_try_new(mut _0: usize) -> T88_generated_5515cc7a453fbe40 {
    let mut _1: T88_generated_5515cc7a453fbe40;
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
    let mut _12: T88_generated_5515cc7a453fbe40;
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
    let mut _23: T88_generated_5515cc7a453fbe40;
    let mut _24: T7_Block;
    let mut _25: T7_Block;
    _5 = size_of::<T39_Slot>();
    _6 = size_of::<T40_Slot>();
    _9 = size_of::<usize>();
    _10 = size_of::<T30_Place>();
    _11 = align_of::<T30_Place>();
    _8 = f406_is_possible(_0, _9, _10, _11);
    _7 = !_8;
    if _7 {
        _13 = f82_empty();
        _12 = T88_generated_5515cc7a453fbe40 { f0: _13, f1: false };
        return _12;
    }
    _14 = size_of::<usize>();
    _15 = size_of::<T30_Place>();
    _16 = align_of::<T30_Place>();
    _2 = f205_block_size(_0, _14, _15, _16);
    _18 = align_of::<usize>();
    _19 = align_of::<T30_Place>();
    _17 = f99_alignment(_18, _19);
    _3 = f407_try_allocate_bytes(_2, _17);
    _22 = _3;
    _21 = _22.addr();
    _20 = _21 == 0usize;
    if _20 {
        _24 = f82_empty();
        _23 = T88_generated_5515cc7a453fbe40 { f0: _24, f1: false };
        return _23;
    }
    _4 = _3;
    _25 = T7_Block { f0: rt::non_null_field(_4) };
    _1 = T88_generated_5515cc7a453fbe40 { f0: _25, f1: true };
    return _1;
}

/// `std::collections::btree_map::room::capacity_for`
#[inline]
pub unsafe fn f335_capacity_for(mut _0: usize, mut _1: u16, mut _2: usize) -> usize {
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
    _3 = f333_step_for(_0, _2);
    return _3;
}

/// `std::collections::btree_map::room::relocate<usize, demos_follower::Place>`
#[inline(always)]
pub unsafe fn f336_relocate(mut _0: *mut u8, mut _1: usize, mut _2: usize, mut _3: usize, mut _4: usize, mut _5: usize) -> bool {
    let mut _6: bool;
    let mut _7: *mut u8;
    let mut _8: bool;
    let mut _9: *mut u8;
    let mut _10: bool;
    let mut _11: *mut u8;
    let mut _12: ();
    let mut _13: bool;
    let mut _14: usize;
    let mut _15: T88_generated_5515cc7a453fbe40;
    let mut _16: T7_Block;
    let mut _17: bool;
    let mut _18: *mut u8;
    let mut _19: T7_Block;
    let mut _20: T7_Block;
    let mut _21: *mut u8;
    let mut _22: ();
    let mut _23: bool;
    let mut _24: T41_RefSlice;
    let mut _25: T41_RefSlice;
    let mut _26: T41_RefSlice;
    let mut _27: T41_RefSlice;
    let mut _28: T43_generated_5515cc7a453fbe40;
    let mut _29: *mut u8;
    let mut _30: T43_generated_5515cc7a453fbe40;
    let mut _31: *mut u8;
    let mut _33: T41_RefSlice;
    let mut _34: T41_RefSlice;
    let mut _35: ();
    let mut _37: T41_RefSlice;
    let mut _38: T41_RefSlice;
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
                _12 = f408_slide(_11, _1, _3, _2, _5);
                return true;
            }
            _14 = 65535u16 as usize;
            _13 = _4 > _14;
            if _13 {
                return false;
            }
            _15 = f334_try_new(_4);
            _16 = _15.f0;
            _7.cast::<T7_Block>().write(_16);
            _8 = _15.f1;
            _17 = !_8;
            if _17 {
                _42 = _7;
                _46 = f40_drop(_42);
                return false;
            }
            _18 = _0;
            _19 = _7.cast::<T7_Block>().read();
            _20 = f148_replace(_18, _19);
            _9.cast::<T7_Block>().write(_20);
            _21 = _0;
            _22 = f144_move_start(_21, 0usize, _3);
            _23 = _5 > 0usize;
            if _23 {
                _29 = _9;
                _28 = f149_slots_mut(_29, _1, _2);
                _24 = _28.f0;
                _25 = _28.f1;
                _31 = _0;
                _30 = f149_slots_mut(_31, _3, _4);
                _26 = _30.f0;
                _27 = _30.f1;
                _44 = _26.f1;
                _42 = _26.f0;
                _34 = T41_RefSlice { f0: rt::non_null_field(_42), f1: _44 };
                _44 = _24.f1;
                _42 = _24.f0;
                _33 = T41_RefSlice { f0: rt::non_null_field(_42), f1: _44 };
                _35 = f409_transfer(_33, 0usize, _34, 0usize, _5);
                _44 = _27.f1;
                _42 = _27.f0;
                _38 = T41_RefSlice { f0: rt::non_null_field(_42), f1: _44 };
                _44 = _25.f1;
                _42 = _25.f0;
                _37 = T41_RefSlice { f0: rt::non_null_field(_42), f1: _44 };
                _39 = f410_transfer(_37, 0usize, _38, 0usize, _5);
            }
            _41 = _9.cast::<T7_Block>().read();
            _40 = f152_free(_41, _1, _2);
            _6 = true;
        }
    }
    return _6;
}

/// `std::collections::btree_map::room::is_heavy<usize, demos_follower::Place>`
#[inline(always)]
pub unsafe fn f337_is_heavy() -> bool {
    let mut _0: bool;
    let mut _1: usize;
    _1 = f332_size_of();
    _0 = _1 > 128usize;
    return _0;
}

/// `std::collections::btree_map::shifting::lower<usize, demos_follower::Place>`
#[inline(always)]
pub unsafe fn f338_lower(mut _0: T41_RefSlice, mut _1: T41_RefSlice, mut _2: usize, mut _3: usize, mut _4: usize) -> () {
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: bool;
    let mut _12: T41_RefSlice;
    let mut _13: usize;
    let mut _14: ();
    let mut _16: T41_RefSlice;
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
                _12 = T41_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
                _14 = f344_carry(_12, _7, _13, false);
                _17 = _5;
                _21 = _1.f1;
                _19 = _1.f0;
                _16 = T41_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
                _18 = f345_carry(_16, _7, _17, false);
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
pub unsafe fn f340_raise_chunks(mut _0: T41_RefSlice, mut _1: usize) -> () {
    let mut _2: usize;
    let mut _3: [T39_Slot; 16];
    let mut _4: T41_RefSlice;
    let mut _5: T41_RefSlice;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: [T39_Slot; 16];
    let mut _10: T41_RefSlice;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: bool;
    let mut _15: T41_RefSlice;
    let mut _16: ();
    let mut _18: T41_RefSlice;
    let mut _19: usize;
    let mut _20: [T39_Slot; 16];
    let mut _21: ();
    let mut _22: *mut u8;
    let mut _24: usize;
    _24 = _0.f1;
    _22 = _0.f0;
    _4 = T41_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _2 = f107_len(_4);
    _24 = _0.f1;
    _22 = _0.f0;
    _5 = T41_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _3 = f411_take(_5, _1);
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
                _10 = T41_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
                _8 = f411_take(_10, _11);
                _24 = _0.f1;
                _22 = _0.f0;
                _15 = T41_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
                _16 = f412_put(_15, _2, _8);
            } else {
                break 'b0;
            }
        }
    }
    _19 = rt::Int::add(_1, 1usize);
    _20 = _3;
    _24 = _0.f1;
    _22 = _0.f0;
    _18 = T41_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _21 = f412_put(_18, _19, _20);
    return ();
}

/// `std::collections::btree_map::shifting::raise_chunks<demos_follower::Place>`
#[inline(never)]
pub unsafe fn f341_raise_chunks(mut _0: T41_RefSlice, mut _1: usize) -> () {
    let mut _2: usize;
    let mut _3: [T40_Slot; 16];
    let mut _4: T41_RefSlice;
    let mut _5: T41_RefSlice;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: [T40_Slot; 16];
    let mut _10: T41_RefSlice;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: bool;
    let mut _15: T41_RefSlice;
    let mut _16: ();
    let mut _18: T41_RefSlice;
    let mut _19: usize;
    let mut _20: [T40_Slot; 16];
    let mut _21: ();
    let mut _22: *mut u8;
    let mut _24: usize;
    _24 = _0.f1;
    _22 = _0.f0;
    _4 = T41_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _2 = f107_len(_4);
    _24 = _0.f1;
    _22 = _0.f0;
    _5 = T41_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _3 = f414_take(_5, _1);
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
                _10 = T41_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
                _8 = f414_take(_10, _11);
                _24 = _0.f1;
                _22 = _0.f0;
                _15 = T41_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
                _16 = f415_put(_15, _2, _8);
            } else {
                break 'b0;
            }
        }
    }
    _19 = rt::Int::add(_1, 1usize);
    _20 = _3;
    _24 = _0.f1;
    _22 = _0.f0;
    _18 = T41_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _21 = f415_put(_18, _19, _20);
    return ();
}

/// `std::collections::btree_map::shifting::lower_chunks<usize>`
#[inline(never)]
pub unsafe fn f342_lower_chunks(mut _0: T41_RefSlice, mut _1: usize) -> () {
    let mut _2: usize;
    let mut _3: [T39_Slot; 16];
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: T41_RefSlice;
    let mut _8: T41_RefSlice;
    let mut _9: usize;
    let mut _10: bool;
    let mut _11: [T39_Slot; 16];
    let mut _13: T41_RefSlice;
    let mut _14: usize;
    let mut _15: usize;
    let mut _16: usize;
    let mut _17: bool;
    let mut _18: T41_RefSlice;
    let mut _19: ();
    let mut _20: T41_RefSlice;
    let mut _21: ();
    let mut _22: *mut u8;
    let mut _24: usize;
    _24 = _0.f1;
    _22 = _0.f0;
    _6 = T41_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _5 = f107_len(_6);
    _2 = rt::Int::sub(_5, 1usize);
    _9 = rt::Int::add(_1, 1usize);
    _24 = _0.f1;
    _22 = _0.f0;
    _8 = T41_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _3 = f411_take(_8, _9);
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
                _13 = T41_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
                _11 = f411_take(_13, _14);
                _24 = _0.f1;
                _22 = _0.f0;
                _18 = T41_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
                _19 = f412_put(_18, _4, _11);
                _4 = rt::Int::add(_4, 16usize);
            } else {
                break 'b0;
            }
        }
    }
    _24 = _0.f1;
    _22 = _0.f0;
    _20 = T41_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _21 = f412_put(_20, _1, _3);
    return ();
}

/// `std::collections::btree_map::shifting::lower_chunks<demos_follower::Place>`
#[inline(never)]
pub unsafe fn f343_lower_chunks(mut _0: T41_RefSlice, mut _1: usize) -> () {
    let mut _2: usize;
    let mut _3: [T40_Slot; 16];
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: T41_RefSlice;
    let mut _8: T41_RefSlice;
    let mut _9: usize;
    let mut _10: bool;
    let mut _11: [T40_Slot; 16];
    let mut _13: T41_RefSlice;
    let mut _14: usize;
    let mut _15: usize;
    let mut _16: usize;
    let mut _17: bool;
    let mut _18: T41_RefSlice;
    let mut _19: ();
    let mut _20: T41_RefSlice;
    let mut _21: ();
    let mut _22: *mut u8;
    let mut _24: usize;
    _24 = _0.f1;
    _22 = _0.f0;
    _6 = T41_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _5 = f107_len(_6);
    _2 = rt::Int::sub(_5, 1usize);
    _9 = rt::Int::add(_1, 1usize);
    _24 = _0.f1;
    _22 = _0.f0;
    _8 = T41_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _3 = f414_take(_8, _9);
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
                _13 = T41_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
                _11 = f414_take(_13, _14);
                _24 = _0.f1;
                _22 = _0.f0;
                _18 = T41_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
                _19 = f415_put(_18, _4, _11);
                _4 = rt::Int::add(_4, 16usize);
            } else {
                break 'b0;
            }
        }
    }
    _24 = _0.f1;
    _22 = _0.f0;
    _20 = T41_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _21 = f415_put(_20, _1, _3);
    return ();
}

/// `std::collections::btree_map::shifting::carry<usize>`
#[inline(always)]
pub unsafe fn f344_carry(mut _0: T41_RefSlice, mut _1: usize, mut _2: usize, mut _3: bool) -> () {
    let mut _4: T41_RefSlice;
    let mut _5: T41_RefSlice;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: [T39_Slot; 1];
    let mut _9: T41_RefSlice;
    let mut _10: T41_RefSlice;
    let mut _11: ();
    let mut _12: bool;
    let mut _13: T41_RefSlice;
    let mut _14: T41_RefSlice;
    let mut _15: T43_generated_5515cc7a453fbe40;
    let mut _16: T41_RefSlice;
    let mut _18: T41_RefSlice;
    let mut _19: T41_RefSlice;
    let mut _20: ();
    let mut _21: T43_generated_5515cc7a453fbe40;
    let mut _22: T41_RefSlice;
    let mut _24: T41_RefSlice;
    let mut _25: T41_RefSlice;
    let mut _26: ();
    let mut _27: *mut u8;
    let mut _29: usize;
    _7 = f267_size_of();
    _6 = _7 <= 64usize;
    if _6 {
        _29 = _0.f1;
        _27 = _0.f0;
        _9 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _8 = f416_take(_9, _1);
        _29 = _0.f1;
        _27 = _0.f0;
        _10 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _11 = f417_put(_10, _2, _8);
        return ();
    }
    _12 = _1 == _2;
    if _12 {
        return ();
    }
    if _3 {
        _29 = _0.f1;
        _27 = _0.f0;
        _16 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _15 = f247_split_at(_16, _2);
        _13 = _15.f0;
        _14 = _15.f1;
        _29 = _14.f1;
        _27 = _14.f0;
        _19 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _29 = _13.f1;
        _27 = _13.f0;
        _18 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _20 = f419_carry_across(_18, _1, _19, 0usize);
        return ();
    }
    _29 = _0.f1;
    _27 = _0.f0;
    _22 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _21 = f247_split_at(_22, _1);
    _4 = _21.f0;
    _5 = _21.f1;
    _29 = _4.f1;
    _27 = _4.f0;
    _25 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _29 = _5.f1;
    _27 = _5.f0;
    _24 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _26 = f419_carry_across(_24, 0usize, _25, _2);
    return ();
}

/// `std::collections::btree_map::shifting::carry<demos_follower::Place>`
#[inline(always)]
pub unsafe fn f345_carry(mut _0: T41_RefSlice, mut _1: usize, mut _2: usize, mut _3: bool) -> () {
    let mut _4: T41_RefSlice;
    let mut _5: T41_RefSlice;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: [T40_Slot; 1];
    let mut _9: T41_RefSlice;
    let mut _10: T41_RefSlice;
    let mut _11: ();
    let mut _12: bool;
    let mut _13: T41_RefSlice;
    let mut _14: T41_RefSlice;
    let mut _15: T43_generated_5515cc7a453fbe40;
    let mut _16: T41_RefSlice;
    let mut _18: T41_RefSlice;
    let mut _19: T41_RefSlice;
    let mut _20: ();
    let mut _21: T43_generated_5515cc7a453fbe40;
    let mut _22: T41_RefSlice;
    let mut _24: T41_RefSlice;
    let mut _25: T41_RefSlice;
    let mut _26: ();
    let mut _27: *mut u8;
    let mut _29: usize;
    _7 = f268_size_of();
    _6 = _7 <= 64usize;
    if _6 {
        _29 = _0.f1;
        _27 = _0.f0;
        _9 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _8 = f420_take(_9, _1);
        _29 = _0.f1;
        _27 = _0.f0;
        _10 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _11 = f421_put(_10, _2, _8);
        return ();
    }
    _12 = _1 == _2;
    if _12 {
        return ();
    }
    if _3 {
        _29 = _0.f1;
        _27 = _0.f0;
        _16 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _15 = f422_split_at_mut(_16, _2);
        _13 = _15.f0;
        _14 = _15.f1;
        _29 = _14.f1;
        _27 = _14.f0;
        _19 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _29 = _13.f1;
        _27 = _13.f0;
        _18 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _20 = f423_carry_across(_18, _1, _19, 0usize);
        return ();
    }
    _29 = _0.f1;
    _27 = _0.f0;
    _22 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _21 = f422_split_at_mut(_22, _1);
    _4 = _21.f0;
    _5 = _21.f1;
    _29 = _4.f1;
    _27 = _4.f0;
    _25 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _29 = _5.f1;
    _27 = _5.f0;
    _24 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _26 = f423_carry_across(_24, 0usize, _25, _2);
    return ();
}

/// `core::slice::checked_index_mut::string-0`
pub static S2_string_0: rt::Static<[u8; 19]> = rt::Static::new(unsafe { *b"index out of bounds" });

/// `core::slice::impl-MutSlice-a-T-3::index_mut<std::collections::btree_map::node::Node<usize, demos_follower::Place>>`
/// `core::slice::impl-MutSlice-a-T-3::index_mut<std::collections::btree_map::node::Node<u64, usize>>`
#[inline]
pub unsafe fn f346_index_mut(mut _0: T41_RefSlice, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    _3 = _0.f0;
    _4 = f424_element(_3, _1);
    _2 = _4;
    return _2;
}

/// `std::collections::btree_map::node::impl-Node-K-V-2::is_sparse<usize, demos_follower::Place, impl core::ops::impl-Drop-for-T<usize>, impl demos_follower::Place::impl-Drop>`
/// `std::collections::btree_map::node::impl-Node-K-V-2::is_sparse<u64, usize, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>>`
#[inline]
pub unsafe fn f347_is_sparse(mut _0: *mut u8, mut _1: usize) -> bool {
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
            _5 = f68_len(_6);
            _3 = _1 < _5;
            if _3 {
            } else {
                break 'b1;
            }
            _10 = _0.wrapping_add(const { rt::pick(12, 16) });
            _9 = f70_at(_10, _1);
            _8 = _9;
            _7 = f71_len(_8);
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
pub unsafe fn f348_refill(mut _0: *mut u8, mut _1: usize) -> usize {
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
    _3 = f218_split_child(_6, _7, _9, 32usize);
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
    _12 = f425_merge_children(_11, _4);
    _2 = _4;
    return _2;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::remove_seldom<usize, demos_follower::Place>`
#[inline(never)]
pub unsafe fn f349_remove_seldom(mut _0: *mut u8, mut _1: usize) -> T46_generated_5515cc7a453fbe40 {
    let mut _2: T46_generated_5515cc7a453fbe40;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = f187_remove(_3, _1);
    return _2;
}

/// `std::collections::btree_map::node::impl-Node-K-V-2::pop_last<usize, demos_follower::Place, impl core::ops::impl-Drop-for-T<usize>, impl demos_follower::Place::impl-Drop>`
pub unsafe fn f350_pop_last(mut _0: *mut u8) -> T47_Option {
    let mut _1: T47_Option;
    let mut _2: usize;
    let mut _3: T46_generated_5515cc7a453fbe40;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: T47_Option;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T47_Option;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: T46_generated_5515cc7a453fbe40;
    let mut _15: T47_Option;
    let mut _16: bool;
    let mut _17: *mut u8;
    let mut _18: ();
    let mut _22: u32;
    _6 = _0.wrapping_add(const { rt::pick(12, 16) });
    _5 = f68_len(_6);
    _4 = _5 == 0usize;
    if _4 {
        _8 = _0;
        _7 = f325_pop_last(_8);
        return _7;
    }
    _9 = _0;
    _2 = f71_len(_9);
    _12 = _0.wrapping_add(const { rt::pick(12, 16) });
    _11 = f70_at(_12, _2);
    _13 = _11;
    _10 = f350_pop_last(_13);
    _22 = rt::Enum::variant_of(&_10);
    match _22 as u32 {
        1 => {
            _14 = rt::field::<_, T46_generated_5515cc7a453fbe40>(&_10, 1, 0);
            _3 = _14;
        }
        0 => {
            _15 = T47_Option::v0();
            return _15;
        }
        _ => {
            rt::unreachable();
        }
    }
    _16 = _2 > 0usize;
    if _16 {
        _17 = _0;
        _18 = f281_mend(_17, _2);
    }
    _1 = T47_Option::v1(_3);
    return _1;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::replace<usize, demos_follower::Place>`
#[inline]
pub unsafe fn f351_replace(mut _0: *mut u8, mut _1: usize, mut _2: T46_generated_5515cc7a453fbe40) -> T46_generated_5515cc7a453fbe40 {
    let mut _3: T46_generated_5515cc7a453fbe40;
    let mut _4: usize;
    let mut _5: T30_Place;
    let mut _6: T41_RefSlice;
    let mut _7: T41_RefSlice;
    let mut _8: T43_generated_5515cc7a453fbe40;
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
    let mut _21: T30_Place;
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
    _8 = f141_slots_mut_by(_10, _11, _12, _13);
    _6 = _8.f0;
    _7 = _8.f1;
    _19 = _1;
    _27 = _6.f1;
    _25 = _6.f0;
    _27 = rt::Int::sub(_27, _19);
    _27 = rt::Int::sub(_27, 1usize);
    _31 = _25.cast::<T39_Slot>().wrapping_add(_19).cast::<u8>();
    _20 = _31;
    _18 = f73_get(_20);
    _17 = f132_replace(_18, _4);
    _23 = _1;
    _27 = _7.f1;
    _25 = _7.f0;
    _27 = rt::Int::sub(_27, _23);
    _27 = rt::Int::sub(_27, 1usize);
    _31 = _25.cast::<T40_Slot>().wrapping_add(_23).cast::<u8>();
    _24 = _31;
    _22 = f73_get(_24);
    _21 = f124_replace(_22, _5);
    _3 = T46_generated_5515cc7a453fbe40 { f0: _17, f1: _21 };
    return _3;
}

/// `alloc::vec::editing::impl-Vec-T-A::swap_remove<std::collections::btree_map::node::Node<usize, demos_follower::Place>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::editing::impl-Vec-T-A::swap_remove<std::collections::btree_map::node::Node<u64, usize>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f352_swap_remove(mut _0: *mut u8, mut _1: usize, mut _2: T78_Location) -> T5_Node {
    let mut _3: T5_Node;
    let mut _4: usize;
    let mut _5: T5_Node;
    let mut _6: *mut u8;
    let mut _7: bool;
    let mut _8: T86_RefStr;
    let mut _9: *mut u8;
    let mut _10: T41_RefSlice;
    let mut _11: T67_generated_7f443bcd057b90f4;
    let mut _12: *mut u8;
    let mut _13: bool;
    let mut _14: usize;
    let mut _15: T5_Node;
    let mut _16: *mut u8;
    let mut _19: usize;
    _6 = _0;
    _4 = f68_len(_6);
    _7 = _4 <= _1;
    if _7 {
        _9 = S4_string_0.get();
        _19 = 19usize;
        _10 = T41_RefSlice { f0: rt::non_null_field(_9), f1: _19 };
        _8 = T86_RefStr { f0: _10 };
        _11 = f327_abort(_8, _2);
        rt::unreachable();
    }
    _12 = _0;
    _5 = f426_remove_last(_12);
    _14 = rt::Int::sub(_4, 1usize);
    _13 = _1 == _14;
    if _13 {
        _15 = _5;
        return _15;
    }
    _16 = _0;
    _3 = f427_replace(_16, _1, _5);
    return _3;
}

/// `core::slice::element<core::slot::Slot<u64>>`
#[inline]
pub unsafe fn f353_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: *mut u8;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T48_Slot>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _8 = _3.with_addr(_4);
    _2 = _8;
    return _2;
}

/// `std::collections::ord_key::impl-Sought-K-for-Key-K-O::against<u64, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<u64, impl core::cmp::scalars::impl-Ord-for-u64>>`
#[inline(always)]
pub unsafe fn f354_against(mut _0: T55_Key, mut _1: *mut u8) -> T75_Ordering {
    let mut _2: T75_Ordering;
    let mut _3: T10_Global;
    let mut _4: *mut u8;
    _3 = _0.f1;
    _4 = _0.f0;
    _2 = f428_compare(_3, _4, _1);
    return _2;
}

/// `std::collections::btree_map::search::is_like_number<u64>`
#[inline(always)]
pub unsafe fn f355_is_like_number() -> bool {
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
            _4 = f293_size_of();
            _1 = _4 <= 8usize;
            if _1 {
            } else {
                break 'b1;
            }
            _5 = f293_size_of();
            _6 = f429_align_of();
            _2 = _5 == _6;
            if _2 {
            } else {
                break 'b1;
            }
            _7 = f430_has_pointer();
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
pub unsafe fn f356_narrow(mut _0: T41_RefSlice, mut _1: T55_Key) -> T56_Result {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: T71_generated_5515cc7a453fbe40;
    let mut _6: usize;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: T41_RefSlice;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: usize;
    let mut _15: usize;
    let mut _16: T41_RefSlice;
    let mut _17: usize;
    let mut _18: T41_RefSlice;
    let mut _19: bool;
    let mut _20: T56_Result;
    let mut _21: bool;
    let mut _22: usize;
    let mut _23: T41_RefSlice;
    let mut _24: usize;
    let mut _25: usize;
    let mut _26: usize;
    let mut _27: usize;
    let mut _28: usize;
    let mut _29: T75_Ordering;
    let mut _30: T41_RefSlice;
    let mut _31: T56_Result;
    let mut _32: T56_Result;
    let mut _33: T56_Result;
    let mut _34: usize;
    let mut _35: *mut u8;
    let mut _37: usize;
    let mut _38: u32;
    _6 = f107_len(_0);
    _5 = T71_generated_5515cc7a453fbe40 { f0: 0usize, f1: _6 };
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
            _11 = T41_RefSlice { f0: rt::non_null_field(_35), f1: _37 };
            _13 = rt::Int::add(_4, 3usize);
            _12 = rt::Int::div(_13, 4usize);
            _10 = f431_quarter(_11, 0usize, _12, _1);
            _14 = rt::Int::sub(_4, 16usize);
            _9 = f213_min(_10, _14);
            _3 = _9;
            _37 = _0.f1;
            _35 = _0.f0;
            _16 = T41_RefSlice { f0: rt::non_null_field(_35), f1: _37 };
            _15 = f431_quarter(_16, _3, 4usize, _1);
            _3 = _15;
            _37 = _0.f1;
            _35 = _0.f0;
            _18 = T41_RefSlice { f0: rt::non_null_field(_35), f1: _37 };
            _17 = f431_quarter(_18, _3, 1usize, _1);
            _3 = _17;
            break 'b0;
        }
        _19 = _4 == 0usize;
        if _19 {
            _20 = T56_Result::v1(0usize);
            return _20;
        } else {
            'b2: {
                'l3: loop {
                    _21 = _4 > 1usize;
                    if _21 {
                        _37 = _0.f1;
                        _35 = _0.f0;
                        _23 = T41_RefSlice { f0: rt::non_null_field(_35), f1: _37 };
                        _24 = _3;
                        _26 = _3;
                        _27 = rt::Int::div(_4, 2usize);
                        _25 = rt::Int::add(_26, _27);
                        _22 = f432_pick(_23, _24, _25, _1);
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
    _30 = T41_RefSlice { f0: rt::non_null_field(_35), f1: _37 };
    _29 = f287_probe(_30, _3, _1);
    _38 = rt::Enum::variant_of(&_29);
    match _38 as u32 {
        0 => {
            _31 = T56_Result::v1(_3);
            return _31;
        }
        1 => {
            _32 = T56_Result::v0(_3);
            return _32;
        }
        2 => {
            _34 = rt::Int::add(_3, 1usize);
            _33 = T56_Result::v1(_34);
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
pub unsafe fn f357_is_like_text() -> bool {
    let mut _0: bool;
    let mut _1: bool;
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: usize;
    'b0: {
        'b1: {
            _4 = f293_size_of();
            _1 = 8usize < _4;
            if _1 {
            } else {
                break 'b1;
            }
            _5 = f293_size_of();
            _2 = _5 <= 24usize;
            if _2 {
            } else {
                break 'b1;
            }
            _3 = f430_has_pointer();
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
pub unsafe fn f358_is_spread(mut _0: usize) -> bool {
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
                    _5 = f293_size_of();
                    _3 = _5 > 8usize;
                    if _3 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _4 = f430_has_pointer();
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
pub unsafe fn f359_scan(mut _0: T41_RefSlice, mut _1: T55_Key) -> T56_Result {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: T71_generated_5515cc7a453fbe40;
    let mut _8: T74_Result;
    let mut _9: T41_RefSlice;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: T56_Result;
    let mut _13: T71_generated_5515cc7a453fbe40;
    let mut _14: T71_generated_5515cc7a453fbe40;
    let mut _15: T74_Result;
    let mut _16: T41_RefSlice;
    let mut _17: usize;
    let mut _18: T56_Result;
    let mut _19: T71_generated_5515cc7a453fbe40;
    let mut _20: *mut u8;
    let mut _21: T41_RefSlice;
    let mut _22: T74_Result;
    let mut _23: usize;
    let mut _24: T56_Result;
    let mut _25: usize;
    let mut _26: T56_Result;
    let mut _27: *mut u8;
    let mut _29: usize;
    let mut _30: u32;
    _29 = _0.f1;
    _27 = _0.f0;
    _9 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _10 = f107_len(_0);
    _8 = f361_stride(_9, 0usize, _10, 15usize, _1);
    _30 = rt::Enum::variant_of(&_8);
    match _30 as u32 {
        0 => {
            _11 = rt::field::<_, usize>(&_8, 0, const { rt::pick(4, 8) });
            _12 = T56_Result::v0(_11);
            return _12;
        }
        1 => {
            _13 = rt::field::<_, T71_generated_5515cc7a453fbe40>(&_8, 1, const { rt::pick(4, 8) });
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
    _16 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _15 = f361_stride(_16, _3, _4, 3usize, _1);
    _30 = rt::Enum::variant_of(&_15);
    match _30 as u32 {
        0 => {
            _17 = rt::field::<_, usize>(&_15, 0, const { rt::pick(4, 8) });
            _18 = T56_Result::v0(_17);
            return _18;
        }
        1 => {
            _19 = rt::field::<_, T71_generated_5515cc7a453fbe40>(&_15, 1, const { rt::pick(4, 8) });
            _14 = _19;
        }
        _ => {
            rt::unreachable();
        }
    }
    _5 = _14.f0;
    _6 = _14.f1;
    {
        let mut storage = core::mem::MaybeUninit::<T74_Result>::uninit();
        _20 = (&raw mut storage).cast::<u8>();
        _29 = _0.f1;
        _27 = _0.f0;
        _21 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _22 = f361_stride(_21, _5, _6, 0usize, _1);
        _20.cast::<T74_Result>().write(_22);
        _30 = <T74_Result as rt::Enum>::variant(_20, true);
        match _30 as u32 {
            0 => {
                _23 = _20.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                _24 = T56_Result::v0(_23);
                return _24;
            }
            1 => {
                _25 = _20.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                _26 = T56_Result::v1(_25);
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
pub unsafe fn f360_is_plain() -> bool {
    let mut _0: bool;
    let mut _1: bool;
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: bool;
    'b0: {
        'b1: {
            _3 = f293_size_of();
            _1 = _3 <= 24usize;
            if _1 {
            } else {
                break 'b1;
            }
            _4 = f430_has_pointer();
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
pub unsafe fn f361_stride(mut _0: T41_RefSlice, mut _1: usize, mut _2: usize, mut _3: usize, mut _4: T55_Key) -> T74_Result {
    let mut _5: T74_Result;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: T75_Ordering;
    let mut _10: T41_RefSlice;
    let mut _11: bool;
    let mut _12: bool;
    let mut _13: bool;
    let mut _14: T74_Result;
    let mut _15: T74_Result;
    let mut _16: T71_generated_5515cc7a453fbe40;
    let mut _17: T71_generated_5515cc7a453fbe40;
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
                _10 = T41_RefSlice { f0: rt::non_null_field(_18), f1: _20 };
                _9 = f287_probe(_10, _8, _4);
                _12 = f315_is_gt(_9);
                _11 = !_12;
                if _11 {
                    _13 = f316_is_eq(_9);
                    if _13 {
                        _14 = T74_Result::v0(_8);
                        return _14;
                    }
                    _16 = T71_generated_5515cc7a453fbe40 { f0: _1, f1: _8 };
                    _15 = T74_Result::v1(_16);
                    return _15;
                }
                _1 = rt::Int::add(_8, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    _17 = T71_generated_5515cc7a453fbe40 { f0: _1, f1: _2 };
    _5 = T74_Result::v1(_17);
    return _5;
}

/// `std::collections::btree_map::search::halve<u64, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<u64, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<u64, impl core::cmp::scalars::impl-Ord-for-u64>>>`
#[inline(always)]
pub unsafe fn f362_halve(mut _0: T41_RefSlice, mut _1: T55_Key) -> T56_Result {
    let mut _2: T56_Result;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: T71_generated_5515cc7a453fbe40;
    let mut _6: usize;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: T75_Ordering;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: T41_RefSlice;
    let mut _15: usize;
    let mut _16: bool;
    let mut _17: T56_Result;
    let mut _18: usize;
    let mut _19: bool;
    let mut _20: *mut u8;
    let mut _22: usize;
    _6 = f107_len(_0);
    _5 = T71_generated_5515cc7a453fbe40 { f0: 0usize, f1: _6 };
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
                _14 = T41_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                _15 = rt::Int::sub(_8, 1usize);
                _9 = f287_probe(_14, _15, _1);
                _16 = f316_is_eq(_9);
                if _16 {
                    _18 = rt::Int::sub(_8, 1usize);
                    _17 = T56_Result::v0(_18);
                    return _17;
                }
                _19 = f315_is_gt(_9);
                if _19 {
                    _3 = _8;
                }
                _4 = rt::Int::div(_4, 2usize);
            } else {
                break 'b0;
            }
        }
    }
    _2 = T56_Result::v1(_3);
    return _2;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::split_off<u64, usize>`
pub unsafe fn f363_split_off(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> T6_Row {
    let mut _3: T6_Row;
    let mut _4: *mut u8;
    let mut _5: T6_Row;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: ();
    {
        let mut storage = core::mem::MaybeUninit::<T6_Row>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _5 = f433_with_capacity(_2);
        _4.cast::<T6_Row>().write(_5);
        _8 = _4;
        _7 = _0;
        _9 = f434_move_tail(_7, _1, _8);
        _3 = _4.cast::<T6_Row>().read();
    }
    return _3;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::pop_last<u64, usize>`
#[inline]
pub unsafe fn f365_pop_last(mut _0: *mut u8) -> T33_Option {
    let mut _1: T33_Option;
    let mut _2: usize;
    let mut _3: T41_RefSlice;
    let mut _4: T41_RefSlice;
    let mut _5: bool;
    let mut _6: u16;
    let mut _7: T33_Option;
    let mut _8: u16;
    let mut _9: u16;
    let mut _10: u16;
    let mut _11: T43_generated_5515cc7a453fbe40;
    let mut _13: *mut u8;
    let mut _14: usize;
    let mut _15: usize;
    let mut _16: usize;
    let mut _17: u16;
    let mut _18: u16;
    let mut _19: u16;
    let mut _20: T32_generated_5515cc7a453fbe40;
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
        _7 = T33_Option::v0();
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
    _11 = f157_slots_mut_by(_13, _14, _15, _16);
    _3 = _11.f0;
    _4 = _11.f1;
    _22 = _2;
    _29 = _3.f1;
    _27 = _3.f0;
    _29 = rt::Int::sub(_29, _22);
    _29 = rt::Int::sub(_29, 1usize);
    _33 = _27.cast::<T48_Slot>().wrapping_add(_22).cast::<u8>();
    _23 = _33;
    _21 = f158_take(_23);
    _25 = _2;
    _29 = _4.f1;
    _27 = _4.f0;
    _29 = rt::Int::sub(_29, _25);
    _29 = rt::Int::sub(_29, 1usize);
    _33 = _27.cast::<T39_Slot>().wrapping_add(_25).cast::<u8>();
    _26 = _33;
    _24 = f142_take(_26);
    _20 = T32_generated_5515cc7a453fbe40 { f0: _21, f1: _24 };
    _1 = T33_Option::v1(_20);
    return _1;
}

/// `core::option::unchecked::impl-Option-T::unwrap_unchecked<generated_5515cc7a453fbe40<u64, usize>>`
#[inline]
pub unsafe fn f366_unwrap_unchecked(mut _0: T33_Option) -> T32_generated_5515cc7a453fbe40 {
    let mut _1: T32_generated_5515cc7a453fbe40;
    let mut _2: T32_generated_5515cc7a453fbe40;
    let mut _3: T67_generated_7f443bcd057b90f4;
    let mut _7: u32;
    _7 = rt::Enum::variant_of(&_0);
    match _7 as u32 {
        1 => {
            _2 = rt::field::<_, T32_generated_5515cc7a453fbe40>(&_0, 1, const { rt::pick_layout(4, 8, 8) });
            _1 = _2;
        }
        0 => {
            _3 = f397_unreachable_unchecked();
            rt::unreachable();
        }
        _ => {
            rt::unreachable();
        }
    }
    return _1;
}

#[cfg(target_pointer_width = "32")]
pub use self::f268_size_of as f368_size_of;
#[cfg(target_pointer_width = "64")]
/// `core::mem::size_of<generated_5515cc7a453fbe40<u64, usize>>`
#[inline]
pub unsafe fn f368_size_of() -> usize {
    let mut _0: usize;
    _0 = size_of::<T32_generated_5515cc7a453fbe40>();
    return _0;
}

/// `std::collections::btree_map::block::impl-Block-K-V::try_new<u64, usize>`
#[inline]
pub unsafe fn f369_try_new(mut _0: usize) -> T88_generated_5515cc7a453fbe40 {
    let mut _1: T88_generated_5515cc7a453fbe40;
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
    let mut _12: T88_generated_5515cc7a453fbe40;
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
    let mut _23: T88_generated_5515cc7a453fbe40;
    let mut _24: T7_Block;
    let mut _25: T7_Block;
    _5 = size_of::<T48_Slot>();
    _6 = size_of::<T39_Slot>();
    _9 = size_of::<u64>();
    _10 = size_of::<usize>();
    _11 = align_of::<usize>();
    _8 = f406_is_possible(_0, _9, _10, _11);
    _7 = !_8;
    if _7 {
        _13 = f82_empty();
        _12 = T88_generated_5515cc7a453fbe40 { f0: _13, f1: false };
        return _12;
    }
    _14 = size_of::<u64>();
    _15 = size_of::<usize>();
    _16 = align_of::<usize>();
    _2 = f205_block_size(_0, _14, _15, _16);
    _18 = align_of::<u64>();
    _19 = align_of::<usize>();
    _17 = f99_alignment(_18, _19);
    _3 = f407_try_allocate_bytes(_2, _17);
    _22 = _3;
    _21 = _22.addr();
    _20 = _21 == 0usize;
    if _20 {
        _24 = f82_empty();
        _23 = T88_generated_5515cc7a453fbe40 { f0: _24, f1: false };
        return _23;
    }
    _4 = _3;
    _25 = T7_Block { f0: rt::non_null_field(_4) };
    _1 = T88_generated_5515cc7a453fbe40 { f0: _25, f1: true };
    return _1;
}

/// `std::collections::btree_map::room::relocate<u64, usize>`
#[inline(always)]
pub unsafe fn f370_relocate(mut _0: *mut u8, mut _1: usize, mut _2: usize, mut _3: usize, mut _4: usize, mut _5: usize) -> bool {
    let mut _6: bool;
    let mut _7: *mut u8;
    let mut _8: bool;
    let mut _9: *mut u8;
    let mut _10: bool;
    let mut _11: *mut u8;
    let mut _12: ();
    let mut _13: bool;
    let mut _14: usize;
    let mut _15: T88_generated_5515cc7a453fbe40;
    let mut _16: T7_Block;
    let mut _17: bool;
    let mut _18: *mut u8;
    let mut _19: T7_Block;
    let mut _20: T7_Block;
    let mut _21: *mut u8;
    let mut _22: ();
    let mut _23: bool;
    let mut _24: T41_RefSlice;
    let mut _25: T41_RefSlice;
    let mut _26: T41_RefSlice;
    let mut _27: T41_RefSlice;
    let mut _28: T43_generated_5515cc7a453fbe40;
    let mut _29: *mut u8;
    let mut _30: T43_generated_5515cc7a453fbe40;
    let mut _31: *mut u8;
    let mut _33: T41_RefSlice;
    let mut _34: T41_RefSlice;
    let mut _35: ();
    let mut _37: T41_RefSlice;
    let mut _38: T41_RefSlice;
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
                _12 = f439_slide(_11, _1, _3, _2, _5);
                return true;
            }
            _14 = 65535u16 as usize;
            _13 = _4 > _14;
            if _13 {
                return false;
            }
            _15 = f369_try_new(_4);
            _16 = _15.f0;
            _7.cast::<T7_Block>().write(_16);
            _8 = _15.f1;
            _17 = !_8;
            if _17 {
                _42 = _7;
                _46 = f40_drop(_42);
                return false;
            }
            _18 = _0;
            _19 = _7.cast::<T7_Block>().read();
            _20 = f148_replace(_18, _19);
            _9.cast::<T7_Block>().write(_20);
            _21 = _0;
            _22 = f159_move_start(_21, 0usize, _3);
            _23 = _5 > 0usize;
            if _23 {
                _29 = _9;
                _28 = f163_slots_mut(_29, _1, _2);
                _24 = _28.f0;
                _25 = _28.f1;
                _31 = _0;
                _30 = f163_slots_mut(_31, _3, _4);
                _26 = _30.f0;
                _27 = _30.f1;
                _44 = _26.f1;
                _42 = _26.f0;
                _34 = T41_RefSlice { f0: rt::non_null_field(_42), f1: _44 };
                _44 = _24.f1;
                _42 = _24.f0;
                _33 = T41_RefSlice { f0: rt::non_null_field(_42), f1: _44 };
                _35 = f440_transfer(_33, 0usize, _34, 0usize, _5);
                _44 = _27.f1;
                _42 = _27.f0;
                _38 = T41_RefSlice { f0: rt::non_null_field(_42), f1: _44 };
                _44 = _25.f1;
                _42 = _25.f0;
                _37 = T41_RefSlice { f0: rt::non_null_field(_42), f1: _44 };
                _39 = f409_transfer(_37, 0usize, _38, 0usize, _5);
            }
            _41 = _9.cast::<T7_Block>().read();
            _40 = f165_free(_41, _1, _2);
            _6 = true;
        }
    }
    return _6;
}

/// `std::collections::btree_map::room::is_heavy<u64, usize>`
#[inline(always)]
pub unsafe fn f371_is_heavy() -> bool {
    let mut _0: bool;
    let mut _1: usize;
    _1 = f368_size_of();
    _0 = _1 > 128usize;
    return _0;
}

/// `std::collections::btree_map::shifting::lower<u64, usize>`
#[inline(always)]
pub unsafe fn f372_lower(mut _0: T41_RefSlice, mut _1: T41_RefSlice, mut _2: usize, mut _3: usize, mut _4: usize) -> () {
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: bool;
    let mut _12: T41_RefSlice;
    let mut _13: usize;
    let mut _14: ();
    let mut _16: T41_RefSlice;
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
                _12 = T41_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
                _14 = f378_carry(_12, _7, _13, false);
                _17 = _5;
                _21 = _1.f1;
                _19 = _1.f0;
                _16 = T41_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
                _18 = f344_carry(_16, _7, _17, false);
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
pub unsafe fn f374_raise_chunks(mut _0: T41_RefSlice, mut _1: usize) -> () {
    let mut _2: usize;
    let mut _3: [T48_Slot; 16];
    let mut _4: T41_RefSlice;
    let mut _5: T41_RefSlice;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: [T48_Slot; 16];
    let mut _10: T41_RefSlice;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: bool;
    let mut _15: T41_RefSlice;
    let mut _16: ();
    let mut _18: T41_RefSlice;
    let mut _19: usize;
    let mut _20: [T48_Slot; 16];
    let mut _21: ();
    let mut _22: *mut u8;
    let mut _24: usize;
    _24 = _0.f1;
    _22 = _0.f0;
    _4 = T41_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _2 = f107_len(_4);
    _24 = _0.f1;
    _22 = _0.f0;
    _5 = T41_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _3 = f441_take(_5, _1);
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
                _10 = T41_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
                _8 = f441_take(_10, _11);
                _24 = _0.f1;
                _22 = _0.f0;
                _15 = T41_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
                _16 = f442_put(_15, _2, _8);
            } else {
                break 'b0;
            }
        }
    }
    _19 = rt::Int::add(_1, 1usize);
    _20 = _3;
    _24 = _0.f1;
    _22 = _0.f0;
    _18 = T41_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _21 = f442_put(_18, _19, _20);
    return ();
}

/// `std::collections::btree_map::search::probe<u64, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<u64, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>>>`
#[inline(always)]
pub unsafe fn f375_probe(mut _0: T41_RefSlice, mut _1: usize, mut _2: T7_Block) -> T75_Ordering {
    let mut _3: T75_Ordering;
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
    _3 = f443_against(_4, _5);
    return _3;
}

/// `std::collections::btree_map::search::search<u64, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<u64, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>>>`
#[inline(always)]
pub unsafe fn f376_search(mut _0: T41_RefSlice, mut _1: usize, mut _2: T7_Block) -> T56_Result {
    let mut _3: T56_Result;
    let mut _4: bool;
    let mut _5: T56_Result;
    let mut _6: T41_RefSlice;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: bool;
    let mut _10: usize;
    let mut _11: T56_Result;
    let mut _12: T41_RefSlice;
    let mut _13: bool;
    let mut _14: bool;
    let mut _15: bool;
    let mut _16: usize;
    let mut _17: T75_Ordering;
    let mut _18: T41_RefSlice;
    let mut _19: *mut u8;
    let mut _20: T41_RefSlice;
    let mut _21: T74_Result;
    let mut _22: usize;
    let mut _23: T56_Result;
    let mut _24: usize;
    let mut _25: T56_Result;
    let mut _26: T41_RefSlice;
    let mut _27: *mut u8;
    let mut _29: usize;
    let mut _30: u32;
    _4 = f355_is_like_number();
    if _4 {
        _29 = _0.f1;
        _27 = _0.f0;
        _6 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _5 = f444_narrow(_6, _2);
        return _5;
    }
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _7 = f357_is_like_text();
                    if _7 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _10 = f107_len(_0);
                _8 = _10 >= 16usize;
                if _8 {
                } else {
                    break 'b1;
                }
                _9 = f358_is_spread(_1);
                if _9 {
                } else {
                    break 'b1;
                }
            }
            _29 = _0.f1;
            _27 = _0.f0;
            _12 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
            _11 = f445_scan(_12, _2);
            return _11;
        }
    }
    'b4: {
        'b5: {
            _13 = f360_is_plain();
            if _13 {
            } else {
                break 'b5;
            }
            _16 = f107_len(_0);
            _14 = _16 >= 16usize;
            if _14 {
            } else {
                break 'b5;
            }
            _29 = _0.f1;
            _27 = _0.f0;
            _18 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
            _17 = f375_probe(_18, 3usize, _2);
            _15 = f257_is_lt(_17);
            if _15 {
            } else {
                break 'b5;
            }
            {
                let mut storage = core::mem::MaybeUninit::<T74_Result>::uninit();
                _19 = (&raw mut storage).cast::<u8>();
                _29 = _0.f1;
                _27 = _0.f0;
                _20 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
                _21 = f446_stride(_20, 0usize, 3usize, 0usize, _2);
                _19.cast::<T74_Result>().write(_21);
                _30 = <T74_Result as rt::Enum>::variant(_19, true);
                match _30 as u32 {
                    0 => {
                        _22 = _19.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                        _23 = T56_Result::v0(_22);
                        return _23;
                    }
                    1 => {
                        _24 = _19.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                        _25 = T56_Result::v1(_24);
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
    _26 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _3 = f447_halve(_26, _2);
    return _3;
}

/// `std::collections::btree_map::shifting::lower_chunks<u64>`
#[inline(never)]
pub unsafe fn f377_lower_chunks(mut _0: T41_RefSlice, mut _1: usize) -> () {
    let mut _2: usize;
    let mut _3: [T48_Slot; 16];
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: T41_RefSlice;
    let mut _8: T41_RefSlice;
    let mut _9: usize;
    let mut _10: bool;
    let mut _11: [T48_Slot; 16];
    let mut _13: T41_RefSlice;
    let mut _14: usize;
    let mut _15: usize;
    let mut _16: usize;
    let mut _17: bool;
    let mut _18: T41_RefSlice;
    let mut _19: ();
    let mut _20: T41_RefSlice;
    let mut _21: ();
    let mut _22: *mut u8;
    let mut _24: usize;
    _24 = _0.f1;
    _22 = _0.f0;
    _6 = T41_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _5 = f107_len(_6);
    _2 = rt::Int::sub(_5, 1usize);
    _9 = rt::Int::add(_1, 1usize);
    _24 = _0.f1;
    _22 = _0.f0;
    _8 = T41_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _3 = f441_take(_8, _9);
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
                _13 = T41_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
                _11 = f441_take(_13, _14);
                _24 = _0.f1;
                _22 = _0.f0;
                _18 = T41_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
                _19 = f442_put(_18, _4, _11);
                _4 = rt::Int::add(_4, 16usize);
            } else {
                break 'b0;
            }
        }
    }
    _24 = _0.f1;
    _22 = _0.f0;
    _20 = T41_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _21 = f442_put(_20, _1, _3);
    return ();
}

/// `std::collections::btree_map::shifting::carry<u64>`
#[inline(always)]
pub unsafe fn f378_carry(mut _0: T41_RefSlice, mut _1: usize, mut _2: usize, mut _3: bool) -> () {
    let mut _4: T41_RefSlice;
    let mut _5: T41_RefSlice;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: [T48_Slot; 1];
    let mut _9: T41_RefSlice;
    let mut _10: T41_RefSlice;
    let mut _11: ();
    let mut _12: bool;
    let mut _13: T41_RefSlice;
    let mut _14: T41_RefSlice;
    let mut _15: T43_generated_5515cc7a453fbe40;
    let mut _16: T41_RefSlice;
    let mut _18: T41_RefSlice;
    let mut _19: T41_RefSlice;
    let mut _20: ();
    let mut _21: T43_generated_5515cc7a453fbe40;
    let mut _22: T41_RefSlice;
    let mut _24: T41_RefSlice;
    let mut _25: T41_RefSlice;
    let mut _26: ();
    let mut _27: *mut u8;
    let mut _29: usize;
    _7 = f293_size_of();
    _6 = _7 <= 64usize;
    if _6 {
        _29 = _0.f1;
        _27 = _0.f0;
        _9 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _8 = f448_take(_9, _1);
        _29 = _0.f1;
        _27 = _0.f0;
        _10 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _11 = f449_put(_10, _2, _8);
        return ();
    }
    _12 = _1 == _2;
    if _12 {
        return ();
    }
    if _3 {
        _29 = _0.f1;
        _27 = _0.f0;
        _16 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _15 = f284_split_at(_16, _2);
        _13 = _15.f0;
        _14 = _15.f1;
        _29 = _14.f1;
        _27 = _14.f0;
        _19 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _29 = _13.f1;
        _27 = _13.f0;
        _18 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _20 = f451_carry_across(_18, _1, _19, 0usize);
        return ();
    }
    _29 = _0.f1;
    _27 = _0.f0;
    _22 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _21 = f284_split_at(_22, _1);
    _4 = _21.f0;
    _5 = _21.f1;
    _29 = _4.f1;
    _27 = _4.f0;
    _25 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _29 = _5.f1;
    _27 = _5.f0;
    _24 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _26 = f451_carry_across(_24, 0usize, _25, _2);
    return ();
}

/// `std::collections::btree_map::node::impl-Node-K-V-2::refill<u64, usize, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>>`
#[inline(never)]
pub unsafe fn f381_refill(mut _0: *mut u8, mut _1: usize) -> usize {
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
    _3 = f234_split_child(_6, _7, _9, 32usize);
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
    _12 = f453_merge_children(_11, _4);
    _2 = _4;
    return _2;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::remove_seldom<u64, usize>`
#[inline(never)]
pub unsafe fn f382_remove_seldom(mut _0: *mut u8, mut _1: usize) -> T32_generated_5515cc7a453fbe40 {
    let mut _2: T32_generated_5515cc7a453fbe40;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = f199_remove(_3, _1);
    return _2;
}

/// `std::collections::btree_map::node::impl-Node-K-V-2::pop_last<u64, usize, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>>`
pub unsafe fn f383_pop_last(mut _0: *mut u8) -> T33_Option {
    let mut _1: T33_Option;
    let mut _2: usize;
    let mut _3: T32_generated_5515cc7a453fbe40;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: T33_Option;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T33_Option;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: T32_generated_5515cc7a453fbe40;
    let mut _15: T33_Option;
    let mut _16: bool;
    let mut _17: *mut u8;
    let mut _18: ();
    let mut _22: u32;
    _6 = _0.wrapping_add(const { rt::pick(12, 16) });
    _5 = f68_len(_6);
    _4 = _5 == 0usize;
    if _4 {
        _8 = _0;
        _7 = f365_pop_last(_8);
        return _7;
    }
    _9 = _0;
    _2 = f71_len(_9);
    _12 = _0.wrapping_add(const { rt::pick(12, 16) });
    _11 = f70_at(_12, _2);
    _13 = _11;
    _10 = f383_pop_last(_13);
    _22 = rt::Enum::variant_of(&_10);
    match _22 as u32 {
        1 => {
            _14 = rt::field::<_, T32_generated_5515cc7a453fbe40>(&_10, 1, const { rt::pick_layout(4, 8, 8) });
            _3 = _14;
        }
        0 => {
            _15 = T33_Option::v0();
            return _15;
        }
        _ => {
            rt::unreachable();
        }
    }
    _16 = _2 > 0usize;
    if _16 {
        _17 = _0;
        _18 = f305_mend(_17, _2);
    }
    _1 = T33_Option::v1(_3);
    return _1;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::replace<u64, usize>`
#[inline]
pub unsafe fn f384_replace(mut _0: *mut u8, mut _1: usize, mut _2: T32_generated_5515cc7a453fbe40) -> T32_generated_5515cc7a453fbe40 {
    let mut _3: T32_generated_5515cc7a453fbe40;
    let mut _4: u64;
    let mut _5: usize;
    let mut _6: T41_RefSlice;
    let mut _7: T41_RefSlice;
    let mut _8: T43_generated_5515cc7a453fbe40;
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
    _8 = f157_slots_mut_by(_10, _11, _12, _13);
    _6 = _8.f0;
    _7 = _8.f1;
    _19 = _1;
    _27 = _6.f1;
    _25 = _6.f0;
    _27 = rt::Int::sub(_27, _19);
    _27 = rt::Int::sub(_27, 1usize);
    _31 = _25.cast::<T48_Slot>().wrapping_add(_19).cast::<u8>();
    _20 = _31;
    _18 = f73_get(_20);
    _17 = f455_replace(_18, _4);
    _23 = _1;
    _27 = _7.f1;
    _25 = _7.f0;
    _27 = rt::Int::sub(_27, _23);
    _27 = rt::Int::sub(_27, 1usize);
    _31 = _25.cast::<T39_Slot>().wrapping_add(_23).cast::<u8>();
    _24 = _31;
    _22 = f73_get(_24);
    _21 = f132_replace(_22, _5);
    _3 = T32_generated_5515cc7a453fbe40 { f0: _17, f1: _21 };
    return _3;
}

/// `demos_follower::__default_allocator::HEAP`
pub static S3_HEAP: rt::Static<T10_Global> = rt::Static::new(unsafe { T10_Global {  } });

/// `heap::alloc::impl-Allocator-for-Heap::deallocate`
pub unsafe fn f386_deallocate(_: *mut u8, a: *mut u8, b: usize, c: usize) {
    rt::deallocate(a, b, c)
}

/// `core::mem::size_of<core::option::Option<usize>>`
#[inline]
pub unsafe fn f387_size_of() -> usize {
    let mut _0: usize;
    _0 = size_of::<T0_Option>();
    return _0;
}

#[cfg(target_pointer_width = "32")]
pub use self::f387_size_of as f388_size_of;
#[cfg(target_pointer_width = "64")]
/// `core::mem::size_of<core::option::Option<core::option::Option<usize>>>`
#[inline]
pub unsafe fn f388_size_of() -> usize {
    let mut _0: usize;
    _0 = size_of::<T97_Option>();
    return _0;
}

/// `std::collections::ord_key::against<usize, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<usize, impl core::cmp::scalars::impl-Ord-for-usize>>`
#[inline]
pub unsafe fn f389_against(mut _0: *mut u8, mut _1: *mut u8) -> T75_Ordering {
    let mut _2: T75_Ordering;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    _3 = _0;
    _4 = f73_get(_1);
    _2 = f459_cmp_at(_3, _4);
    return _2;
}

/// `std::collections::ord_key::impl-Order-K-for-ByOrd::compare<usize, impl core::cmp::scalars::impl-Ord-for-usize>`
#[inline(always)]
pub unsafe fn f390_compare(mut _0: T10_Global, mut _1: *mut u8, mut _2: *mut u8) -> T75_Ordering {
    let mut _3: T75_Ordering;
    _3 = f460_cmp(_1, _2);
    return _3;
}

/// `std::collections::btree_map::search::quarter<usize, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<usize, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<usize, impl core::cmp::scalars::impl-Ord-for-usize>>>`
#[inline(always)]
pub unsafe fn f391_quarter(mut _0: T41_RefSlice, mut _1: usize, mut _2: usize, mut _3: T55_Key) -> usize {
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: T41_RefSlice;
    let mut _8: usize;
    let mut _9: T41_RefSlice;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: T41_RefSlice;
    let mut _13: usize;
    let mut _14: usize;
    let mut _15: *mut u8;
    let mut _17: usize;
    _17 = _0.f1;
    _15 = _0.f0;
    _7 = T41_RefSlice { f0: rt::non_null_field(_15), f1: _17 };
    _8 = rt::Int::add(_1, _2);
    _5 = f392_pick(_7, _1, _8, _3);
    _17 = _0.f1;
    _15 = _0.f0;
    _9 = T41_RefSlice { f0: rt::non_null_field(_15), f1: _17 };
    _11 = rt::Int::mul(2usize, _2);
    _10 = rt::Int::add(_1, _11);
    _6 = f392_pick(_9, _5, _10, _3);
    _17 = _0.f1;
    _15 = _0.f0;
    _12 = T41_RefSlice { f0: rt::non_null_field(_15), f1: _17 };
    _14 = rt::Int::mul(3usize, _2);
    _13 = rt::Int::add(_1, _14);
    _4 = f392_pick(_12, _6, _13, _3);
    return _4;
}

/// `std::collections::btree_map::search::pick<usize, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<usize, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<usize, impl core::cmp::scalars::impl-Ord-for-usize>>>`
#[inline(always)]
pub unsafe fn f392_pick(mut _0: T41_RefSlice, mut _1: usize, mut _2: usize, mut _3: T55_Key) -> usize {
    let mut _4: usize;
    let mut _5: bool;
    let mut _6: T75_Ordering;
    let mut _7: T41_RefSlice;
    let mut _8: *mut u8;
    let mut _10: usize;
    _10 = _0.f1;
    _8 = _0.f0;
    _7 = T41_RefSlice { f0: rt::non_null_field(_8), f1: _10 };
    _6 = f260_probe(_7, _2, _3);
    _5 = f257_is_lt(_6);
    if _5 {
        _4 = _1;
    } else {
        _4 = _2;
    }
    return _4;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::with_capacity<usize, demos_follower::Place>`
#[inline]
pub unsafe fn f393_with_capacity(mut _0: usize) -> T6_Row {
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
        _2 = f461_checked(_0);
        _4 = f462_new(_0);
        _3.cast::<T7_Block>().write(_4);
        _7 = _3;
        _6 = f145_shortcut(_7, 0usize, _0);
        _5 = rt::exact!(_6, usize, u16);
        _8 = _3.cast::<T7_Block>().read();
        _1 = T6_Row { f0: _8, f1: 0u16, f2: 0u16, f3: _2, f4: _5 };
    }
    return _1;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::move_tail<usize, demos_follower::Place>`
#[inline(never)]
pub unsafe fn f394_move_tail(mut _0: *mut u8, mut _1: usize, mut _2: *mut u8) -> () {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: T41_RefSlice;
    let mut _6: T41_RefSlice;
    let mut _7: T41_RefSlice;
    let mut _8: T41_RefSlice;
    let mut _9: T71_generated_5515cc7a453fbe40;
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
    let mut _20: T43_generated_5515cc7a453fbe40;
    let mut _22: *mut u8;
    let mut _23: usize;
    let mut _24: usize;
    let mut _25: usize;
    let mut _26: u16;
    let mut _27: u16;
    let mut _28: u16;
    let mut _29: T43_generated_5515cc7a453fbe40;
    let mut _31: *mut u8;
    let mut _32: usize;
    let mut _33: usize;
    let mut _34: usize;
    let mut _35: u16;
    let mut _36: u16;
    let mut _37: u16;
    let mut _39: T41_RefSlice;
    let mut _40: T41_RefSlice;
    let mut _41: ();
    let mut _43: T41_RefSlice;
    let mut _44: T41_RefSlice;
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
    _9 = T71_generated_5515cc7a453fbe40 { f0: _10, f1: _12 };
    _3 = _9.f0;
    _4 = _9.f1;
    _15 = _2;
    _16 = _2.wrapping_add(const { rt::pick(6, 10) });
    _17 = _2.wrapping_add(const { rt::pick(8, 12) });
    _18 = _2.wrapping_add(const { rt::pick(10, 14) });
    _19 = f463_reserve(_15, _16, _17, _18, _4, _3);
    _26 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _23 = _26 as usize;
    _27 = _0.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _24 = _27 as usize;
    _28 = _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _25 = _28 as usize;
    _22 = _0;
    _20 = f141_slots_mut_by(_22, _23, _24, _25);
    _5 = _20.f0;
    _6 = _20.f1;
    _35 = _2.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _32 = _35 as usize;
    _36 = _2.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _33 = _36 as usize;
    _37 = _2.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _34 = _37 as usize;
    _31 = _2;
    _29 = f141_slots_mut_by(_31, _32, _33, _34);
    _7 = _29.f0;
    _8 = _29.f1;
    _51 = _7.f1;
    _49 = _7.f0;
    _40 = T41_RefSlice { f0: rt::non_null_field(_49), f1: _51 };
    _51 = _5.f1;
    _49 = _5.f0;
    _39 = T41_RefSlice { f0: rt::non_null_field(_49), f1: _51 };
    _41 = f409_transfer(_39, _1, _40, _4, _3);
    _51 = _8.f1;
    _49 = _8.f0;
    _44 = T41_RefSlice { f0: rt::non_null_field(_49), f1: _51 };
    _51 = _6.f1;
    _49 = _6.f0;
    _43 = T41_RefSlice { f0: rt::non_null_field(_49), f1: _51 };
    _45 = f410_transfer(_43, _1, _44, _4, _3);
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
pub unsafe fn f395_with_capacity(mut _0: usize) -> T8_Vec {
    let mut _1: T8_Vec;
    let mut _2: T9_Header;
    let mut _3: *mut u8;
    let mut _4: T10_Global;
    _3 = f464_allocate(_0);
    _2 = T9_Header { f0: rt::non_null_field(_3), f1: _0, f2: 0usize };
    _4 = T10_Global {  };
    _1 = T8_Vec { f0: _2, f1: _4 };
    return _1;
}

/// `alloc::vec::editing::impl-Vec-T-A::move_tail<std::collections::btree_map::node::Node<usize, demos_follower::Place>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::editing::impl-Vec-T-A::move_tail<std::collections::btree_map::node::Node<u64, usize>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f396_move_tail(mut _0: *mut u8, mut _1: usize, mut _2: *mut u8) -> () {
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: ();
    _5 = _2;
    _4 = _0;
    _6 = f465_move_tail_to(_4, _1, _5);
    return ();
}

/// `core::hint::unreachable_unchecked`
#[inline]
pub unsafe fn f397_unreachable_unchecked() -> T67_generated_7f443bcd057b90f4 {
    let mut _1: *mut u8;
    let mut _2: T67_generated_7f443bcd057b90f4;
    _1 = core::ptr::without_provenance_mut::<u8>(0usize);
    _2 = _1.cast::<T67_generated_7f443bcd057b90f4>().read();
    rt::unreachable();
}

/// `core::panicking::aborting_caller`
#[inline]
pub unsafe fn f398_aborting_caller(mut _0: T78_Location) -> T78_Location {
    let mut _1: T78_Location;
    _1 = _0;
    return _1;
}

/// `core::panicking::impl-Location::text`
pub unsafe fn f399_text(mut _0: *mut u8) -> T90_LocationText {
    let mut _1: T90_LocationText;
    let mut _2: *mut u8;
    let mut _3: usize;
    let mut _4: T98_generated_5515cc7a453fbe40;
    let mut _5: [u8; 277];
    let mut _6: [u8; 277];
    let mut _7: *mut u8;
    let mut _8: u64;
    let mut _9: *mut u8;
    let mut _10: T41_RefSlice;
    let mut _11: T41_RefSlice;
    let mut _12: [u8; 256];
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    let mut _15: T43_generated_5515cc7a453fbe40;
    let mut _16: T41_RefSlice;
    let mut _17: T43_generated_5515cc7a453fbe40;
    let mut _18: usize;
    let mut _19: usize;
    let mut _20: u8;
    let mut _21: usize;
    let mut _22: T41_RefSlice;
    let mut _23: *mut u8;
    let mut _24: *mut u8;
    let mut _25: usize;
    let mut _26: T41_RefSlice;
    let mut _27: usize;
    let mut _28: T41_RefSlice;
    let mut _29: *mut u8;
    let mut _30: *mut u8;
    let mut _31: usize;
    let mut _32: u64;
    let mut _33: u64;
    let mut _34: usize;
    let mut _35: T41_RefSlice;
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
        _4 = T98_generated_5515cc7a453fbe40 { f0: _5, f1: 0usize };
        _6 = _4.f0;
        _2.cast::<[u8; 277]>().write(_6);
        _3 = _4.f1;
        'b0: {
            'b1: {
                _45 = <T78_Location as rt::Enum>::variant(_0, true);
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
                    _12 = f466_bytes_of(_7);
                    _9.cast::<[u8; 256]>().write(_12);
                    _14 = _9;
                    _13 = _14;
                    _44 = 256usize;
                    _10 = T41_RefSlice { f0: rt::non_null_field(_13), f1: _44 };
                    _17 = f467_split_at(_10, 1usize);
                    _16 = _17.f1;
                    _19 = 0usize;
                    _48 = _9.wrapping_add(_19);
                    _20 = _48.read();
                    _18 = _20 as usize;
                    _15 = f467_split_at(_16, _18);
                    _11 = _15.f0;
                    _24 = _2;
                    _23 = _24;
                    _44 = 277usize;
                    _22 = T41_RefSlice { f0: rt::non_null_field(_23), f1: _44 };
                    _25 = _3;
                    _44 = _11.f1;
                    _42 = _11.f0;
                    _26 = T41_RefSlice { f0: rt::non_null_field(_42), f1: _44 };
                    _21 = f468_append(_22, _25, _26);
                    _3 = _21;
                    _30 = _2;
                    _29 = _30;
                    _44 = 277usize;
                    _28 = T41_RefSlice { f0: rt::non_null_field(_29), f1: _44 };
                    _31 = _3;
                    _33 = rt::Int::shr(_8, 32i32 as u64);
                    _32 = rt::Int::add(_33, 1u64);
                    _27 = f469_append_number(_28, _31, _32);
                    _3 = _27;
                    _37 = _2;
                    _36 = _37;
                    _44 = 277usize;
                    _35 = T41_RefSlice { f0: rt::non_null_field(_36), f1: _44 };
                    _38 = _3;
                    _40 = _8 & 4294967295u64;
                    _39 = rt::Int::add(_40, 1u64);
                    _34 = f469_append_number(_35, _38, _39);
                    _3 = _34;
                }
                break 'b0;
            }
        }
        _41 = _2.cast::<[u8; 277]>().read();
        _1 = T90_LocationText { f0: _41, f1: _3 };
    }
    return _1;
}

/// `core::panicking::impl-LocationText::as_bytes`
pub unsafe fn f400_as_bytes(mut _0: *mut u8) -> T41_RefSlice {
    let mut _1: T41_RefSlice;
    let mut _2: T41_RefSlice;
    let mut _3: T41_RefSlice;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: T41_RefSlice;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: T41_RefSlice;
    let mut _11: *mut u8;
    let mut _12: T41_RefSlice;
    let mut _13: usize;
    let mut _14: T43_generated_5515cc7a453fbe40;
    let mut _15: T41_RefSlice;
    let mut _16: *mut u8;
    let mut _18: usize;
    _5 = _0.wrapping_add(const { rt::pick(4, 8) });
    _4 = _5;
    _18 = 277usize;
    _3 = T41_RefSlice { f0: rt::non_null_field(_4), f1: _18 };
    _8 = _0.cast::<usize>().read();
    _9 = f107_len(_3);
    _7 = _8 <= _9;
    if _7 {
        {
            let mut storage = core::mem::MaybeUninit::<T43_generated_5515cc7a453fbe40>::uninit();
            _11 = (&raw mut storage).cast::<u8>();
            _12 = _3;
            _13 = _0.cast::<usize>().read();
            _14 = f467_split_at(_12, _13);
            _11.cast::<T43_generated_5515cc7a453fbe40>().write(_14);
            _18 = _11.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
            _16 = rt::non_null(_11.cast::<*mut u8>().read());
            _10 = T41_RefSlice { f0: rt::non_null_field(_16), f1: _18 };
        }
        _18 = _10.f1;
        _16 = _10.f0;
        _6 = T41_RefSlice { f0: rt::non_null_field(_16), f1: _18 };
    } else {
        _18 = _3.f1;
        _16 = _3.f0;
        _15 = T41_RefSlice { f0: rt::non_null_field(_16), f1: _18 };
        _18 = _15.f1;
        _16 = _15.f0;
        _6 = T41_RefSlice { f0: rt::non_null_field(_16), f1: _18 };
    }
    _18 = _6.f1;
    _16 = _6.f0;
    _2 = T41_RefSlice { f0: rt::non_null_field(_16), f1: _18 };
    _18 = _2.f1;
    _16 = _2.f0;
    _1 = T41_RefSlice { f0: rt::non_null_field(_16), f1: _18 };
    return _1;
}

/// `core::panicking::abort_at`
#[inline(never)]
pub unsafe fn f401_abort_at(mut _0: T86_RefStr, mut _1: T41_RefSlice) -> T67_generated_7f443bcd057b90f4 {
    let mut _2: T67_generated_7f443bcd057b90f4;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: T41_RefSlice;
    let mut _6: [u8; 1024];
    let mut _7: T41_RefSlice;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T41_RefSlice;
    let mut _11: T41_RefSlice;
    let mut _12: T86_RefStr;
    let mut _13: *mut u8;
    let mut _14: T41_RefSlice;
    let mut _15: bool;
    let mut _16: usize;
    let mut _17: usize;
    let mut _18: T41_RefSlice;
    let mut _19: *mut u8;
    let mut _20: *mut u8;
    let mut _21: usize;
    let mut _22: T41_RefSlice;
    let mut _23: T41_RefSlice;
    let mut _24: T86_RefStr;
    let mut _25: *mut u8;
    let mut _26: T41_RefSlice;
    let mut _27: usize;
    let mut _28: T41_RefSlice;
    let mut _29: *mut u8;
    let mut _30: *mut u8;
    let mut _31: usize;
    let mut _32: T41_RefSlice;
    let mut _33: T41_RefSlice;
    let mut _34: T86_RefStr;
    let mut _35: *mut u8;
    let mut _36: T41_RefSlice;
    let mut _37: usize;
    let mut _38: T41_RefSlice;
    let mut _39: *mut u8;
    let mut _40: *mut u8;
    let mut _41: usize;
    let mut _42: T41_RefSlice;
    let mut _43: usize;
    let mut _44: T41_RefSlice;
    let mut _45: *mut u8;
    let mut _46: *mut u8;
    let mut _47: usize;
    let mut _48: T41_RefSlice;
    let mut _49: T41_RefSlice;
    let mut _50: T86_RefStr;
    let mut _51: *mut u8;
    let mut _52: T41_RefSlice;
    let mut _53: usize;
    let mut _54: T41_RefSlice;
    let mut _55: *mut u8;
    let mut _56: *mut u8;
    let mut _57: usize;
    let mut _58: T41_RefSlice;
    let mut _59: T41_RefSlice;
    let mut _60: usize;
    let mut _61: T41_RefSlice;
    let mut _62: *mut u8;
    let mut _63: *mut u8;
    let mut _64: usize;
    let mut _65: T41_RefSlice;
    let mut _66: T41_RefSlice;
    let mut _67: T86_RefStr;
    let mut _68: *mut u8;
    let mut _69: T41_RefSlice;
    let mut _70: *mut u8;
    let mut _71: *mut u8;
    let mut _72: bool;
    let mut _73: bool;
    let mut _74: usize;
    let mut _75: usize;
    let mut _76: T41_RefSlice;
    let mut _77: *mut u8;
    let mut _78: T67_generated_7f443bcd057b90f4;
    let mut _79: T43_generated_5515cc7a453fbe40;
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
        _7 = T41_RefSlice { f0: rt::non_null_field(_8), f1: _82 };
        _13 = S5_string_0.get();
        _82 = 8usize;
        _14 = T41_RefSlice { f0: rt::non_null_field(_13), f1: _82 };
        _12 = T86_RefStr { f0: _14 };
        _11 = f471_as_bytes(_12);
        _82 = _11.f1;
        _80 = _11.f0;
        _10 = T41_RefSlice { f0: rt::non_null_field(_80), f1: _82 };
        _4 = f468_append(_7, 0usize, _10);
        _16 = f107_len(_1);
        _15 = _16 == 0usize;
        if _15 {
            _20 = _3;
            _19 = _20;
            _82 = 1024usize;
            _18 = T41_RefSlice { f0: rt::non_null_field(_19), f1: _82 };
            _21 = _4;
            _25 = S6_string_1.get();
            _82 = 2usize;
            _26 = T41_RefSlice { f0: rt::non_null_field(_25), f1: _82 };
            _24 = T86_RefStr { f0: _26 };
            _23 = f471_as_bytes(_24);
            _82 = _23.f1;
            _80 = _23.f0;
            _22 = T41_RefSlice { f0: rt::non_null_field(_80), f1: _82 };
            _17 = f468_append(_18, _21, _22);
            _4 = _17;
        } else {
            _30 = _3;
            _29 = _30;
            _82 = 1024usize;
            _28 = T41_RefSlice { f0: rt::non_null_field(_29), f1: _82 };
            _31 = _4;
            _35 = S7_string_2.get();
            _82 = 4usize;
            _36 = T41_RefSlice { f0: rt::non_null_field(_35), f1: _82 };
            _34 = T86_RefStr { f0: _36 };
            _33 = f471_as_bytes(_34);
            _82 = _33.f1;
            _80 = _33.f0;
            _32 = T41_RefSlice { f0: rt::non_null_field(_80), f1: _82 };
            _27 = f468_append(_28, _31, _32);
            _4 = _27;
            _40 = _3;
            _39 = _40;
            _82 = 1024usize;
            _38 = T41_RefSlice { f0: rt::non_null_field(_39), f1: _82 };
            _41 = _4;
            _82 = _1.f1;
            _80 = _1.f0;
            _42 = T41_RefSlice { f0: rt::non_null_field(_80), f1: _82 };
            _37 = f468_append(_38, _41, _42);
            _4 = _37;
            _46 = _3;
            _45 = _46;
            _82 = 1024usize;
            _44 = T41_RefSlice { f0: rt::non_null_field(_45), f1: _82 };
            _47 = _4;
            _51 = S8_string_3.get();
            _82 = 2usize;
            _52 = T41_RefSlice { f0: rt::non_null_field(_51), f1: _82 };
            _50 = T86_RefStr { f0: _52 };
            _49 = f471_as_bytes(_50);
            _82 = _49.f1;
            _80 = _49.f0;
            _48 = T41_RefSlice { f0: rt::non_null_field(_80), f1: _82 };
            _43 = f468_append(_44, _47, _48);
            _4 = _43;
        }
        _56 = _3;
        _55 = _56;
        _82 = 1024usize;
        _54 = T41_RefSlice { f0: rt::non_null_field(_55), f1: _82 };
        _57 = _4;
        _59 = f471_as_bytes(_0);
        _82 = _59.f1;
        _80 = _59.f0;
        _58 = T41_RefSlice { f0: rt::non_null_field(_80), f1: _82 };
        _53 = f468_append(_54, _57, _58);
        _4 = _53;
        _63 = _3;
        _62 = _63;
        _82 = 1024usize;
        _61 = T41_RefSlice { f0: rt::non_null_field(_62), f1: _82 };
        _64 = _4;
        _68 = S9_string_4.get();
        _82 = 1usize;
        _69 = T41_RefSlice { f0: rt::non_null_field(_68), f1: _82 };
        _67 = T86_RefStr { f0: _69 };
        _66 = f471_as_bytes(_67);
        _82 = _66.f1;
        _80 = _66.f0;
        _65 = T41_RefSlice { f0: rt::non_null_field(_80), f1: _82 };
        _60 = f468_append(_61, _64, _65);
        _4 = _60;
        _71 = _3;
        _70 = _71;
        _82 = 1024usize;
        _5 = T41_RefSlice { f0: rt::non_null_field(_70), f1: _82 };
        'b0: {
            'b1: {
                _72 = 0usize < _4;
                if _72 {
                } else {
                    break 'b1;
                }
                _74 = _4;
                _75 = f107_len(_5);
                _73 = _74 <= _75;
                if _73 {
                } else {
                    break 'b1;
                }
                {
                    let mut storage = core::mem::MaybeUninit::<T43_generated_5515cc7a453fbe40>::uninit();
                    _77 = (&raw mut storage).cast::<u8>();
                    _79 = f467_split_at(_5, _4);
                    _77.cast::<T43_generated_5515cc7a453fbe40>().write(_79);
                    _82 = _77.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                    _80 = rt::non_null(_77.cast::<*mut u8>().read());
                    _76 = T41_RefSlice { f0: rt::non_null_field(_80), f1: _82 };
                    _78 = f472_report(_76);
                }
                rt::unreachable();
            }
        }
        _2 = f278_abort();
    }
    return _2;
}

/// `alloc::vec::buffer::make_room<std::collections::btree_map::node::Node<usize, demos_follower::Place>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::buffer::make_room<std::collections::btree_map::node::Node<u64, usize>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f402_make_room(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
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
        _7 = f473_larger_capacity(_3, _4, _2, _8);
        _10 = rt::non_null(_0.cast::<*mut u8>().read());
        _9 = f266_grow_to(_1, _10, _4, _7);
        _0.cast::<*mut u8>().write(_9);
        _0.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().write(_7);
    }
    return ();
}

/// `core::ptr::copy<std::collections::btree_map::node::Node<usize, demos_follower::Place>>`
/// `core::ptr::copy<std::collections::btree_map::node::Node<u64, usize>>`
pub unsafe fn f403_copy(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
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
pub unsafe fn f404_resize(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize, mut _4: usize, mut _5: usize) -> T91_Result {
    let mut _6: T91_Result;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: bool;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: bool;
    let mut _13: T91_Result;
    let mut _14: T10_Global;
    let mut _15: bool;
    let mut _16: bool;
    let mut _17: usize;
    let mut _18: T91_Result;
    let mut _19: T10_Global;
    let mut _20: bool;
    let mut _21: T91_Result;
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
            _13 = T91_Result::v1(_14);
            return _13;
        }
        _15 = _4 != 0usize;
        if _15 {
            _17 = rt::Int::div(_10, _4);
            _16 = _3 > _17;
            if _16 {
                _19 = T10_Global {  };
                _18 = T91_Result::v1(_19);
                return _18;
            }
        }
    }
    _20 = _2 == 0usize;
    if _20 {
        _22 = rt::Int::mul(_3, _4);
        _21 = f474_allocate(_0, _22, _5);
        return _21;
    }
    _23 = rt::Int::mul(_2, _4);
    _24 = rt::Int::mul(_3, _4);
    _6 = f475_reallocate(_0, _1, _23, _24, _5);
    return _6;
}

/// `std::collections::btree_map::room::rounded`
#[inline(always)]
pub unsafe fn f405_rounded(mut _0: usize, mut _1: usize) -> usize {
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
pub unsafe fn f406_is_possible(mut _0: usize, mut _1: usize, mut _2: usize, mut _3: usize) -> bool {
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: *mut u8;
    let mut _10: T0_Option;
    let mut _11: T0_Option;
    let mut _12: T101_generated_5515cc7a453fbe40;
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
                let mut storage = core::mem::MaybeUninit::<T101_generated_5515cc7a453fbe40>::uninit();
                _9 = (&raw mut storage).cast::<u8>();
                _10 = f476_checked_mul(_0, _1);
                _11 = f476_checked_mul(_0, _2);
                _12 = T101_generated_5515cc7a453fbe40 { f0: _10, f1: _11 };
                _9.cast::<T101_generated_5515cc7a453fbe40>().write(_12);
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
    _13 = f138_has_shortcut(_1, _2);
    if _13 {
        _7 = 65535u16 as usize;
    } else {
        _14 = !0usize;
        _7 = rt::Int::div(_14, 2usize);
    }
    _8 = f201_padding(_0, _1, _3);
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
pub unsafe fn f407_try_allocate_bytes(mut _0: usize, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T91_Result;
    let mut _6: *mut u8;
    let mut _10: u32;
    _4 = S0_LEDGER.get();
    _3 = _4;
    _5 = f477_take(_0, _1);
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
pub unsafe fn f408_slide(mut _0: *mut u8, mut _1: usize, mut _2: usize, mut _3: usize, mut _4: usize) -> () {
    let mut _5: T41_RefSlice;
    let mut _6: T41_RefSlice;
    let mut _7: *mut u8;
    let mut _8: ();
    let mut _9: T43_generated_5515cc7a453fbe40;
    let mut _10: *mut u8;
    let mut _11: T41_RefSlice;
    let mut _12: ();
    let mut _13: T41_RefSlice;
    let mut _14: ();
    let mut _15: *mut u8;
    let mut _16: ();
    let mut _17: *mut u8;
    let mut _19: usize;
    _7 = _0;
    _8 = f144_move_start(_7, _1, 0usize);
    _10 = _0;
    _9 = f149_slots_mut(_10, 0usize, _3);
    _5 = _9.f0;
    _6 = _9.f1;
    _19 = _5.f1;
    _17 = _5.f0;
    _11 = T41_RefSlice { f0: rt::non_null_field(_17), f1: _19 };
    _12 = f478_slide_column(_11, _1, _2, _4);
    _19 = _6.f1;
    _17 = _6.f0;
    _13 = T41_RefSlice { f0: rt::non_null_field(_17), f1: _19 };
    _14 = f479_slide_column(_13, _1, _2, _4);
    _15 = _0;
    _16 = f144_move_start(_15, 0usize, _2);
    return ();
}

/// `std::collections::btree_map::room::transfer<usize>`
#[inline(always)]
pub unsafe fn f409_transfer(mut _0: T41_RefSlice, mut _1: usize, mut _2: T41_RefSlice, mut _3: usize, mut _4: usize) -> () {
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T41_RefSlice;
    let mut _8: T41_RefSlice;
    let mut _10: T41_RefSlice;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: T41_RefSlice;
    let mut _14: T41_RefSlice;
    let mut _15: T41_RefSlice;
    let mut _16: ();
    let mut _17: T43_generated_5515cc7a453fbe40;
    let mut _18: T43_generated_5515cc7a453fbe40;
    let mut _19: T43_generated_5515cc7a453fbe40;
    let mut _20: T43_generated_5515cc7a453fbe40;
    let mut _21: *mut u8;
    let mut _23: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T43_generated_5515cc7a453fbe40>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T43_generated_5515cc7a453fbe40>::uninit();
            _6 = (&raw mut storage).cast::<u8>();
            {
                let mut storage = core::mem::MaybeUninit::<T43_generated_5515cc7a453fbe40>::uninit();
                _11 = (&raw mut storage).cast::<u8>();
                {
                    let mut storage = core::mem::MaybeUninit::<T43_generated_5515cc7a453fbe40>::uninit();
                    _12 = (&raw mut storage).cast::<u8>();
                    _23 = _2.f1;
                    _21 = _2.f0;
                    _7 = T41_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _17 = f247_split_at(_7, _3);
                    _6.cast::<T43_generated_5515cc7a453fbe40>().write(_17);
                    _23 = _6.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
                    _21 = rt::non_null(_6.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
                    _8 = T41_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _18 = f247_split_at(_8, _4);
                    _5.cast::<T43_generated_5515cc7a453fbe40>().write(_18);
                    _23 = _0.f1;
                    _21 = _0.f0;
                    _13 = T41_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _19 = f247_split_at(_13, _1);
                    _12.cast::<T43_generated_5515cc7a453fbe40>().write(_19);
                    _23 = _12.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
                    _21 = rt::non_null(_12.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
                    _14 = T41_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _20 = f247_split_at(_14, _4);
                    _11.cast::<T43_generated_5515cc7a453fbe40>().write(_20);
                    _23 = _11.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                    _21 = rt::non_null(_11.cast::<*mut u8>().read());
                    _15 = T41_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _23 = _5.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                    _21 = rt::non_null(_5.cast::<*mut u8>().read());
                    _10 = T41_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _16 = f480_move_column(_10, _15);
                }
            }
        }
    }
    return ();
}

/// `std::collections::btree_map::room::transfer<demos_follower::Place>`
#[inline(always)]
pub unsafe fn f410_transfer(mut _0: T41_RefSlice, mut _1: usize, mut _2: T41_RefSlice, mut _3: usize, mut _4: usize) -> () {
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T41_RefSlice;
    let mut _8: T41_RefSlice;
    let mut _10: T41_RefSlice;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: T41_RefSlice;
    let mut _14: T41_RefSlice;
    let mut _15: T41_RefSlice;
    let mut _16: ();
    let mut _17: T43_generated_5515cc7a453fbe40;
    let mut _18: T43_generated_5515cc7a453fbe40;
    let mut _19: T43_generated_5515cc7a453fbe40;
    let mut _20: T43_generated_5515cc7a453fbe40;
    let mut _21: *mut u8;
    let mut _23: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T43_generated_5515cc7a453fbe40>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T43_generated_5515cc7a453fbe40>::uninit();
            _6 = (&raw mut storage).cast::<u8>();
            {
                let mut storage = core::mem::MaybeUninit::<T43_generated_5515cc7a453fbe40>::uninit();
                _11 = (&raw mut storage).cast::<u8>();
                {
                    let mut storage = core::mem::MaybeUninit::<T43_generated_5515cc7a453fbe40>::uninit();
                    _12 = (&raw mut storage).cast::<u8>();
                    _23 = _2.f1;
                    _21 = _2.f0;
                    _7 = T41_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _17 = f422_split_at_mut(_7, _3);
                    _6.cast::<T43_generated_5515cc7a453fbe40>().write(_17);
                    _23 = _6.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
                    _21 = rt::non_null(_6.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
                    _8 = T41_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _18 = f422_split_at_mut(_8, _4);
                    _5.cast::<T43_generated_5515cc7a453fbe40>().write(_18);
                    _23 = _0.f1;
                    _21 = _0.f0;
                    _13 = T41_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _19 = f422_split_at_mut(_13, _1);
                    _12.cast::<T43_generated_5515cc7a453fbe40>().write(_19);
                    _23 = _12.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
                    _21 = rt::non_null(_12.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
                    _14 = T41_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _20 = f422_split_at_mut(_14, _4);
                    _11.cast::<T43_generated_5515cc7a453fbe40>().write(_20);
                    _23 = _11.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                    _21 = rt::non_null(_11.cast::<*mut u8>().read());
                    _15 = T41_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _23 = _5.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                    _21 = rt::non_null(_5.cast::<*mut u8>().read());
                    _10 = T41_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _16 = f481_move_column(_10, _15);
                }
            }
        }
    }
    return ();
}

/// `std::collections::btree_map::shifting::take<usize, 16>`
#[inline(always)]
pub unsafe fn f411_take(mut _0: T41_RefSlice, mut _1: usize) -> [T39_Slot; 16] {
    let mut _2: [T39_Slot; 16];
    let mut _3: *mut u8;
    let mut _4: T41_RefSlice;
    let mut _5: *mut u8;
    let mut _7: usize;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T41_RefSlice { f0: rt::non_null_field(_5), f1: _7 };
    _3 = f482_chunk_at_mut(_4, _1);
    _2 = f483_take_all(_3);
    return _2;
}

/// `std::collections::btree_map::shifting::put<usize, 16>`
#[inline(always)]
pub unsafe fn f412_put(mut _0: T41_RefSlice, mut _1: usize, mut _2: [T39_Slot; 16]) -> () {
    let mut _3: [T39_Slot; 16];
    let mut _4: *mut u8;
    let mut _5: T41_RefSlice;
    let mut _6: *mut u8;
    let mut _8: usize;
    let mut _10: ();
    _3 = _2;
    _8 = _0.f1;
    _6 = _0.f0;
    _5 = T41_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _4 = f482_chunk_at_mut(_5, _1);
    _6 = _4;
    _10 = f484_drop(_6);
    _6.cast::<[T39_Slot; 16]>().write(_3);
    return ();
}

/// `std::collections::btree_map::shifting::take<demos_follower::Place, 16>`
#[inline(always)]
pub unsafe fn f414_take(mut _0: T41_RefSlice, mut _1: usize) -> [T40_Slot; 16] {
    let mut _2: [T40_Slot; 16];
    let mut _3: *mut u8;
    let mut _4: T41_RefSlice;
    let mut _5: *mut u8;
    let mut _7: usize;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T41_RefSlice { f0: rt::non_null_field(_5), f1: _7 };
    _3 = f485_chunk_at_mut(_4, _1);
    _2 = f486_take_all(_3);
    return _2;
}

/// `std::collections::btree_map::shifting::put<demos_follower::Place, 16>`
#[inline(always)]
pub unsafe fn f415_put(mut _0: T41_RefSlice, mut _1: usize, mut _2: [T40_Slot; 16]) -> () {
    let mut _3: [T40_Slot; 16];
    let mut _4: *mut u8;
    let mut _5: T41_RefSlice;
    let mut _6: *mut u8;
    let mut _8: usize;
    let mut _10: ();
    _3 = _2;
    _8 = _0.f1;
    _6 = _0.f0;
    _5 = T41_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _4 = f485_chunk_at_mut(_5, _1);
    _6 = _4;
    _10 = f487_drop(_6);
    _6.cast::<[T40_Slot; 16]>().write(_3);
    return ();
}

/// `std::collections::btree_map::shifting::take<usize, 1>`
#[inline(always)]
pub unsafe fn f416_take(mut _0: T41_RefSlice, mut _1: usize) -> [T39_Slot; 1] {
    let mut _2: [T39_Slot; 1];
    let mut _3: *mut u8;
    let mut _4: T41_RefSlice;
    let mut _5: *mut u8;
    let mut _7: usize;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T41_RefSlice { f0: rt::non_null_field(_5), f1: _7 };
    _3 = f488_chunk_at_mut(_4, _1);
    _2 = f489_take_all(_3);
    return _2;
}

/// `std::collections::btree_map::shifting::put<usize, 1>`
#[inline(always)]
pub unsafe fn f417_put(mut _0: T41_RefSlice, mut _1: usize, mut _2: [T39_Slot; 1]) -> () {
    let mut _3: [T39_Slot; 1];
    let mut _4: *mut u8;
    let mut _5: T41_RefSlice;
    let mut _6: *mut u8;
    let mut _8: usize;
    let mut _10: ();
    _3 = _2;
    _8 = _0.f1;
    _6 = _0.f0;
    _5 = T41_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _4 = f488_chunk_at_mut(_5, _1);
    _6 = _4;
    _10 = f490_drop(_6);
    _6.cast::<[T39_Slot; 1]>().write(_3);
    return ();
}

/// `std::collections::btree_map::shifting::carry_across<usize>`
#[inline(always)]
pub unsafe fn f419_carry_across(mut _0: T41_RefSlice, mut _1: usize, mut _2: T41_RefSlice, mut _3: usize) -> () {
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: T41_RefSlice;
    let mut _7: T41_RefSlice;
    let mut _9: T41_RefSlice;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: T41_RefSlice;
    let mut _13: T41_RefSlice;
    let mut _14: T41_RefSlice;
    let mut _15: ();
    let mut _16: T43_generated_5515cc7a453fbe40;
    let mut _17: T43_generated_5515cc7a453fbe40;
    let mut _18: T43_generated_5515cc7a453fbe40;
    let mut _19: T43_generated_5515cc7a453fbe40;
    let mut _20: *mut u8;
    let mut _22: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T43_generated_5515cc7a453fbe40>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T43_generated_5515cc7a453fbe40>::uninit();
            _5 = (&raw mut storage).cast::<u8>();
            {
                let mut storage = core::mem::MaybeUninit::<T43_generated_5515cc7a453fbe40>::uninit();
                _10 = (&raw mut storage).cast::<u8>();
                {
                    let mut storage = core::mem::MaybeUninit::<T43_generated_5515cc7a453fbe40>::uninit();
                    _11 = (&raw mut storage).cast::<u8>();
                    _22 = _2.f1;
                    _20 = _2.f0;
                    _6 = T41_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _16 = f247_split_at(_6, _3);
                    _5.cast::<T43_generated_5515cc7a453fbe40>().write(_16);
                    _22 = _5.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
                    _20 = rt::non_null(_5.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
                    _7 = T41_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _17 = f247_split_at(_7, 1usize);
                    _4.cast::<T43_generated_5515cc7a453fbe40>().write(_17);
                    _22 = _0.f1;
                    _20 = _0.f0;
                    _12 = T41_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _18 = f247_split_at(_12, _1);
                    _11.cast::<T43_generated_5515cc7a453fbe40>().write(_18);
                    _22 = _11.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
                    _20 = rt::non_null(_11.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
                    _13 = T41_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _19 = f247_split_at(_13, 1usize);
                    _10.cast::<T43_generated_5515cc7a453fbe40>().write(_19);
                    _22 = _10.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                    _20 = rt::non_null(_10.cast::<*mut u8>().read());
                    _14 = T41_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _22 = _4.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                    _20 = rt::non_null(_4.cast::<*mut u8>().read());
                    _9 = T41_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _15 = f491_move_from(_9, _14);
                }
            }
        }
    }
    return ();
}

/// `std::collections::btree_map::shifting::take<demos_follower::Place, 1>`
#[inline(always)]
pub unsafe fn f420_take(mut _0: T41_RefSlice, mut _1: usize) -> [T40_Slot; 1] {
    let mut _2: [T40_Slot; 1];
    let mut _3: *mut u8;
    let mut _4: T41_RefSlice;
    let mut _5: *mut u8;
    let mut _7: usize;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T41_RefSlice { f0: rt::non_null_field(_5), f1: _7 };
    _3 = f492_chunk_at_mut(_4, _1);
    _2 = f493_take_all(_3);
    return _2;
}

/// `std::collections::btree_map::shifting::put<demos_follower::Place, 1>`
#[inline(always)]
pub unsafe fn f421_put(mut _0: T41_RefSlice, mut _1: usize, mut _2: [T40_Slot; 1]) -> () {
    let mut _3: [T40_Slot; 1];
    let mut _4: *mut u8;
    let mut _5: T41_RefSlice;
    let mut _6: *mut u8;
    let mut _8: usize;
    let mut _10: ();
    _3 = _2;
    _8 = _0.f1;
    _6 = _0.f0;
    _5 = T41_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _4 = f492_chunk_at_mut(_5, _1);
    _6 = _4;
    _10 = f494_drop(_6);
    _6.cast::<[T40_Slot; 1]>().write(_3);
    return ();
}

/// `core::slice::impl-MutSlice-a-T::split_at_mut<core::slot::Slot<demos_follower::Place>>`
#[inline]
pub unsafe fn f422_split_at_mut(mut _0: T41_RefSlice, mut _1: usize) -> T43_generated_5515cc7a453fbe40 {
    let mut _2: T43_generated_5515cc7a453fbe40;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: T41_RefSlice;
    let mut _7: T41_RefSlice;
    let mut _8: T41_RefSlice;
    let mut _9: T41_RefSlice;
    let mut _10: *mut u8;
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _14: usize;
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = f495_element(_3, _1);
    _7 = T41_RefSlice { f0: rt::non_null_field(_3), f1: _1 };
    _14 = _7.f1;
    _12 = _7.f0;
    _6 = T41_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
    _10 = _5;
    _11 = rt::Int::sub(_4, _1);
    _9 = T41_RefSlice { f0: rt::non_null_field(_10), f1: _11 };
    _14 = _9.f1;
    _12 = _9.f0;
    _8 = T41_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
    _2 = T43_generated_5515cc7a453fbe40 { f0: _6, f1: _8 };
    return _2;
}

/// `std::collections::btree_map::shifting::carry_across<demos_follower::Place>`
#[inline(always)]
pub unsafe fn f423_carry_across(mut _0: T41_RefSlice, mut _1: usize, mut _2: T41_RefSlice, mut _3: usize) -> () {
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: T41_RefSlice;
    let mut _7: T41_RefSlice;
    let mut _9: T41_RefSlice;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: T41_RefSlice;
    let mut _13: T41_RefSlice;
    let mut _14: T41_RefSlice;
    let mut _15: ();
    let mut _16: T43_generated_5515cc7a453fbe40;
    let mut _17: T43_generated_5515cc7a453fbe40;
    let mut _18: T43_generated_5515cc7a453fbe40;
    let mut _19: T43_generated_5515cc7a453fbe40;
    let mut _20: *mut u8;
    let mut _22: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T43_generated_5515cc7a453fbe40>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T43_generated_5515cc7a453fbe40>::uninit();
            _5 = (&raw mut storage).cast::<u8>();
            {
                let mut storage = core::mem::MaybeUninit::<T43_generated_5515cc7a453fbe40>::uninit();
                _10 = (&raw mut storage).cast::<u8>();
                {
                    let mut storage = core::mem::MaybeUninit::<T43_generated_5515cc7a453fbe40>::uninit();
                    _11 = (&raw mut storage).cast::<u8>();
                    _22 = _2.f1;
                    _20 = _2.f0;
                    _6 = T41_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _16 = f422_split_at_mut(_6, _3);
                    _5.cast::<T43_generated_5515cc7a453fbe40>().write(_16);
                    _22 = _5.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
                    _20 = rt::non_null(_5.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
                    _7 = T41_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _17 = f422_split_at_mut(_7, 1usize);
                    _4.cast::<T43_generated_5515cc7a453fbe40>().write(_17);
                    _22 = _0.f1;
                    _20 = _0.f0;
                    _12 = T41_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _18 = f422_split_at_mut(_12, _1);
                    _11.cast::<T43_generated_5515cc7a453fbe40>().write(_18);
                    _22 = _11.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
                    _20 = rt::non_null(_11.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
                    _13 = T41_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _19 = f422_split_at_mut(_13, 1usize);
                    _10.cast::<T43_generated_5515cc7a453fbe40>().write(_19);
                    _22 = _10.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                    _20 = rt::non_null(_10.cast::<*mut u8>().read());
                    _14 = T41_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _22 = _4.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                    _20 = rt::non_null(_4.cast::<*mut u8>().read());
                    _9 = T41_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _15 = f496_move_from(_9, _14);
                }
            }
        }
    }
    return ();
}

/// `core::slice::element<std::collections::btree_map::node::Node<usize, demos_follower::Place>>`
/// `core::slice::element<std::collections::btree_map::node::Node<u64, usize>>`
#[inline]
pub unsafe fn f424_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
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
pub unsafe fn f425_merge_children(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: T46_generated_5515cc7a453fbe40;
    let mut _3: T5_Node;
    let mut _4: *mut u8;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: T78_Location;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: ();
    _4 = _0;
    _2 = f349_remove_seldom(_4, _1);
    _7 = rt::Int::add(_1, 1usize);
    _6 = _0.wrapping_add(const { rt::pick(12, 16) });
    _8 = T78_Location::v0();
    _3 = f497_remove(_6, _7, _8);
    _10 = _0.wrapping_add(const { rt::pick(12, 16) });
    _9 = f70_at(_10, _1);
    _11 = _9;
    _12 = f498_merge(_11, _2, _3);
    return ();
}

/// `alloc::vec::editing::impl-Vec-T-A::swap_remove::string-0`
pub static S4_string_0: rt::Static<[u8; 19]> = rt::Static::new(unsafe { *b"index out of bounds" });

/// `alloc::vec::impl-Vec-T-A::remove_last<std::collections::btree_map::node::Node<usize, demos_follower::Place>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::impl-Vec-T-A::remove_last<std::collections::btree_map::node::Node<u64, usize>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f426_remove_last(mut _0: *mut u8) -> T5_Node {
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
    _7 = f98_slot(_8, _9);
    _6 = _7;
    _1 = _6.cast::<T5_Node>().read();
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::replace<std::collections::btree_map::node::Node<usize, demos_follower::Place>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::impl-Vec-T-A::replace<std::collections::btree_map::node::Node<u64, usize>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f427_replace(mut _0: *mut u8, mut _1: usize, mut _2: T5_Node) -> T5_Node {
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
    _6 = f98_slot(_8, _1);
    _9 = _6;
    _7 = _9.cast::<T5_Node>().read();
    _6.cast::<T5_Node>().write(_2);
    _10 = ();
    _3 = _7;
    return _3;
}

/// `std::collections::ord_key::impl-Order-K-for-ByOrd::compare<u64, impl core::cmp::scalars::impl-Ord-for-u64>`
#[inline(always)]
pub unsafe fn f428_compare(mut _0: T10_Global, mut _1: *mut u8, mut _2: *mut u8) -> T75_Ordering {
    let mut _3: T75_Ordering;
    _3 = f499_cmp(_1, _2);
    return _3;
}

/// `core::mem::align_of<u64>`
#[inline]
pub unsafe fn f429_align_of() -> usize {
    let mut _0: usize;
    _0 = align_of::<u64>();
    return _0;
}

/// `std::collections::btree_map::search::has_pointer<u64>`
#[inline(always)]
pub unsafe fn f430_has_pointer() -> bool {
    let mut _0: bool;
    let mut _1: bool;
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    'b0: {
        'b1: {
            _3 = f500_size_of();
            _4 = f293_size_of();
            _1 = _3 == _4;
            if _1 {
            } else {
                break 'b1;
            }
            _5 = f501_size_of();
            _6 = f293_size_of();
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
pub unsafe fn f431_quarter(mut _0: T41_RefSlice, mut _1: usize, mut _2: usize, mut _3: T55_Key) -> usize {
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: T41_RefSlice;
    let mut _8: usize;
    let mut _9: T41_RefSlice;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: T41_RefSlice;
    let mut _13: usize;
    let mut _14: usize;
    let mut _15: *mut u8;
    let mut _17: usize;
    _17 = _0.f1;
    _15 = _0.f0;
    _7 = T41_RefSlice { f0: rt::non_null_field(_15), f1: _17 };
    _8 = rt::Int::add(_1, _2);
    _5 = f432_pick(_7, _1, _8, _3);
    _17 = _0.f1;
    _15 = _0.f0;
    _9 = T41_RefSlice { f0: rt::non_null_field(_15), f1: _17 };
    _11 = rt::Int::mul(2usize, _2);
    _10 = rt::Int::add(_1, _11);
    _6 = f432_pick(_9, _5, _10, _3);
    _17 = _0.f1;
    _15 = _0.f0;
    _12 = T41_RefSlice { f0: rt::non_null_field(_15), f1: _17 };
    _14 = rt::Int::mul(3usize, _2);
    _13 = rt::Int::add(_1, _14);
    _4 = f432_pick(_12, _6, _13, _3);
    return _4;
}

/// `std::collections::btree_map::search::pick<u64, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<u64, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<u64, impl core::cmp::scalars::impl-Ord-for-u64>>>`
#[inline(always)]
pub unsafe fn f432_pick(mut _0: T41_RefSlice, mut _1: usize, mut _2: usize, mut _3: T55_Key) -> usize {
    let mut _4: usize;
    let mut _5: bool;
    let mut _6: T75_Ordering;
    let mut _7: T41_RefSlice;
    let mut _8: *mut u8;
    let mut _10: usize;
    _10 = _0.f1;
    _8 = _0.f0;
    _7 = T41_RefSlice { f0: rt::non_null_field(_8), f1: _10 };
    _6 = f287_probe(_7, _2, _3);
    _5 = f257_is_lt(_6);
    if _5 {
        _4 = _1;
    } else {
        _4 = _2;
    }
    return _4;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::with_capacity<u64, usize>`
#[inline]
pub unsafe fn f433_with_capacity(mut _0: usize) -> T6_Row {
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
        _2 = f461_checked(_0);
        _4 = f502_new(_0);
        _3.cast::<T7_Block>().write(_4);
        _7 = _3;
        _6 = f160_shortcut(_7, 0usize, _0);
        _5 = rt::exact!(_6, usize, u16);
        _8 = _3.cast::<T7_Block>().read();
        _1 = T6_Row { f0: _8, f1: 0u16, f2: 0u16, f3: _2, f4: _5 };
    }
    return _1;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::move_tail<u64, usize>`
#[inline(never)]
pub unsafe fn f434_move_tail(mut _0: *mut u8, mut _1: usize, mut _2: *mut u8) -> () {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: T41_RefSlice;
    let mut _6: T41_RefSlice;
    let mut _7: T41_RefSlice;
    let mut _8: T41_RefSlice;
    let mut _9: T71_generated_5515cc7a453fbe40;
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
    let mut _20: T43_generated_5515cc7a453fbe40;
    let mut _22: *mut u8;
    let mut _23: usize;
    let mut _24: usize;
    let mut _25: usize;
    let mut _26: u16;
    let mut _27: u16;
    let mut _28: u16;
    let mut _29: T43_generated_5515cc7a453fbe40;
    let mut _31: *mut u8;
    let mut _32: usize;
    let mut _33: usize;
    let mut _34: usize;
    let mut _35: u16;
    let mut _36: u16;
    let mut _37: u16;
    let mut _39: T41_RefSlice;
    let mut _40: T41_RefSlice;
    let mut _41: ();
    let mut _43: T41_RefSlice;
    let mut _44: T41_RefSlice;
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
    _9 = T71_generated_5515cc7a453fbe40 { f0: _10, f1: _12 };
    _3 = _9.f0;
    _4 = _9.f1;
    _15 = _2;
    _16 = _2.wrapping_add(const { rt::pick(6, 10) });
    _17 = _2.wrapping_add(const { rt::pick(8, 12) });
    _18 = _2.wrapping_add(const { rt::pick(10, 14) });
    _19 = f503_reserve(_15, _16, _17, _18, _4, _3);
    _26 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _23 = _26 as usize;
    _27 = _0.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _24 = _27 as usize;
    _28 = _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _25 = _28 as usize;
    _22 = _0;
    _20 = f157_slots_mut_by(_22, _23, _24, _25);
    _5 = _20.f0;
    _6 = _20.f1;
    _35 = _2.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _32 = _35 as usize;
    _36 = _2.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _33 = _36 as usize;
    _37 = _2.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _34 = _37 as usize;
    _31 = _2;
    _29 = f157_slots_mut_by(_31, _32, _33, _34);
    _7 = _29.f0;
    _8 = _29.f1;
    _51 = _7.f1;
    _49 = _7.f0;
    _40 = T41_RefSlice { f0: rt::non_null_field(_49), f1: _51 };
    _51 = _5.f1;
    _49 = _5.f0;
    _39 = T41_RefSlice { f0: rt::non_null_field(_49), f1: _51 };
    _41 = f440_transfer(_39, _1, _40, _4, _3);
    _51 = _8.f1;
    _49 = _8.f0;
    _44 = T41_RefSlice { f0: rt::non_null_field(_49), f1: _51 };
    _51 = _6.f1;
    _49 = _6.f0;
    _43 = T41_RefSlice { f0: rt::non_null_field(_49), f1: _51 };
    _45 = f409_transfer(_43, _1, _44, _4, _3);
    _46 = rt::exact!(_1, usize, u16);
    _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().write(_46);
    _48 = rt::Int::add(_4, _3);
    _47 = rt::exact!(_48, usize, u16);
    _2.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().write(_47);
    return ();
}

/// `std::collections::btree_map::room::slide<u64, usize>`
#[inline(always)]
pub unsafe fn f439_slide(mut _0: *mut u8, mut _1: usize, mut _2: usize, mut _3: usize, mut _4: usize) -> () {
    let mut _5: T41_RefSlice;
    let mut _6: T41_RefSlice;
    let mut _7: *mut u8;
    let mut _8: ();
    let mut _9: T43_generated_5515cc7a453fbe40;
    let mut _10: *mut u8;
    let mut _11: T41_RefSlice;
    let mut _12: ();
    let mut _13: T41_RefSlice;
    let mut _14: ();
    let mut _15: *mut u8;
    let mut _16: ();
    let mut _17: *mut u8;
    let mut _19: usize;
    _7 = _0;
    _8 = f159_move_start(_7, _1, 0usize);
    _10 = _0;
    _9 = f163_slots_mut(_10, 0usize, _3);
    _5 = _9.f0;
    _6 = _9.f1;
    _19 = _5.f1;
    _17 = _5.f0;
    _11 = T41_RefSlice { f0: rt::non_null_field(_17), f1: _19 };
    _12 = f506_slide_column(_11, _1, _2, _4);
    _19 = _6.f1;
    _17 = _6.f0;
    _13 = T41_RefSlice { f0: rt::non_null_field(_17), f1: _19 };
    _14 = f478_slide_column(_13, _1, _2, _4);
    _15 = _0;
    _16 = f159_move_start(_15, 0usize, _2);
    return ();
}

/// `std::collections::btree_map::room::transfer<u64>`
#[inline(always)]
pub unsafe fn f440_transfer(mut _0: T41_RefSlice, mut _1: usize, mut _2: T41_RefSlice, mut _3: usize, mut _4: usize) -> () {
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T41_RefSlice;
    let mut _8: T41_RefSlice;
    let mut _10: T41_RefSlice;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: T41_RefSlice;
    let mut _14: T41_RefSlice;
    let mut _15: T41_RefSlice;
    let mut _16: ();
    let mut _17: T43_generated_5515cc7a453fbe40;
    let mut _18: T43_generated_5515cc7a453fbe40;
    let mut _19: T43_generated_5515cc7a453fbe40;
    let mut _20: T43_generated_5515cc7a453fbe40;
    let mut _21: *mut u8;
    let mut _23: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T43_generated_5515cc7a453fbe40>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T43_generated_5515cc7a453fbe40>::uninit();
            _6 = (&raw mut storage).cast::<u8>();
            {
                let mut storage = core::mem::MaybeUninit::<T43_generated_5515cc7a453fbe40>::uninit();
                _11 = (&raw mut storage).cast::<u8>();
                {
                    let mut storage = core::mem::MaybeUninit::<T43_generated_5515cc7a453fbe40>::uninit();
                    _12 = (&raw mut storage).cast::<u8>();
                    _23 = _2.f1;
                    _21 = _2.f0;
                    _7 = T41_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _17 = f284_split_at(_7, _3);
                    _6.cast::<T43_generated_5515cc7a453fbe40>().write(_17);
                    _23 = _6.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
                    _21 = rt::non_null(_6.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
                    _8 = T41_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _18 = f284_split_at(_8, _4);
                    _5.cast::<T43_generated_5515cc7a453fbe40>().write(_18);
                    _23 = _0.f1;
                    _21 = _0.f0;
                    _13 = T41_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _19 = f284_split_at(_13, _1);
                    _12.cast::<T43_generated_5515cc7a453fbe40>().write(_19);
                    _23 = _12.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
                    _21 = rt::non_null(_12.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
                    _14 = T41_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _20 = f284_split_at(_14, _4);
                    _11.cast::<T43_generated_5515cc7a453fbe40>().write(_20);
                    _23 = _11.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                    _21 = rt::non_null(_11.cast::<*mut u8>().read());
                    _15 = T41_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _23 = _5.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                    _21 = rt::non_null(_5.cast::<*mut u8>().read());
                    _10 = T41_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _16 = f507_move_column(_10, _15);
                }
            }
        }
    }
    return ();
}

/// `std::collections::btree_map::shifting::take<u64, 16>`
#[inline(always)]
pub unsafe fn f441_take(mut _0: T41_RefSlice, mut _1: usize) -> [T48_Slot; 16] {
    let mut _2: [T48_Slot; 16];
    let mut _3: *mut u8;
    let mut _4: T41_RefSlice;
    let mut _5: *mut u8;
    let mut _7: usize;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T41_RefSlice { f0: rt::non_null_field(_5), f1: _7 };
    _3 = f508_chunk_at_mut(_4, _1);
    _2 = f509_take_all(_3);
    return _2;
}

/// `std::collections::btree_map::shifting::put<u64, 16>`
#[inline(always)]
pub unsafe fn f442_put(mut _0: T41_RefSlice, mut _1: usize, mut _2: [T48_Slot; 16]) -> () {
    let mut _3: [T48_Slot; 16];
    let mut _4: *mut u8;
    let mut _5: T41_RefSlice;
    let mut _6: *mut u8;
    let mut _8: usize;
    let mut _10: ();
    _3 = _2;
    _8 = _0.f1;
    _6 = _0.f0;
    _5 = T41_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _4 = f508_chunk_at_mut(_5, _1);
    _6 = _4;
    _10 = f510_drop(_6);
    _6.cast::<[T48_Slot; 16]>().write(_3);
    return ();
}

/// `std::collections::ord_key::impl-Sought-K-for-Query-Q::against<u64, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>>`
#[inline(always)]
pub unsafe fn f443_against(mut _0: T7_Block, mut _1: *mut u8) -> T75_Ordering {
    let mut _2: T75_Ordering;
    let mut _3: *mut u8;
    _3 = _0.f0;
    _2 = f511_against(_3, _1);
    return _2;
}

/// `std::collections::btree_map::search::narrow<u64, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<u64, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>>>`
#[inline(always)]
pub unsafe fn f444_narrow(mut _0: T41_RefSlice, mut _1: T7_Block) -> T56_Result {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: T71_generated_5515cc7a453fbe40;
    let mut _6: usize;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: T41_RefSlice;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: usize;
    let mut _15: usize;
    let mut _16: T41_RefSlice;
    let mut _17: usize;
    let mut _18: T41_RefSlice;
    let mut _19: bool;
    let mut _20: T56_Result;
    let mut _21: bool;
    let mut _22: usize;
    let mut _23: T41_RefSlice;
    let mut _24: usize;
    let mut _25: usize;
    let mut _26: usize;
    let mut _27: usize;
    let mut _28: usize;
    let mut _29: T75_Ordering;
    let mut _30: T41_RefSlice;
    let mut _31: T56_Result;
    let mut _32: T56_Result;
    let mut _33: T56_Result;
    let mut _34: usize;
    let mut _35: *mut u8;
    let mut _37: usize;
    let mut _38: u32;
    _6 = f107_len(_0);
    _5 = T71_generated_5515cc7a453fbe40 { f0: 0usize, f1: _6 };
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
            _11 = T41_RefSlice { f0: rt::non_null_field(_35), f1: _37 };
            _13 = rt::Int::add(_4, 3usize);
            _12 = rt::Int::div(_13, 4usize);
            _10 = f512_quarter(_11, 0usize, _12, _1);
            _14 = rt::Int::sub(_4, 16usize);
            _9 = f213_min(_10, _14);
            _3 = _9;
            _37 = _0.f1;
            _35 = _0.f0;
            _16 = T41_RefSlice { f0: rt::non_null_field(_35), f1: _37 };
            _15 = f512_quarter(_16, _3, 4usize, _1);
            _3 = _15;
            _37 = _0.f1;
            _35 = _0.f0;
            _18 = T41_RefSlice { f0: rt::non_null_field(_35), f1: _37 };
            _17 = f512_quarter(_18, _3, 1usize, _1);
            _3 = _17;
            break 'b0;
        }
        _19 = _4 == 0usize;
        if _19 {
            _20 = T56_Result::v1(0usize);
            return _20;
        } else {
            'b2: {
                'l3: loop {
                    _21 = _4 > 1usize;
                    if _21 {
                        _37 = _0.f1;
                        _35 = _0.f0;
                        _23 = T41_RefSlice { f0: rt::non_null_field(_35), f1: _37 };
                        _24 = _3;
                        _26 = _3;
                        _27 = rt::Int::div(_4, 2usize);
                        _25 = rt::Int::add(_26, _27);
                        _22 = f513_pick(_23, _24, _25, _1);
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
    _30 = T41_RefSlice { f0: rt::non_null_field(_35), f1: _37 };
    _29 = f375_probe(_30, _3, _1);
    _38 = rt::Enum::variant_of(&_29);
    match _38 as u32 {
        0 => {
            _31 = T56_Result::v1(_3);
            return _31;
        }
        1 => {
            _32 = T56_Result::v0(_3);
            return _32;
        }
        2 => {
            _34 = rt::Int::add(_3, 1usize);
            _33 = T56_Result::v1(_34);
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
pub unsafe fn f445_scan(mut _0: T41_RefSlice, mut _1: T7_Block) -> T56_Result {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: T71_generated_5515cc7a453fbe40;
    let mut _8: T74_Result;
    let mut _9: T41_RefSlice;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: T56_Result;
    let mut _13: T71_generated_5515cc7a453fbe40;
    let mut _14: T71_generated_5515cc7a453fbe40;
    let mut _15: T74_Result;
    let mut _16: T41_RefSlice;
    let mut _17: usize;
    let mut _18: T56_Result;
    let mut _19: T71_generated_5515cc7a453fbe40;
    let mut _20: *mut u8;
    let mut _21: T41_RefSlice;
    let mut _22: T74_Result;
    let mut _23: usize;
    let mut _24: T56_Result;
    let mut _25: usize;
    let mut _26: T56_Result;
    let mut _27: *mut u8;
    let mut _29: usize;
    let mut _30: u32;
    _29 = _0.f1;
    _27 = _0.f0;
    _9 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _10 = f107_len(_0);
    _8 = f446_stride(_9, 0usize, _10, 15usize, _1);
    _30 = rt::Enum::variant_of(&_8);
    match _30 as u32 {
        0 => {
            _11 = rt::field::<_, usize>(&_8, 0, const { rt::pick(4, 8) });
            _12 = T56_Result::v0(_11);
            return _12;
        }
        1 => {
            _13 = rt::field::<_, T71_generated_5515cc7a453fbe40>(&_8, 1, const { rt::pick(4, 8) });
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
    _16 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _15 = f446_stride(_16, _3, _4, 3usize, _1);
    _30 = rt::Enum::variant_of(&_15);
    match _30 as u32 {
        0 => {
            _17 = rt::field::<_, usize>(&_15, 0, const { rt::pick(4, 8) });
            _18 = T56_Result::v0(_17);
            return _18;
        }
        1 => {
            _19 = rt::field::<_, T71_generated_5515cc7a453fbe40>(&_15, 1, const { rt::pick(4, 8) });
            _14 = _19;
        }
        _ => {
            rt::unreachable();
        }
    }
    _5 = _14.f0;
    _6 = _14.f1;
    {
        let mut storage = core::mem::MaybeUninit::<T74_Result>::uninit();
        _20 = (&raw mut storage).cast::<u8>();
        _29 = _0.f1;
        _27 = _0.f0;
        _21 = T41_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _22 = f446_stride(_21, _5, _6, 0usize, _1);
        _20.cast::<T74_Result>().write(_22);
        _30 = <T74_Result as rt::Enum>::variant(_20, true);
        match _30 as u32 {
            0 => {
                _23 = _20.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                _24 = T56_Result::v0(_23);
                return _24;
            }
            1 => {
                _25 = _20.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                _26 = T56_Result::v1(_25);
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
pub unsafe fn f446_stride(mut _0: T41_RefSlice, mut _1: usize, mut _2: usize, mut _3: usize, mut _4: T7_Block) -> T74_Result {
    let mut _5: T74_Result;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: T75_Ordering;
    let mut _10: T41_RefSlice;
    let mut _11: bool;
    let mut _12: bool;
    let mut _13: bool;
    let mut _14: T74_Result;
    let mut _15: T74_Result;
    let mut _16: T71_generated_5515cc7a453fbe40;
    let mut _17: T71_generated_5515cc7a453fbe40;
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
                _10 = T41_RefSlice { f0: rt::non_null_field(_18), f1: _20 };
                _9 = f375_probe(_10, _8, _4);
                _12 = f315_is_gt(_9);
                _11 = !_12;
                if _11 {
                    _13 = f316_is_eq(_9);
                    if _13 {
                        _14 = T74_Result::v0(_8);
                        return _14;
                    }
                    _16 = T71_generated_5515cc7a453fbe40 { f0: _1, f1: _8 };
                    _15 = T74_Result::v1(_16);
                    return _15;
                }
                _1 = rt::Int::add(_8, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    _17 = T71_generated_5515cc7a453fbe40 { f0: _1, f1: _2 };
    _5 = T74_Result::v1(_17);
    return _5;
}

/// `std::collections::btree_map::search::halve<u64, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<u64, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>>>`
#[inline(always)]
pub unsafe fn f447_halve(mut _0: T41_RefSlice, mut _1: T7_Block) -> T56_Result {
    let mut _2: T56_Result;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: T71_generated_5515cc7a453fbe40;
    let mut _6: usize;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: T75_Ordering;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: T41_RefSlice;
    let mut _15: usize;
    let mut _16: bool;
    let mut _17: T56_Result;
    let mut _18: usize;
    let mut _19: bool;
    let mut _20: *mut u8;
    let mut _22: usize;
    _6 = f107_len(_0);
    _5 = T71_generated_5515cc7a453fbe40 { f0: 0usize, f1: _6 };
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
                _14 = T41_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                _15 = rt::Int::sub(_8, 1usize);
                _9 = f375_probe(_14, _15, _1);
                _16 = f316_is_eq(_9);
                if _16 {
                    _18 = rt::Int::sub(_8, 1usize);
                    _17 = T56_Result::v0(_18);
                    return _17;
                }
                _19 = f315_is_gt(_9);
                if _19 {
                    _3 = _8;
                }
                _4 = rt::Int::div(_4, 2usize);
            } else {
                break 'b0;
            }
        }
    }
    _2 = T56_Result::v1(_3);
    return _2;
}

/// `std::collections::btree_map::shifting::take<u64, 1>`
#[inline(always)]
pub unsafe fn f448_take(mut _0: T41_RefSlice, mut _1: usize) -> [T48_Slot; 1] {
    let mut _2: [T48_Slot; 1];
    let mut _3: *mut u8;
    let mut _4: T41_RefSlice;
    let mut _5: *mut u8;
    let mut _7: usize;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T41_RefSlice { f0: rt::non_null_field(_5), f1: _7 };
    _3 = f514_chunk_at_mut(_4, _1);
    _2 = f515_take_all(_3);
    return _2;
}

/// `std::collections::btree_map::shifting::put<u64, 1>`
#[inline(always)]
pub unsafe fn f449_put(mut _0: T41_RefSlice, mut _1: usize, mut _2: [T48_Slot; 1]) -> () {
    let mut _3: [T48_Slot; 1];
    let mut _4: *mut u8;
    let mut _5: T41_RefSlice;
    let mut _6: *mut u8;
    let mut _8: usize;
    let mut _10: ();
    _3 = _2;
    _8 = _0.f1;
    _6 = _0.f0;
    _5 = T41_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _4 = f514_chunk_at_mut(_5, _1);
    _6 = _4;
    _10 = f516_drop(_6);
    _6.cast::<[T48_Slot; 1]>().write(_3);
    return ();
}

/// `std::collections::btree_map::shifting::carry_across<u64>`
#[inline(always)]
pub unsafe fn f451_carry_across(mut _0: T41_RefSlice, mut _1: usize, mut _2: T41_RefSlice, mut _3: usize) -> () {
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: T41_RefSlice;
    let mut _7: T41_RefSlice;
    let mut _9: T41_RefSlice;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: T41_RefSlice;
    let mut _13: T41_RefSlice;
    let mut _14: T41_RefSlice;
    let mut _15: ();
    let mut _16: T43_generated_5515cc7a453fbe40;
    let mut _17: T43_generated_5515cc7a453fbe40;
    let mut _18: T43_generated_5515cc7a453fbe40;
    let mut _19: T43_generated_5515cc7a453fbe40;
    let mut _20: *mut u8;
    let mut _22: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T43_generated_5515cc7a453fbe40>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T43_generated_5515cc7a453fbe40>::uninit();
            _5 = (&raw mut storage).cast::<u8>();
            {
                let mut storage = core::mem::MaybeUninit::<T43_generated_5515cc7a453fbe40>::uninit();
                _10 = (&raw mut storage).cast::<u8>();
                {
                    let mut storage = core::mem::MaybeUninit::<T43_generated_5515cc7a453fbe40>::uninit();
                    _11 = (&raw mut storage).cast::<u8>();
                    _22 = _2.f1;
                    _20 = _2.f0;
                    _6 = T41_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _16 = f284_split_at(_6, _3);
                    _5.cast::<T43_generated_5515cc7a453fbe40>().write(_16);
                    _22 = _5.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
                    _20 = rt::non_null(_5.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
                    _7 = T41_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _17 = f284_split_at(_7, 1usize);
                    _4.cast::<T43_generated_5515cc7a453fbe40>().write(_17);
                    _22 = _0.f1;
                    _20 = _0.f0;
                    _12 = T41_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _18 = f284_split_at(_12, _1);
                    _11.cast::<T43_generated_5515cc7a453fbe40>().write(_18);
                    _22 = _11.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
                    _20 = rt::non_null(_11.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
                    _13 = T41_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _19 = f284_split_at(_13, 1usize);
                    _10.cast::<T43_generated_5515cc7a453fbe40>().write(_19);
                    _22 = _10.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                    _20 = rt::non_null(_10.cast::<*mut u8>().read());
                    _14 = T41_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _22 = _4.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                    _20 = rt::non_null(_4.cast::<*mut u8>().read());
                    _9 = T41_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _15 = f517_move_from(_9, _14);
                }
            }
        }
    }
    return ();
}

/// `std::collections::btree_map::node::impl-Node-K-V-2::merge_children<u64, usize, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>>`
pub unsafe fn f453_merge_children(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: T32_generated_5515cc7a453fbe40;
    let mut _3: T5_Node;
    let mut _4: *mut u8;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: T78_Location;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: ();
    _4 = _0;
    _2 = f382_remove_seldom(_4, _1);
    _7 = rt::Int::add(_1, 1usize);
    _6 = _0.wrapping_add(const { rt::pick(12, 16) });
    _8 = T78_Location::v0();
    _3 = f497_remove(_6, _7, _8);
    _10 = _0.wrapping_add(const { rt::pick(12, 16) });
    _9 = f70_at(_10, _1);
    _11 = _9;
    _12 = f519_merge(_11, _2, _3);
    return ();
}

/// `core::mem::replace<u64>`
#[inline]
pub unsafe fn f455_replace(mut _0: *mut u8, mut _1: u64) -> u64 {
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
pub unsafe fn f459_cmp_at(mut _0: *mut u8, mut _1: *mut u8) -> T75_Ordering {
    let mut _2: T75_Ordering;
    _2 = f460_cmp(_0, _1);
    return _2;
}

/// `core::cmp::scalars::impl-Ord-for-usize::cmp`
#[inline]
pub unsafe fn f460_cmp(mut _0: *mut u8, mut _1: *mut u8) -> T75_Ordering {
    let mut _2: T75_Ordering;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: T75_Ordering;
    let mut _6: T71_generated_5515cc7a453fbe40;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: bool;
    let mut _10: bool;
    _7 = _0.cast::<usize>().read();
    _8 = _1.cast::<usize>().read();
    _6 = T71_generated_5515cc7a453fbe40 { f0: _7, f1: _8 };
    _3 = _6.f0;
    _4 = _6.f1;
    _9 = _3 < _4;
    if _9 {
        _5 = T75_Ordering::v0();
    } else {
        _5 = T75_Ordering::v2();
    }
    _10 = _3 == _4;
    if _10 {
        _2 = T75_Ordering::v1();
    } else {
        _2 = _5;
    }
    return _2;
}

/// `std::collections::btree_map::room::checked`
#[inline(always)]
pub unsafe fn f461_checked(mut _0: usize) -> u16 {
    let mut _1: u16;
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: T67_generated_7f443bcd057b90f4;
    _3 = 65535u16 as usize;
    _2 = _0 > _3;
    if _2 {
        _4 = f181_out_of_memory();
        rt::unreachable();
    }
    _1 = rt::exact!(_0, usize, u16);
    return _1;
}

/// `std::collections::btree_map::block::impl-Block-K-V::new<usize, demos_follower::Place>`
#[inline]
pub unsafe fn f462_new(mut _0: usize) -> T7_Block {
    let mut _1: T7_Block;
    let mut _2: T7_Block;
    let mut _3: bool;
    let mut _4: T88_generated_5515cc7a453fbe40;
    let mut _5: bool;
    let mut _6: T67_generated_7f443bcd057b90f4;
    _4 = f334_try_new(_0);
    _2 = _4.f0;
    _3 = _4.f1;
    _5 = !_3;
    if _5 {
        _6 = f181_out_of_memory();
        rt::unreachable();
    }
    _1 = _2;
    return _1;
}

/// `std::collections::btree_map::room::reserve<usize, demos_follower::Place>`
#[inline(always)]
pub unsafe fn f463_reserve(mut _0: *mut u8, mut _1: *mut u8, mut _2: *mut u8, mut _3: *mut u8, mut _4: usize, mut _5: usize) -> () {
    let mut _6: bool;
    let mut _7: bool;
    let mut _9: *mut u8;
    let mut _11: *mut u8;
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    let mut _15: T67_generated_7f443bcd057b90f4;
    _14 = _3;
    _9 = _0;
    _11 = _1;
    _13 = _2;
    _7 = f225_try_reserve(_9, _11, _13, _14, _4, _5);
    _6 = !_7;
    if _6 {
        _15 = f181_out_of_memory();
        rt::unreachable();
    }
    return ();
}

/// `alloc::alloc::allocate<std::collections::btree_map::node::Node<usize, demos_follower::Place>>`
/// `alloc::alloc::allocate<std::collections::btree_map::node::Node<u64, usize>>`
pub unsafe fn f464_allocate(mut _0: usize) -> *mut u8 {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: usize;
    let mut _4: usize;
    _3 = f520_checked_size(_0);
    _4 = align_of::<T5_Node>();
    _2 = f521_allocate_bytes(_3, _4);
    _1 = _2;
    return _1;
}

/// `alloc::vec::shifting::impl-Vec-T-A::move_tail_to<std::collections::btree_map::node::Node<usize, demos_follower::Place>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::shifting::impl-Vec-T-A::move_tail_to<std::collections::btree_map::node::Node<u64, usize>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f465_move_tail_to(mut _0: *mut u8, mut _1: usize, mut _2: *mut u8) -> () {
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
    _11 = f402_make_room(_4, _10, _7);
    _8 = _4.wrapping_add(const { rt::pick(8, 16) }).cast::<usize>().read();
    _14 = rt::non_null(_3.cast::<*mut u8>().read());
    _13 = f98_slot(_14, _1);
    _12 = _13;
    _16 = rt::non_null(_4.cast::<*mut u8>().read());
    _15 = f98_slot(_16, _8);
    _17 = f522_copy_nonoverlapping(_12, _15, _7);
    _3.wrapping_add(const { rt::pick(8, 16) }).cast::<usize>().write(_1);
    _18 = rt::Int::add(_8, _7);
    _4.wrapping_add(const { rt::pick(8, 16) }).cast::<usize>().write(_18);
    return ();
}

/// `core::panicking::bytes_of`
pub unsafe fn f466_bytes_of(mut _0: *mut u8) -> [u8; 256] {
    let mut _1: [u8; 256];
    let mut _2: *mut u8;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: T102_generated_2ddfb47c19085556;
    let mut _6: [u8; 256];
    let mut _7: [u8; 256];
    let mut _8: bool;
    let mut _9: usize;
    let mut _10: T41_RefSlice;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: usize;
    let mut _14: T41_RefSlice;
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
        _5 = T102_generated_2ddfb47c19085556 { f0: _6, f1: 0usize, f2: 0usize };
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
                        _10 = T41_RefSlice { f0: rt::non_null_field(_11), f1: _23 };
                        _13 = _3;
                        _18 = _4;
                        _27 = _0.cast::<u64>().wrapping_add(_18).cast::<u8>();
                        _19 = _27.cast::<u64>().read();
                        _20 = f523_to_le_bytes(_19);
                        _17.cast::<[u8; 8]>().write(_20);
                        _16 = _17;
                        _15 = _16;
                        _23 = 8usize;
                        _14 = T41_RefSlice { f0: rt::non_null_field(_15), f1: _23 };
                        _9 = f468_append(_10, _13, _14);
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
pub unsafe fn f467_split_at(mut _0: T41_RefSlice, mut _1: usize) -> T43_generated_5515cc7a453fbe40 {
    let mut _2: T43_generated_5515cc7a453fbe40;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: T41_RefSlice;
    let mut _7: T41_RefSlice;
    let mut _8: T41_RefSlice;
    let mut _9: T41_RefSlice;
    let mut _10: *mut u8;
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _14: usize;
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = f524_element(_3, _1);
    _7 = T41_RefSlice { f0: rt::non_null_field(_3), f1: _1 };
    _14 = _7.f1;
    _12 = _7.f0;
    _6 = T41_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
    _10 = _5;
    _11 = rt::Int::sub(_4, _1);
    _9 = T41_RefSlice { f0: rt::non_null_field(_10), f1: _11 };
    _14 = _9.f1;
    _12 = _9.f0;
    _8 = T41_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
    _2 = T43_generated_5515cc7a453fbe40 { f0: _6, f1: _8 };
    return _2;
}

/// `core::panicking::append`
pub unsafe fn f468_append(mut _0: T41_RefSlice, mut _1: usize, mut _2: T41_RefSlice) -> usize {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: bool;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: T41_RefSlice;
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
                    _8 = f107_len(_2);
                    _5 = _7 < _8;
                    if _5 {
                    } else {
                        break 'b3;
                    }
                    _9 = _1;
                    _17 = _0.f1;
                    _15 = _0.f0;
                    _11 = T41_RefSlice { f0: rt::non_null_field(_15), f1: _17 };
                    _10 = f107_len(_11);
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
pub unsafe fn f469_append_number(mut _0: T41_RefSlice, mut _1: usize, mut _2: u64) -> usize {
    let mut _3: usize;
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: T41_RefSlice;
    let mut _7: T103_generated_5515cc7a453fbe40;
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
    let mut _20: T41_RefSlice;
    let mut _21: T41_RefSlice;
    let mut _22: *mut u8;
    let mut _23: T41_RefSlice;
    let mut _24: usize;
    let mut _25: T43_generated_5515cc7a453fbe40;
    let mut _26: *mut u8;
    let mut _28: usize;
    let mut _32: *mut u8;
    {
        let mut storage = core::mem::MaybeUninit::<[u8; 11]>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _8 = [58u8; 11];
        _7 = T103_generated_5515cc7a453fbe40 { f0: _8, f1: 11usize };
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
        _6 = T41_RefSlice { f0: rt::non_null_field(_17), f1: _28 };
        {
            let mut storage = core::mem::MaybeUninit::<T43_generated_5515cc7a453fbe40>::uninit();
            _22 = (&raw mut storage).cast::<u8>();
            _23 = _6;
            _24 = rt::Int::sub(_5, 1usize);
            _25 = f467_split_at(_23, _24);
            _22.cast::<T43_generated_5515cc7a453fbe40>().write(_25);
            _28 = _22.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
            _26 = rt::non_null(_22.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
            _21 = T41_RefSlice { f0: rt::non_null_field(_26), f1: _28 };
            _28 = _0.f1;
            _26 = _0.f0;
            _20 = T41_RefSlice { f0: rt::non_null_field(_26), f1: _28 };
            _3 = f468_append(_20, _1, _21);
        }
    }
    return _3;
}

/// `core::panicking::abort_at::string-0`
pub static S5_string_0: rt::Static<[u8; 8]> = rt::Static::new(unsafe { *b"panicked" });

/// `core::str::impl-RefStr-a::as_bytes`
#[inline]
pub unsafe fn f471_as_bytes(mut _0: T86_RefStr) -> T41_RefSlice {
    let mut _1: *mut u8;
    let mut _2: T41_RefSlice;
    let mut _3: T41_RefSlice;
    let mut _4: *mut u8;
    let mut _6: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T86_RefStr>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T86_RefStr>().write(_0);
        _6 = _1.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
        _4 = rt::non_null(_1.cast::<*mut u8>().read());
        _3 = T41_RefSlice { f0: rt::non_null_field(_4), f1: _6 };
        _6 = _3.f1;
        _4 = _3.f0;
        _2 = T41_RefSlice { f0: rt::non_null_field(_4), f1: _6 };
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
pub unsafe fn f472_report(mut _0: T41_RefSlice) -> T67_generated_7f443bcd057b90f4 {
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
pub unsafe fn f473_larger_capacity(mut _0: usize, mut _1: usize, mut _2: usize, mut _3: usize) -> usize {
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: T0_Option;
    let mut _7: T67_generated_7f443bcd057b90f4;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: usize;
    let mut _14: u32;
    'b0: {
        'b1: {
            _6 = f525_checked_add(_0, _2);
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
        _7 = f181_out_of_memory();
        rt::unreachable();
    }
    _9 = f526_saturating_add(_1, _1);
    _8 = f330_max(_5, _9);
    _10 = f329_least_capacity(_3);
    _4 = f330_max(_8, _10);
    return _4;
}

/// `alloc::alloc::impl-Allocator-for-Global::allocate`
#[inline]
pub unsafe fn f474_allocate(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> T91_Result {
    let mut _3: T91_Result;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    _5 = S0_LEDGER.get();
    _4 = _5;
    _3 = f477_take(_1, _2);
    return _3;
}

/// `alloc::alloc::impl-Allocator-for-Global::reallocate`
#[inline]
pub unsafe fn f475_reallocate(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize, mut _4: usize) -> T91_Result {
    let mut _5: T91_Result;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    _7 = S0_LEDGER.get();
    _6 = _7;
    _5 = f527_resize(_1, _2, _3, _4);
    return _5;
}

/// `core::num::unsigned::arithmetic::impl-usize::checked_mul`
#[inline]
pub unsafe fn f476_checked_mul(mut _0: usize, mut _1: usize) -> T0_Option {
    let mut _2: T0_Option;
    let mut _3: usize;
    let mut _4: bool;
    let mut _5: T104_generated_5515cc7a453fbe40;
    _5 = { let pair = _0.overflowing_mul(_1); T104_generated_5515cc7a453fbe40 { f0: pair.0, f1: pair.1 } };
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
pub unsafe fn f477_take(mut _0: usize, mut _1: usize) -> T91_Result {
    let mut _2: T91_Result;
    let mut _3: bool;
    let mut _4: T91_Result;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    _3 = _0 == 0usize;
    if _3 {
        _6 = core::ptr::without_provenance_mut::<u8>(0usize);
        _5 = _6.with_addr(_1);
        _4 = T91_Result::v0(_5);
        return _4;
    }
    _2 = f528_extern_allocate(_0, _1);
    return _2;
}

/// `std::collections::btree_map::room::slide_column<usize>`
#[inline(never)]
pub unsafe fn f478_slide_column(mut _0: T41_RefSlice, mut _1: usize, mut _2: usize, mut _3: usize) -> () {
    let mut _4: T41_RefSlice;
    let mut _5: ();
    let mut _6: *mut u8;
    let mut _8: usize;
    _8 = _0.f1;
    _6 = _0.f0;
    _4 = T41_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _5 = f529_move_within(_4, _1, _2, _3);
    return ();
}

/// `std::collections::btree_map::room::slide_column<demos_follower::Place>`
#[inline(never)]
pub unsafe fn f479_slide_column(mut _0: T41_RefSlice, mut _1: usize, mut _2: usize, mut _3: usize) -> () {
    let mut _4: T41_RefSlice;
    let mut _5: ();
    let mut _6: *mut u8;
    let mut _8: usize;
    _8 = _0.f1;
    _6 = _0.f0;
    _4 = T41_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _5 = f530_move_within(_4, _1, _2, _3);
    return ();
}

/// `std::collections::btree_map::room::move_column<usize>`
#[inline(never)]
pub unsafe fn f480_move_column(mut _0: T41_RefSlice, mut _1: T41_RefSlice) -> () {
    let mut _3: T41_RefSlice;
    let mut _4: T41_RefSlice;
    let mut _5: ();
    let mut _6: *mut u8;
    let mut _8: usize;
    _8 = _1.f1;
    _6 = _1.f0;
    _4 = T41_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _8 = _0.f1;
    _6 = _0.f0;
    _3 = T41_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _5 = f491_move_from(_3, _4);
    return ();
}

/// `std::collections::btree_map::room::move_column<demos_follower::Place>`
#[inline(never)]
pub unsafe fn f481_move_column(mut _0: T41_RefSlice, mut _1: T41_RefSlice) -> () {
    let mut _3: T41_RefSlice;
    let mut _4: T41_RefSlice;
    let mut _5: ();
    let mut _6: *mut u8;
    let mut _8: usize;
    _8 = _1.f1;
    _6 = _1.f0;
    _4 = T41_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _8 = _0.f1;
    _6 = _0.f0;
    _3 = T41_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _5 = f496_move_from(_3, _4);
    return ();
}

/// `core::slice::arrays::chunk_at_mut<core::slot::Slot<usize>, 16>`
#[inline]
pub unsafe fn f482_chunk_at_mut(mut _0: T41_RefSlice, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T41_RefSlice;
    let mut _7: T41_RefSlice;
    let mut _8: usize;
    let mut _9: T41_RefSlice;
    let mut _10: T43_generated_5515cc7a453fbe40;
    let mut _11: T43_generated_5515cc7a453fbe40;
    let mut _12: *mut u8;
    let mut _14: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T43_generated_5515cc7a453fbe40>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T43_generated_5515cc7a453fbe40>::uninit();
            _4 = (&raw mut storage).cast::<u8>();
            _14 = _0.f1;
            _12 = _0.f0;
            _5 = T41_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _10 = f247_split_at(_5, _1);
            _4.cast::<T43_generated_5515cc7a453fbe40>().write(_10);
            _8 = 16usize;
            _14 = _4.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
            _12 = rt::non_null(_4.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
            _7 = T41_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _11 = f247_split_at(_7, _8);
            _3.cast::<T43_generated_5515cc7a453fbe40>().write(_11);
            _14 = _3.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
            _12 = rt::non_null(_3.cast::<*mut u8>().read());
            _9 = T41_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _2 = f531_to_mut_array(_9);
        }
    }
    return _2;
}

/// `std::collections::btree_map::shifting::take_all<usize, 16>`
#[inline(always)]
pub unsafe fn f483_take_all(mut _0: *mut u8) -> [T39_Slot; 16] {
    let mut _1: [T39_Slot; 16];
    let mut _2: *mut u8;
    _2 = _0;
    _1 = _2.cast::<[T39_Slot; 16]>().read();
    return _1;
}

/// `core::ops::impl-Drop-for-T-N::drop<core::slot::Slot<usize>, 16, impl core::slot::impl-Drop-for-Slot-T<usize>>`
pub unsafe fn f484_drop(mut _0: *mut u8) -> () {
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
    _3 = size_of::<T39_Slot>();
    _4 = 16usize;
    _6 = f104_drops_nothing();
    if _6 {
        return ();
    }
    'b0: {
        'l1: loop {
            _7 = _4 != 0usize;
            if _7 {
                _14 = _2;
                _8 = f40_drop(_14);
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
pub unsafe fn f485_chunk_at_mut(mut _0: T41_RefSlice, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T41_RefSlice;
    let mut _7: T41_RefSlice;
    let mut _8: usize;
    let mut _9: T41_RefSlice;
    let mut _10: T43_generated_5515cc7a453fbe40;
    let mut _11: T43_generated_5515cc7a453fbe40;
    let mut _12: *mut u8;
    let mut _14: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T43_generated_5515cc7a453fbe40>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T43_generated_5515cc7a453fbe40>::uninit();
            _4 = (&raw mut storage).cast::<u8>();
            _14 = _0.f1;
            _12 = _0.f0;
            _5 = T41_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _10 = f422_split_at_mut(_5, _1);
            _4.cast::<T43_generated_5515cc7a453fbe40>().write(_10);
            _8 = 16usize;
            _14 = _4.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
            _12 = rt::non_null(_4.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
            _7 = T41_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _11 = f422_split_at_mut(_7, _8);
            _3.cast::<T43_generated_5515cc7a453fbe40>().write(_11);
            _14 = _3.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
            _12 = rt::non_null(_3.cast::<*mut u8>().read());
            _9 = T41_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _2 = f531_to_mut_array(_9);
        }
    }
    return _2;
}

/// `std::collections::btree_map::shifting::take_all<demos_follower::Place, 16>`
#[inline(always)]
pub unsafe fn f486_take_all(mut _0: *mut u8) -> [T40_Slot; 16] {
    let mut _1: [T40_Slot; 16];
    let mut _2: *mut u8;
    _2 = _0;
    _1 = _2.cast::<[T40_Slot; 16]>().read();
    return _1;
}

/// `core::ops::impl-Drop-for-T-N::drop<core::slot::Slot<demos_follower::Place>, 16, impl core::slot::impl-Drop-for-Slot-T<demos_follower::Place>>`
pub unsafe fn f487_drop(mut _0: *mut u8) -> () {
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
    _3 = size_of::<T40_Slot>();
    _4 = 16usize;
    _6 = f104_drops_nothing();
    if _6 {
        return ();
    }
    'b0: {
        'l1: loop {
            _7 = _4 != 0usize;
            if _7 {
                _14 = _2;
                _8 = f40_drop(_14);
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
pub unsafe fn f488_chunk_at_mut(mut _0: T41_RefSlice, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T41_RefSlice;
    let mut _7: T41_RefSlice;
    let mut _8: usize;
    let mut _9: T41_RefSlice;
    let mut _10: T43_generated_5515cc7a453fbe40;
    let mut _11: T43_generated_5515cc7a453fbe40;
    let mut _12: *mut u8;
    let mut _14: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T43_generated_5515cc7a453fbe40>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T43_generated_5515cc7a453fbe40>::uninit();
            _4 = (&raw mut storage).cast::<u8>();
            _14 = _0.f1;
            _12 = _0.f0;
            _5 = T41_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _10 = f247_split_at(_5, _1);
            _4.cast::<T43_generated_5515cc7a453fbe40>().write(_10);
            _8 = 1usize;
            _14 = _4.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
            _12 = rt::non_null(_4.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
            _7 = T41_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _11 = f247_split_at(_7, _8);
            _3.cast::<T43_generated_5515cc7a453fbe40>().write(_11);
            _14 = _3.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
            _12 = rt::non_null(_3.cast::<*mut u8>().read());
            _9 = T41_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _2 = f531_to_mut_array(_9);
        }
    }
    return _2;
}

/// `std::collections::btree_map::shifting::take_all<usize, 1>`
#[inline(always)]
pub unsafe fn f489_take_all(mut _0: *mut u8) -> [T39_Slot; 1] {
    let mut _1: [T39_Slot; 1];
    let mut _2: *mut u8;
    _2 = _0;
    _1 = _2.cast::<[T39_Slot; 1]>().read();
    return _1;
}

/// `core::ops::impl-Drop-for-T-N::drop<core::slot::Slot<usize>, 1, impl core::slot::impl-Drop-for-Slot-T<usize>>`
pub unsafe fn f490_drop(mut _0: *mut u8) -> () {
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
    _3 = size_of::<T39_Slot>();
    _4 = 1usize;
    _6 = f104_drops_nothing();
    if _6 {
        return ();
    }
    'b0: {
        'l1: loop {
            _7 = _4 != 0usize;
            if _7 {
                _14 = _2;
                _8 = f40_drop(_14);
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
pub unsafe fn f491_move_from(mut _0: T41_RefSlice, mut _1: T41_RefSlice) -> () {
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
    _8 = size_of::<T39_Slot>();
    _7 = rt::Int::mul(_4, _8);
    _9 = rt::copy_bytes_nonoverlapping(_6, _5, _7);
    return ();
}

/// `core::slice::arrays::chunk_at_mut<core::slot::Slot<demos_follower::Place>, 1>`
#[inline]
pub unsafe fn f492_chunk_at_mut(mut _0: T41_RefSlice, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T41_RefSlice;
    let mut _7: T41_RefSlice;
    let mut _8: usize;
    let mut _9: T41_RefSlice;
    let mut _10: T43_generated_5515cc7a453fbe40;
    let mut _11: T43_generated_5515cc7a453fbe40;
    let mut _12: *mut u8;
    let mut _14: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T43_generated_5515cc7a453fbe40>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T43_generated_5515cc7a453fbe40>::uninit();
            _4 = (&raw mut storage).cast::<u8>();
            _14 = _0.f1;
            _12 = _0.f0;
            _5 = T41_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _10 = f422_split_at_mut(_5, _1);
            _4.cast::<T43_generated_5515cc7a453fbe40>().write(_10);
            _8 = 1usize;
            _14 = _4.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
            _12 = rt::non_null(_4.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
            _7 = T41_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _11 = f422_split_at_mut(_7, _8);
            _3.cast::<T43_generated_5515cc7a453fbe40>().write(_11);
            _14 = _3.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
            _12 = rt::non_null(_3.cast::<*mut u8>().read());
            _9 = T41_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _2 = f531_to_mut_array(_9);
        }
    }
    return _2;
}

/// `std::collections::btree_map::shifting::take_all<demos_follower::Place, 1>`
#[inline(always)]
pub unsafe fn f493_take_all(mut _0: *mut u8) -> [T40_Slot; 1] {
    let mut _1: [T40_Slot; 1];
    let mut _2: *mut u8;
    _2 = _0;
    _1 = _2.cast::<[T40_Slot; 1]>().read();
    return _1;
}

/// `core::ops::impl-Drop-for-T-N::drop<core::slot::Slot<demos_follower::Place>, 1, impl core::slot::impl-Drop-for-Slot-T<demos_follower::Place>>`
pub unsafe fn f494_drop(mut _0: *mut u8) -> () {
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
    _3 = size_of::<T40_Slot>();
    _4 = 1usize;
    _6 = f104_drops_nothing();
    if _6 {
        return ();
    }
    'b0: {
        'l1: loop {
            _7 = _4 != 0usize;
            if _7 {
                _14 = _2;
                _8 = f40_drop(_14);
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
pub unsafe fn f495_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: *mut u8;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T40_Slot>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _8 = _3.with_addr(_4);
    _2 = _8;
    return _2;
}

/// `core::slice::slots::move_from<demos_follower::Place>`
#[inline]
pub unsafe fn f496_move_from(mut _0: T41_RefSlice, mut _1: T41_RefSlice) -> () {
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
    _8 = size_of::<T40_Slot>();
    _7 = rt::Int::mul(_4, _8);
    _9 = rt::copy_bytes_nonoverlapping(_6, _5, _7);
    return ();
}

/// `alloc::vec::editing::impl-Vec-T-A::remove<std::collections::btree_map::node::Node<usize, demos_follower::Place>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::editing::impl-Vec-T-A::remove<std::collections::btree_map::node::Node<u64, usize>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f497_remove(mut _0: *mut u8, mut _1: usize, mut _2: T78_Location) -> T5_Node {
    let mut _3: T5_Node;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: T86_RefStr;
    let mut _8: *mut u8;
    let mut _9: T41_RefSlice;
    let mut _10: T67_generated_7f443bcd057b90f4;
    let mut _11: *mut u8;
    let mut _14: usize;
    _6 = _0;
    _5 = f68_len(_6);
    _4 = _5 <= _1;
    if _4 {
        _8 = S10_string_0.get();
        _14 = 19usize;
        _9 = T41_RefSlice { f0: rt::non_null_field(_8), f1: _14 };
        _7 = T86_RefStr { f0: _9 };
        _10 = f327_abort(_7, _2);
        rt::unreachable();
    }
    _11 = _0;
    _3 = f539_remove_at(_11, _1);
    return _3;
}

/// `std::collections::btree_map::node::impl-Node-K-V-2::merge<usize, demos_follower::Place, impl core::ops::impl-Drop-for-T<usize>, impl demos_follower::Place::impl-Drop>`
pub unsafe fn f498_merge(mut _0: *mut u8, mut _1: T46_generated_5515cc7a453fbe40, mut _2: T5_Node) -> () {
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T6_Row;
    let mut _6: T8_Vec;
    let mut _8: *mut u8;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _11: T46_generated_5515cc7a453fbe40;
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
            _9 = f71_len(_10);
            _11 = _1;
            _8 = _0;
            _12 = f214_insert_seldom(_8, _9, _11);
            _15 = _3;
            _14 = _0;
            _16 = f540_append(_14, _15);
            _19 = _4;
            _18 = _0.wrapping_add(const { rt::pick(12, 16) });
            _20 = f541_append(_18, _19);
            _21 = _4;
            _25 = f112_drop(_21);
            _21 = _3;
            _25 = f110_drop(_21);
        }
    }
    return ();
}

/// `core::cmp::scalars::impl-Ord-for-u64::cmp`
#[inline]
pub unsafe fn f499_cmp(mut _0: *mut u8, mut _1: *mut u8) -> T75_Ordering {
    let mut _2: T75_Ordering;
    let mut _3: u64;
    let mut _4: u64;
    let mut _5: T75_Ordering;
    let mut _6: T105_generated_5515cc7a453fbe40;
    let mut _7: u64;
    let mut _8: u64;
    let mut _9: bool;
    let mut _10: bool;
    _7 = _0.cast::<u64>().read();
    _8 = _1.cast::<u64>().read();
    _6 = T105_generated_5515cc7a453fbe40 { f0: _7, f1: _8 };
    _3 = _6.f0;
    _4 = _6.f1;
    _9 = _3 < _4;
    if _9 {
        _5 = T75_Ordering::v0();
    } else {
        _5 = T75_Ordering::v2();
    }
    _10 = _3 == _4;
    if _10 {
        _2 = T75_Ordering::v1();
    } else {
        _2 = _5;
    }
    return _2;
}

#[cfg(target_pointer_width = "32")]
pub use self::f268_size_of as f500_size_of;
#[cfg(target_pointer_width = "64")]
/// `core::mem::size_of<core::option::Option<u64>>`
#[inline]
pub unsafe fn f500_size_of() -> usize {
    let mut _0: usize;
    _0 = size_of::<T37_Option>();
    return _0;
}

#[cfg(target_pointer_width = "32")]
pub use self::f268_size_of as f501_size_of;
#[cfg(target_pointer_width = "64")]
/// `core::mem::size_of<core::option::Option<core::option::Option<u64>>>`
#[inline]
pub unsafe fn f501_size_of() -> usize {
    let mut _0: usize;
    _0 = size_of::<T106_Option>();
    return _0;
}

/// `std::collections::btree_map::block::impl-Block-K-V::new<u64, usize>`
#[inline]
pub unsafe fn f502_new(mut _0: usize) -> T7_Block {
    let mut _1: T7_Block;
    let mut _2: T7_Block;
    let mut _3: bool;
    let mut _4: T88_generated_5515cc7a453fbe40;
    let mut _5: bool;
    let mut _6: T67_generated_7f443bcd057b90f4;
    _4 = f369_try_new(_0);
    _2 = _4.f0;
    _3 = _4.f1;
    _5 = !_3;
    if _5 {
        _6 = f181_out_of_memory();
        rt::unreachable();
    }
    _1 = _2;
    return _1;
}

/// `std::collections::btree_map::room::reserve<u64, usize>`
#[inline(always)]
pub unsafe fn f503_reserve(mut _0: *mut u8, mut _1: *mut u8, mut _2: *mut u8, mut _3: *mut u8, mut _4: usize, mut _5: usize) -> () {
    let mut _6: bool;
    let mut _7: bool;
    let mut _9: *mut u8;
    let mut _11: *mut u8;
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    let mut _15: T67_generated_7f443bcd057b90f4;
    _14 = _3;
    _9 = _0;
    _11 = _1;
    _13 = _2;
    _7 = f240_try_reserve(_9, _11, _13, _14, _4, _5);
    _6 = !_7;
    if _6 {
        _15 = f181_out_of_memory();
        rt::unreachable();
    }
    return ();
}

/// `std::collections::btree_map::room::slide_column<u64>`
#[inline(never)]
pub unsafe fn f506_slide_column(mut _0: T41_RefSlice, mut _1: usize, mut _2: usize, mut _3: usize) -> () {
    let mut _4: T41_RefSlice;
    let mut _5: ();
    let mut _6: *mut u8;
    let mut _8: usize;
    _8 = _0.f1;
    _6 = _0.f0;
    _4 = T41_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _5 = f544_move_within(_4, _1, _2, _3);
    return ();
}

/// `std::collections::btree_map::room::move_column<u64>`
#[inline(never)]
pub unsafe fn f507_move_column(mut _0: T41_RefSlice, mut _1: T41_RefSlice) -> () {
    let mut _3: T41_RefSlice;
    let mut _4: T41_RefSlice;
    let mut _5: ();
    let mut _6: *mut u8;
    let mut _8: usize;
    _8 = _1.f1;
    _6 = _1.f0;
    _4 = T41_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _8 = _0.f1;
    _6 = _0.f0;
    _3 = T41_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _5 = f517_move_from(_3, _4);
    return ();
}

/// `core::slice::arrays::chunk_at_mut<core::slot::Slot<u64>, 16>`
#[inline]
pub unsafe fn f508_chunk_at_mut(mut _0: T41_RefSlice, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T41_RefSlice;
    let mut _7: T41_RefSlice;
    let mut _8: usize;
    let mut _9: T41_RefSlice;
    let mut _10: T43_generated_5515cc7a453fbe40;
    let mut _11: T43_generated_5515cc7a453fbe40;
    let mut _12: *mut u8;
    let mut _14: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T43_generated_5515cc7a453fbe40>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T43_generated_5515cc7a453fbe40>::uninit();
            _4 = (&raw mut storage).cast::<u8>();
            _14 = _0.f1;
            _12 = _0.f0;
            _5 = T41_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _10 = f284_split_at(_5, _1);
            _4.cast::<T43_generated_5515cc7a453fbe40>().write(_10);
            _8 = 16usize;
            _14 = _4.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
            _12 = rt::non_null(_4.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
            _7 = T41_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _11 = f284_split_at(_7, _8);
            _3.cast::<T43_generated_5515cc7a453fbe40>().write(_11);
            _14 = _3.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
            _12 = rt::non_null(_3.cast::<*mut u8>().read());
            _9 = T41_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _2 = f531_to_mut_array(_9);
        }
    }
    return _2;
}

/// `std::collections::btree_map::shifting::take_all<u64, 16>`
#[inline(always)]
pub unsafe fn f509_take_all(mut _0: *mut u8) -> [T48_Slot; 16] {
    let mut _1: [T48_Slot; 16];
    let mut _2: *mut u8;
    _2 = _0;
    _1 = _2.cast::<[T48_Slot; 16]>().read();
    return _1;
}

/// `core::ops::impl-Drop-for-T-N::drop<core::slot::Slot<u64>, 16, impl core::slot::impl-Drop-for-Slot-T<u64>>`
pub unsafe fn f510_drop(mut _0: *mut u8) -> () {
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
    _3 = size_of::<T48_Slot>();
    _4 = 16usize;
    _6 = f104_drops_nothing();
    if _6 {
        return ();
    }
    'b0: {
        'l1: loop {
            _7 = _4 != 0usize;
            if _7 {
                _14 = _2;
                _8 = f40_drop(_14);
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
pub unsafe fn f511_against(mut _0: *mut u8, mut _1: *mut u8) -> T75_Ordering {
    let mut _2: T75_Ordering;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    _3 = _0;
    _4 = f73_get(_1);
    _2 = f549_cmp_at(_3, _4);
    return _2;
}

/// `std::collections::btree_map::search::quarter<u64, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<u64, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>>>`
#[inline(always)]
pub unsafe fn f512_quarter(mut _0: T41_RefSlice, mut _1: usize, mut _2: usize, mut _3: T7_Block) -> usize {
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: T41_RefSlice;
    let mut _8: usize;
    let mut _9: T41_RefSlice;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: T41_RefSlice;
    let mut _13: usize;
    let mut _14: usize;
    let mut _15: *mut u8;
    let mut _17: usize;
    _17 = _0.f1;
    _15 = _0.f0;
    _7 = T41_RefSlice { f0: rt::non_null_field(_15), f1: _17 };
    _8 = rt::Int::add(_1, _2);
    _5 = f513_pick(_7, _1, _8, _3);
    _17 = _0.f1;
    _15 = _0.f0;
    _9 = T41_RefSlice { f0: rt::non_null_field(_15), f1: _17 };
    _11 = rt::Int::mul(2usize, _2);
    _10 = rt::Int::add(_1, _11);
    _6 = f513_pick(_9, _5, _10, _3);
    _17 = _0.f1;
    _15 = _0.f0;
    _12 = T41_RefSlice { f0: rt::non_null_field(_15), f1: _17 };
    _14 = rt::Int::mul(3usize, _2);
    _13 = rt::Int::add(_1, _14);
    _4 = f513_pick(_12, _6, _13, _3);
    return _4;
}

/// `std::collections::btree_map::search::pick<u64, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<u64, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<u64, impl core::cmp::scalars::impl-Ord-for-u64>>>`
#[inline(always)]
pub unsafe fn f513_pick(mut _0: T41_RefSlice, mut _1: usize, mut _2: usize, mut _3: T7_Block) -> usize {
    let mut _4: usize;
    let mut _5: bool;
    let mut _6: T75_Ordering;
    let mut _7: T41_RefSlice;
    let mut _8: *mut u8;
    let mut _10: usize;
    _10 = _0.f1;
    _8 = _0.f0;
    _7 = T41_RefSlice { f0: rt::non_null_field(_8), f1: _10 };
    _6 = f375_probe(_7, _2, _3);
    _5 = f257_is_lt(_6);
    if _5 {
        _4 = _1;
    } else {
        _4 = _2;
    }
    return _4;
}

/// `core::slice::arrays::chunk_at_mut<core::slot::Slot<u64>, 1>`
#[inline]
pub unsafe fn f514_chunk_at_mut(mut _0: T41_RefSlice, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T41_RefSlice;
    let mut _7: T41_RefSlice;
    let mut _8: usize;
    let mut _9: T41_RefSlice;
    let mut _10: T43_generated_5515cc7a453fbe40;
    let mut _11: T43_generated_5515cc7a453fbe40;
    let mut _12: *mut u8;
    let mut _14: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T43_generated_5515cc7a453fbe40>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T43_generated_5515cc7a453fbe40>::uninit();
            _4 = (&raw mut storage).cast::<u8>();
            _14 = _0.f1;
            _12 = _0.f0;
            _5 = T41_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _10 = f284_split_at(_5, _1);
            _4.cast::<T43_generated_5515cc7a453fbe40>().write(_10);
            _8 = 1usize;
            _14 = _4.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
            _12 = rt::non_null(_4.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
            _7 = T41_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _11 = f284_split_at(_7, _8);
            _3.cast::<T43_generated_5515cc7a453fbe40>().write(_11);
            _14 = _3.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
            _12 = rt::non_null(_3.cast::<*mut u8>().read());
            _9 = T41_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _2 = f531_to_mut_array(_9);
        }
    }
    return _2;
}

/// `std::collections::btree_map::shifting::take_all<u64, 1>`
#[inline(always)]
pub unsafe fn f515_take_all(mut _0: *mut u8) -> [T48_Slot; 1] {
    let mut _1: [T48_Slot; 1];
    let mut _2: *mut u8;
    _2 = _0;
    _1 = _2.cast::<[T48_Slot; 1]>().read();
    return _1;
}

/// `core::ops::impl-Drop-for-T-N::drop<core::slot::Slot<u64>, 1, impl core::slot::impl-Drop-for-Slot-T<u64>>`
pub unsafe fn f516_drop(mut _0: *mut u8) -> () {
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
    _3 = size_of::<T48_Slot>();
    _4 = 1usize;
    _6 = f104_drops_nothing();
    if _6 {
        return ();
    }
    'b0: {
        'l1: loop {
            _7 = _4 != 0usize;
            if _7 {
                _14 = _2;
                _8 = f40_drop(_14);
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
pub unsafe fn f517_move_from(mut _0: T41_RefSlice, mut _1: T41_RefSlice) -> () {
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
    _8 = size_of::<T48_Slot>();
    _7 = rt::Int::mul(_4, _8);
    _9 = rt::copy_bytes_nonoverlapping(_6, _5, _7);
    return ();
}

/// `std::collections::btree_map::node::impl-Node-K-V-2::merge<u64, usize, impl core::ops::impl-Drop-for-T<u64>, impl core::ops::impl-Drop-for-T<usize>>`
pub unsafe fn f519_merge(mut _0: *mut u8, mut _1: T32_generated_5515cc7a453fbe40, mut _2: T5_Node) -> () {
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T6_Row;
    let mut _6: T8_Vec;
    let mut _8: *mut u8;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _11: T32_generated_5515cc7a453fbe40;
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
            _9 = f71_len(_10);
            _11 = _1;
            _8 = _0;
            _12 = f233_insert_seldom(_8, _9, _11);
            _15 = _3;
            _14 = _0;
            _16 = f552_append(_14, _15);
            _19 = _4;
            _18 = _0.wrapping_add(const { rt::pick(12, 16) });
            _20 = f541_append(_18, _19);
            _21 = _4;
            _25 = f120_drop(_21);
            _21 = _3;
            _25 = f118_drop(_21);
        }
    }
    return ();
}

/// `alloc::alloc::checked_size<std::collections::btree_map::node::Node<usize, demos_follower::Place>>`
/// `alloc::alloc::checked_size<std::collections::btree_map::node::Node<u64, usize>>`
pub unsafe fn f520_checked_size(mut _0: usize) -> usize {
    let mut _1: usize;
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: T67_generated_7f443bcd057b90f4;
    let mut _5: usize;
    _3 = f554_max_count();
    _2 = _0 > _3;
    if _2 {
        _4 = f181_out_of_memory();
        rt::unreachable();
    }
    _5 = size_of::<T5_Node>();
    _1 = rt::Int::mul(_0, _5);
    return _1;
}

/// `alloc::alloc::allocate_bytes`
#[inline]
pub unsafe fn f521_allocate_bytes(mut _0: usize, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T91_Result;
    let mut _6: *mut u8;
    let mut _7: T67_generated_7f443bcd057b90f4;
    let mut _11: u32;
    _4 = S0_LEDGER.get();
    _3 = _4;
    _5 = f477_take(_0, _1);
    _11 = rt::Enum::variant_of(&_5);
    match _11 as u32 {
        0 => {
            _6 = rt::field::<_, *mut u8>(&_5, 0, const { rt::pick(4, 8) });
            _2 = _6;
        }
        1 => {
            _7 = f181_out_of_memory();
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
pub unsafe fn f522_copy_nonoverlapping(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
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
pub unsafe fn f523_to_le_bytes(mut _0: u64) -> [u8; 8] {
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
        _5 = f555_store_u64(_6, _0);
        _4 = _5 == 1u16;
        if _4 {
            _1 = _2.cast::<[u8; 8]>().read();
        } else {
            _1 = f556_scatter(_0);
        }
    }
    return _1;
}

/// `core::slice::element<u8>`
#[inline]
pub unsafe fn f524_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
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
pub unsafe fn f525_checked_add(mut _0: usize, mut _1: usize) -> T0_Option {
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
pub unsafe fn f526_saturating_add(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize;
    _2 = _0.saturating_add(_1);
    return _2;
}

/// `alloc::alloc::resize`
#[inline]
pub unsafe fn f527_resize(mut _0: *mut u8, mut _1: usize, mut _2: usize, mut _3: usize) -> T91_Result {
    let mut _4: T91_Result;
    let mut _5: bool;
    let mut _6: T91_Result;
    _5 = _1 == 0usize;
    if _5 {
        _6 = f477_take(_2, _3);
        return _6;
    }
    _4 = f557_extern_reallocate(_0, _1, _2, _3);
    return _4;
}

/// `global::extern-allocate`
#[inline(always)]
pub unsafe fn f528_extern_allocate(mut _0: usize, mut _1: usize) -> T91_Result {
    let mut _2: T91_Result;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    _4 = S3_HEAP.get();
    _3 = _4;
    _2 = f558_allocate(_3, _0, _1);
    return _2;
}

/// `core::slice::slots::move_within<usize>`
#[inline]
pub unsafe fn f529_move_within(mut _0: T41_RefSlice, mut _1: usize, mut _2: usize, mut _3: usize) -> () {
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
    _5 = size_of::<T39_Slot>();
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
pub unsafe fn f530_move_within(mut _0: T41_RefSlice, mut _1: usize, mut _2: usize, mut _3: usize) -> () {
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
    _5 = size_of::<T40_Slot>();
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
pub unsafe fn f531_to_mut_array(mut _0: T41_RefSlice) -> *mut u8 {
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
pub unsafe fn f539_remove_at(mut _0: *mut u8, mut _1: usize) -> T5_Node {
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
    _6 = f98_slot(_9, _1);
    _10 = _6;
    _7 = _10.cast::<T5_Node>().read();
    _13 = rt::non_null(_3.cast::<*mut u8>().read());
    _14 = rt::Int::add(_1, 1usize);
    _12 = f98_slot(_13, _14);
    _11 = _12;
    _15 = rt::Int::sub(_5, _1);
    _16 = f403_copy(_11, _6, _15);
    _3.wrapping_add(const { rt::pick(8, 16) }).cast::<usize>().write(_5);
    _2 = _7;
    return _2;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::append<usize, demos_follower::Place>`
pub unsafe fn f540_append(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: ();
    _4 = _0;
    _3 = _1;
    _5 = f394_move_tail(_3, 0usize, _4);
    return ();
}

/// `alloc::vec::editing::impl-Vec-T-A::append<std::collections::btree_map::node::Node<usize, demos_follower::Place>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::editing::impl-Vec-T-A::append<std::collections::btree_map::node::Node<u64, usize>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f541_append(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: ();
    _4 = _0;
    _3 = _1;
    _5 = f396_move_tail(_3, 0usize, _4);
    return ();
}

/// `core::slice::slots::move_within<u64>`
#[inline]
pub unsafe fn f544_move_within(mut _0: T41_RefSlice, mut _1: usize, mut _2: usize, mut _3: usize) -> () {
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
    _5 = size_of::<T48_Slot>();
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
pub unsafe fn f549_cmp_at(mut _0: *mut u8, mut _1: *mut u8) -> T75_Ordering {
    let mut _2: T75_Ordering;
    _2 = f499_cmp(_0, _1);
    return _2;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::append<u64, usize>`
pub unsafe fn f552_append(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: ();
    _4 = _0;
    _3 = _1;
    _5 = f434_move_tail(_3, 0usize, _4);
    return ();
}

/// `alloc::alloc::max_count<std::collections::btree_map::node::Node<usize, demos_follower::Place>>`
/// `alloc::alloc::max_count<std::collections::btree_map::node::Node<u64, usize>>`
#[inline]
pub unsafe fn f554_max_count() -> usize {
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
pub unsafe fn f555_store_u64(mut _0: *mut u8, mut _1: u64) -> u16 {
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
pub unsafe fn f556_scatter(mut _0: u64) -> [u8; 8] {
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
pub unsafe fn f557_extern_reallocate(mut _0: *mut u8, mut _1: usize, mut _2: usize, mut _3: usize) -> T91_Result {
    let mut _4: T91_Result;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    _6 = S3_HEAP.get();
    _5 = _6;
    _4 = f560_reallocate(_5, _0, _1, _2, _3);
    return _4;
}

/// `heap::alloc::impl-Allocator-for-Heap::allocate`
pub unsafe fn f558_allocate(_: *mut u8, a: usize, b: usize, ) -> T91_Result {
    let block = rt::allocate(a, b, false);
    if block.is_null() { T91_Result::v1(rt::zeroed()) } else { T91_Result::v0(block) }
}

/// `heap::alloc::impl-Allocator-for-Heap::reallocate`
pub unsafe fn f560_reallocate(_: *mut u8, a: *mut u8, b: usize, c: usize, d: usize, ) -> T91_Result {
    let block = rt::reallocate(a, b, c, d);
    if block.is_null() { T91_Result::v1(rt::zeroed()) } else { T91_Result::v0(block) }
}

