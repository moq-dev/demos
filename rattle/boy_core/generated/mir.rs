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

/// `boy_core::playback::Track`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T0_Track(rt::Blob<{ 1 }, { 1 }, false>);
const _: () = { rt::check_layout::<T0_Track>(1, 1); };

impl T0_Track {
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

impl rt::Enum for T0_Track {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 0 => 0, 1 => 1, 2 => 2, 3 => 3, _ => rt::unreachable() }
    }
}

/// `boy_core::playback::Wake`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T1_Wake(rt::Blob<{ 1 }, { 1 }, false>);
const _: () = { rt::check_layout::<T1_Wake>(1, 1); };

impl T1_Wake {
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

impl rt::Enum for T1_Wake {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 0 => 0, 1 => 1, 2 => 2, _ => rt::unreachable() }
    }
}

/// `core::option::Option<u64>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T2_Option(rt::Blob<{ const { rt::pick_layout(4, 8, 8) } }, { const { rt::pick_layout(3, 2, 2) } }, false>);
const _: () = { rt::check_layout::<T2_Option>(const { rt::pick_layout(12, 16, 16) }, const { rt::pick_layout(4, 8, 8) }); };

impl T2_Option {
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

impl rt::Enum for T2_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { if const { align_of::<u64>() == 4 } { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, false) { 0 => 0, 1 => 1, _ => rt::unreachable() } } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `core::slice::RefSlice<u8>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T4_RefSlice {
    pub f0: *mut u8,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T4_RefSlice>(const { rt::pick(8, 16) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T4_RefSlice, f0) == 0); assert!(core::mem::offset_of!(T4_RefSlice, f1) == const { rt::pick(4, 8) }); };

/// `core::str::RefStr`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T3_RefStr {
    pub f0: T4_RefSlice,
}
const _: () = { rt::check_layout::<T3_RefStr>(const { rt::pick(8, 16) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T3_RefStr, f0) == 0); };

/// `core::option::Option<u32>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T5_Option(rt::Blob<{ 4 }, { 2 }, false>);
const _: () = { rt::check_layout::<T5_Option>(8, 4); };

impl T5_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 4, 0, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: u32) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 1, true);
        it
    }

}

impl rt::Enum for T5_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 4, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `boy_core::input::Echo`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T7_Echo {
    pub f1: u64,
    pub f0: u32,
}
const _: () = { rt::check_layout::<T7_Echo>(const { rt::pick_layout(12, 16, 16) }, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T7_Echo, f1) == 0); assert!(core::mem::offset_of!(T7_Echo, f0) == 8); };

/// `core::option::Option<boy_core::input::Echo>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T6_Option(rt::Blob<{ const { rt::pick_layout(4, 8, 8) } }, { const { rt::pick_layout(4, 3, 3) } }, false>);
const _: () = { rt::check_layout::<T6_Option>(const { rt::pick_layout(16, 24, 24) }, const { rt::pick_layout(4, 8, 8) }); };

impl T6_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { align_of::<u64>() == 4 } { rt::put_tag(start, 0, 4, 0, true); } else { rt::put_tag(start, 0, 8, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T7_Echo) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { align_of::<u64>() == 4 } { rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 1, true); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 1, true); }
        it
    }

}

impl rt::Enum for T6_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { if const { align_of::<u64>() == 4 } { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, false) { 0 => 0, 1 => 1, _ => rt::unreachable() } } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `alloc::vec::Header<generated_5515cc7a453fbe40<std::string::String, f64>>`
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

/// `alloc::vec::Vec<generated_5515cc7a453fbe40<std::string::String, f64>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T8_Vec {
    pub f0: T9_Header,
    pub f1: T10_Global,
}
const _: () = { rt::check_layout::<T8_Vec>(const { rt::pick(12, 24) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T8_Vec, f0) == 0); assert!(core::mem::offset_of!(T8_Vec, f1) == const { rt::pick(12, 24) }); };

/// `std::string::String`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T12_String {
    pub f0: T8_Vec,
}
const _: () = { rt::check_layout::<T12_String>(const { rt::pick(12, 24) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T12_String, f0) == 0); };

/// `generated_5515cc7a453fbe40<std::string::String, f64>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T11_generated_5515cc7a453fbe40 {
    pub f0: T12_String,
    pub f1: f64,
}
const _: () = { rt::check_layout::<T11_generated_5515cc7a453fbe40>(const { rt::pick_layout(20, 24, 32) }, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T11_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T11_generated_5515cc7a453fbe40, f1) == const { rt::pick_layout(12, 16, 24) }); };

/// `core::option::Option<u128>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T16_Option(rt::Blob<{ 16 }, { 2 }, false>);
const _: () = { rt::check_layout::<T16_Option>(32, 16); };

impl T16_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 8, 0, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: u128) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 16, f0); rt::put_tag(start, 0, 8, 1, true);
        it
    }

}

impl rt::Enum for T16_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { match rt::tag(start, 0, 8, false) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `boy_core::input::Stages`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T15_Stages {
    pub f0: T16_Option,
    pub f1: T16_Option,
    pub f2: T16_Option,
}
const _: () = { rt::check_layout::<T15_Stages>(96, 16); assert!(core::mem::offset_of!(T15_Stages, f0) == 0); assert!(core::mem::offset_of!(T15_Stages, f1) == 32); assert!(core::mem::offset_of!(T15_Stages, f2) == 64); };

/// `boy_core::input::Buttons`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T21_Buttons {
    pub f0: u8,
    pub f1: u8,
    pub f2: T15_Stages,
    pub f3: T6_Option,
}
const _: () = { rt::check_layout::<T21_Buttons>(const { rt::pick_layout(128, 144, 144) }, 16); assert!(core::mem::offset_of!(T21_Buttons, f0) == 0); assert!(core::mem::offset_of!(T21_Buttons, f1) == 1); assert!(core::mem::offset_of!(T21_Buttons, f2) == 16); assert!(core::mem::offset_of!(T21_Buttons, f3) == 112); };

/// `core::option::Option<boy_core::input::Buttons>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T20_Option(rt::Blob<{ 16 }, { const { rt::pick_layout(8, 9, 9) } }, false>);
const _: () = { rt::check_layout::<T20_Option>(const { rt::pick_layout(128, 144, 144) }, 16); };

impl T20_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 16, 8, 2, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T21_Buttons) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T20_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { match rt::tag(start, 16, 8, false) { 2 => 0, _ => 1 } } else { match rt::tag(start, 16, 8, is_aligned) { 2 => 0, _ => 1 } }
    }
}

/// `boy_core::input::Change`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T19_Change {
    pub f1: T20_Option,
    pub f0: bool,
    pub f2: bool,
}
const _: () = { rt::check_layout::<T19_Change>(const { rt::pick_layout(144, 160, 160) }, 16); assert!(core::mem::offset_of!(T19_Change, f1) == 0); assert!(core::mem::offset_of!(T19_Change, f0) == const { rt::pick_layout(128, 144, 144) }); assert!(core::mem::offset_of!(T19_Change, f2) == const { rt::pick_layout(129, 145, 145) }); };

/// `generated_5515cc7a453fbe40<std::string::String, boy_core::input::Change>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T18_generated_5515cc7a453fbe40 {
    pub f0: T12_String,
    pub f1: T19_Change,
}
const _: () = { rt::check_layout::<T18_generated_5515cc7a453fbe40>(const { rt::pick_layout(160, 176, 192) }, 16); assert!(core::mem::offset_of!(T18_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T18_generated_5515cc7a453fbe40, f1) == const { rt::pick(16, 32) }); };

/// `core::option::Option<generated_5515cc7a453fbe40<std::string::String, boy_core::input::Change>>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T17_Option(rt::Blob<{ 16 }, { const { rt::pick_layout(10, 11, 12) } }, true>);
const _: () = { rt::check_layout::<T17_Option>(const { rt::pick_layout(160, 176, 192) }, 16); };

impl T17_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { size_of::<usize>() == 4 } { rt::put_tag(start, 32, 8, 18446744073709551615, true); } else { rt::put_tag(start, 48, 8, 18446744073709551615, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T18_generated_5515cc7a453fbe40) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T17_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { match rt::tag(start, 32, 8, false) { 18446744073709551615 => 0, _ => 1 } } else { match rt::tag(start, 48, 8, is_aligned) { 18446744073709551615 => 0, _ => 1 } }
    }
}

/// `std::collections::btree_map::block::Block<std::string::String, boy_core::input::Change>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T30_Block {
    pub f0: *mut u8,
}
const _: () = { rt::check_layout::<T30_Block>(const { rt::pick(4, 8) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T30_Block, f0) == 0); };

/// `std::collections::btree_map::row::Row<std::string::String, boy_core::input::Change>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T29_Row {
    pub f0: T30_Block,
    pub f1: u16,
    pub f2: u16,
    pub f3: u16,
    pub f4: u16,
}
const _: () = { rt::check_layout::<T29_Row>(const { rt::pick(12, 16) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T29_Row, f0) == 0); assert!(core::mem::offset_of!(T29_Row, f1) == const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T29_Row, f2) == const { rt::pick(6, 10) }); assert!(core::mem::offset_of!(T29_Row, f3) == const { rt::pick(8, 12) }); assert!(core::mem::offset_of!(T29_Row, f4) == const { rt::pick(10, 14) }); };

/// `std::collections::btree_map::node::Node<std::string::String, boy_core::input::Change>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T28_Node {
    pub f0: T29_Row,
    pub f1: T8_Vec,
}
const _: () = { rt::check_layout::<T28_Node>(const { rt::pick(24, 40) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T28_Node, f0) == 0); assert!(core::mem::offset_of!(T28_Node, f1) == const { rt::pick(12, 16) }); };

/// `std::collections::btree_map::search::Trend`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T33_Trend {
    pub f0: u16,
}
const _: () = { rt::check_layout::<T33_Trend>(2, 2); assert!(core::mem::offset_of!(T33_Trend, f0) == 0); };

/// `std::collections::btree_map::raw::RawMap<std::string::String, boy_core::input::Change>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T27_RawMap {
    pub f0: T28_Node,
    pub f1: usize,
    pub f2: T33_Trend,
    pub f3: T33_Trend,
}
const _: () = { rt::check_layout::<T27_RawMap>(const { rt::pick(32, 56) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T27_RawMap, f0) == 0); assert!(core::mem::offset_of!(T27_RawMap, f1) == const { rt::pick(24, 40) }); assert!(core::mem::offset_of!(T27_RawMap, f2) == const { rt::pick(28, 48) }); assert!(core::mem::offset_of!(T27_RawMap, f3) == const { rt::pick(30, 50) }); };

/// `std::collections::btree_map::sorted::Sorted<std::string::String, boy_core::input::Change, impl std::string::impl-Ord-for-String>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T26_Sorted {
    pub f0: T27_RawMap,
}
const _: () = { rt::check_layout::<T26_Sorted>(const { rt::pick(32, 56) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T26_Sorted, f0) == 0); };

/// `std::collections::btree_map::BTreeMap<std::string::String, boy_core::input::Change, impl std::string::impl-Ord-for-String>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T25_BTreeMap {
    pub f0: T26_Sorted,
}
const _: () = { rt::check_layout::<T25_BTreeMap>(const { rt::pick(32, 56) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T25_BTreeMap, f0) == 0); };

/// `boy_core::input::Batch`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T24_Batch {
    pub f0: T25_BTreeMap,
}
const _: () = { rt::check_layout::<T24_Batch>(const { rt::pick(32, 56) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T24_Batch, f0) == 0); };

/// `core::option::Option<boy_core::input::Batch>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T23_Option(rt::Blob<{ const { rt::pick(4, 8) } }, { const { rt::pick(8, 7) } }, true>);
const _: () = { rt::check_layout::<T23_Option>(const { rt::pick(32, 56) }, const { rt::pick(4, 8) }); };

impl T23_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { size_of::<usize>() == 4 } { rt::put_tag(start, 0, 4, 0, true); } else { rt::put_tag(start, 0, 8, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T24_Batch) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T23_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, _ => 1 } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, _ => 1 } }
    }
}

/// `boy_core::input::Queue`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T22_Queue {
    pub f0: T23_Option,
}
const _: () = { rt::check_layout::<T22_Queue>(const { rt::pick(32, 56) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T22_Queue, f0) == 0); };

/// `boy_core::input::Command`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T34_Command(rt::Blob<{ 16 }, { const { rt::pick_layout(8, 9, 9) } }, false>);
const _: () = { rt::check_layout::<T34_Command>(const { rt::pick_layout(128, 144, 144) }, 16); };

impl T34_Command {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 16, 8, 2, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 16, 8, 3, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v2(f0: T21_Buttons) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T34_Command {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { match rt::tag(start, 16, 8, false) { 2 => 0, 3 => 1, _ => 2 } } else { match rt::tag(start, 16, 8, is_aligned) { 2 => 0, 3 => 1, _ => 2 } }
    }
}

/// `boy_core::stats::Stats`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T37_Stats {
    pub f0: u64,
    pub f1: u64,
    pub f2: u64,
    pub f3: u64,
    pub f4: u64,
}
const _: () = { rt::check_layout::<T37_Stats>(40, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T37_Stats, f0) == 0); assert!(core::mem::offset_of!(T37_Stats, f1) == 8); assert!(core::mem::offset_of!(T37_Stats, f2) == 16); assert!(core::mem::offset_of!(T37_Stats, f3) == 24); assert!(core::mem::offset_of!(T37_Stats, f4) == 32); };

/// `boy_core::stats::Report`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T38_Report {
    pub f0: u64,
    pub f1: u64,
    pub f2: u64,
    pub f3: u64,
}
const _: () = { rt::check_layout::<T38_Report>(32, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T38_Report, f0) == 0); assert!(core::mem::offset_of!(T38_Report, f1) == 8); assert!(core::mem::offset_of!(T38_Report, f2) == 16); assert!(core::mem::offset_of!(T38_Report, f3) == 24); };

/// `boy_core::anarchy::Tally`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T39_Tally {
    pub f0: u64,
    pub f1: u64,
}
const _: () = { rt::check_layout::<T39_Tally>(16, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T39_Tally, f0) == 0); assert!(core::mem::offset_of!(T39_Tally, f1) == 8); };

/// `boy_core::anarchy::Crowd`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T40_Crowd {
    pub f0: u8,
    pub f1: T25_BTreeMap,
    pub f2: T25_BTreeMap,
    pub f3: T2_Option,
}
const _: () = { rt::check_layout::<T40_Crowd>(const { rt::pick_layout(80, 88, 136) }, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T40_Crowd, f0) == 0); assert!(core::mem::offset_of!(T40_Crowd, f1) == const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T40_Crowd, f2) == const { rt::pick(36, 64) }); assert!(core::mem::offset_of!(T40_Crowd, f3) == const { rt::pick_layout(68, 72, 120) }); };

/// `core::option::Option<u8>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T57_Option(rt::TwoBytes);
const _: () = { rt::check_layout::<T57_Option>(2, 1); };

impl T57_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 0, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: u8) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 1, f0); rt::put_tag(start, 0, 1, 1, true);
        it
    }

}

impl rt::Enum for T57_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `boy_core::anarchy::Player`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T61_Player {
    pub f0: T21_Buttons,
    pub a1: [rt::Aligned16<()>; 0],
    pub f1: u128,
    pub a2: [rt::Aligned16<()>; 0],
    pub f2: u128,
}
const _: () = { rt::check_layout::<T61_Player>(const { rt::pick_layout(160, 176, 176) }, 16); assert!(core::mem::offset_of!(T61_Player, f0) == 0); assert!(core::mem::offset_of!(T61_Player, f1) == const { rt::pick_layout(128, 144, 144) }); assert!(core::mem::offset_of!(T61_Player, f2) == const { rt::pick_layout(144, 160, 160) }); };

/// `generated_5515cc7a453fbe40<std::string::String, boy_core::anarchy::Player>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T60_generated_5515cc7a453fbe40 {
    pub f0: T12_String,
    pub f1: T61_Player,
}
const _: () = { rt::check_layout::<T60_generated_5515cc7a453fbe40>(const { rt::pick_layout(176, 192, 208) }, 16); assert!(core::mem::offset_of!(T60_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T60_generated_5515cc7a453fbe40, f1) == const { rt::pick(16, 32) }); };

/// `boy_core::status::Label`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T62_Label(rt::Blob<{ 1 }, { 1 }, false>);
const _: () = { rt::check_layout::<T62_Label>(1, 1); };

impl T62_Label {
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

    #[inline(always)]
    pub const unsafe fn v4() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 4, true);
        it
    }

}

impl rt::Enum for T62_Label {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 0 => 0, 1 => 1, 2 => 2, 3 => 3, 4 => 4, _ => rt::unreachable() }
    }
}

/// `boy_core::status::Component`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T63_Component {
    pub f1: u32,
    pub f0: T62_Label,
}
const _: () = { rt::check_layout::<T63_Component>(8, 4); assert!(core::mem::offset_of!(T63_Component, f1) == 0); assert!(core::mem::offset_of!(T63_Component, f0) == 4); };

/// `generated_5515cc7a453fbe40<bool, bool>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T64_generated_5515cc7a453fbe40 {
    pub f0: bool,
    pub f1: bool,
}
const _: () = { rt::check_layout::<T64_generated_5515cc7a453fbe40>(2, 1); assert!(core::mem::offset_of!(T64_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T64_generated_5515cc7a453fbe40, f1) == 1); };

/// `generated_5515cc7a453fbe40<core::option::Option<u64>, core::option::Option<u64>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T65_generated_5515cc7a453fbe40 {
    pub f0: T2_Option,
    pub f1: T2_Option,
}
const _: () = { rt::check_layout::<T65_generated_5515cc7a453fbe40>(const { rt::pick_layout(24, 32, 32) }, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T65_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T65_generated_5515cc7a453fbe40, f1) == const { rt::pick_layout(12, 16, 16) }); };

/// `core::option::Option<core::option::Option<u128>>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T66_Option(rt::Blob<{ 16 }, { 2 }, false>);
const _: () = { rt::check_layout::<T66_Option>(32, 16); };

impl T66_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 8, 2, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T16_Option) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T66_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { match rt::tag(start, 0, 8, false) { 2 => 0, _ => 1 } } else { match rt::tag(start, 0, 8, is_aligned) { 2 => 0, _ => 1 } }
    }
}

/// `alloc::vec::into_iter::IntoIter<generated_5515cc7a453fbe40<std::string::String, f64>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T67_IntoIter {
    pub f0: T8_Vec,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T67_IntoIter>(const { rt::pick(16, 32) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T67_IntoIter, f0) == 0); assert!(core::mem::offset_of!(T67_IntoIter, f1) == const { rt::pick(12, 24) }); };

/// `core::option::Option<generated_5515cc7a453fbe40<std::string::String, f64>>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T70_Option(rt::Blob<{ const { rt::pick_layout(4, 8, 8) } }, { const { rt::pick_layout(5, 3, 4) } }, true>);
const _: () = { rt::check_layout::<T70_Option>(const { rt::pick_layout(20, 24, 32) }, const { rt::pick_layout(4, 8, 8) }); };

impl T70_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { size_of::<usize>() == 4 } { rt::put_tag(start, 0, 4, 0, true); } else { rt::put_tag(start, 0, 8, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T11_generated_5515cc7a453fbe40) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T70_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, _ => 1 } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, _ => 1 } }
    }
}

/// `std::collections::btree_map::position::Position`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T73_Position {
    pub f0: u64,
}
const _: () = { rt::check_layout::<T73_Position>(8, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T73_Position, f0) == 0); };

/// `std::collections::btree_map::entry::VacantEntry<std::string::String, boy_core::input::Change, impl std::string::impl-Ord-for-String>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T72_VacantEntry {
    pub f0: *mut u8,
    pub f1: T12_String,
    pub f2: T73_Position,
}
const _: () = { rt::check_layout::<T72_VacantEntry>(const { rt::pick(24, 40) }, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T72_VacantEntry, f0) == 0); assert!(core::mem::offset_of!(T72_VacantEntry, f1) == const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T72_VacantEntry, f2) == const { rt::pick(16, 32) }); };

/// `std::collections::focus::Focus<std::collections::btree_map::sorted::Sorted<std::string::String, boy_core::input::Change, impl std::string::impl-Ord-for-String>, std::string::String, boy_core::input::Change>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T75_Focus {
    pub f0: *mut u8,
    pub f1: *mut u8,
    pub f2: *mut u8,
}
const _: () = { rt::check_layout::<T75_Focus>(const { rt::pick(12, 24) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T75_Focus, f0) == 0); assert!(core::mem::offset_of!(T75_Focus, f1) == const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T75_Focus, f2) == const { rt::pick(8, 16) }); };

/// `std::collections::btree_map::methods::Place`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T76_Place(rt::Blob<{ const { rt::pick_layout(4, 8, 8) } }, { const { rt::pick_layout(3, 2, 2) } }, false>);
const _: () = { rt::check_layout::<T76_Place>(const { rt::pick_layout(12, 16, 16) }, const { rt::pick_layout(4, 8, 8) }); };

impl T76_Place {
    #[inline(always)]
    pub const unsafe fn v0(f0: bool) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 1, f0); rt::put_tag(start, 0, 1, 0, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T73_Position) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { align_of::<u64>() == 4 } { rt::put(start, 4, f0); rt::put_tag(start, 0, 1, 1, true); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 1, 1, true); }
        it
    }

}

impl rt::Enum for T76_Place {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `std::collections::btree_map::entry::OccupiedEntry<std::string::String, boy_core::input::Change, impl std::string::impl-Ord-for-String>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T74_OccupiedEntry {
    pub f0: T75_Focus,
    pub f1: T76_Place,
}
const _: () = { rt::check_layout::<T74_OccupiedEntry>(const { rt::pick_layout(24, 32, 40) }, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T74_OccupiedEntry, f0) == 0); assert!(core::mem::offset_of!(T74_OccupiedEntry, f1) == const { rt::pick_layout(12, 16, 24) }); };

/// `std::collections::btree_map::entry::Entry<std::string::String, boy_core::input::Change, impl std::string::impl-Ord-for-String>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T71_Entry(rt::Blob<{ const { rt::pick_layout(4, 8, 8) } }, { const { rt::pick_layout(7, 5, 6) } }, true>);
const _: () = { rt::check_layout::<T71_Entry>(const { rt::pick_layout(28, 40, 48) }, const { rt::pick_layout(4, 8, 8) }); };

impl T71_Entry {
    #[inline(always)]
    pub const unsafe fn v0(f0: T72_VacantEntry) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { align_of::<u64>() == 4 } { rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 0, true); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T74_OccupiedEntry) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { align_of::<u64>() == 4 } { rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 1, true); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 1, true); }
        it
    }

}

impl rt::Enum for T71_Entry {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { if const { align_of::<u64>() == 4 } { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, false) { 0 => 0, 1 => 1, _ => rt::unreachable() } } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `std::collections::btree_map::runs::Run<std::string::String, boy_core::anarchy::Player>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T81_Run {
    pub f0: T4_RefSlice,
    pub f1: T4_RefSlice,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T81_Run>(const { rt::pick(20, 40) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T81_Run, f0) == 0); assert!(core::mem::offset_of!(T81_Run, f1) == const { rt::pick(8, 16) }); assert!(core::mem::offset_of!(T81_Run, f2) == const { rt::pick(16, 32) }); };

/// `std::collections::btree_map::ranges::Entries<std::string::String, boy_core::anarchy::Player>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T80_Entries {
    pub f0: T81_Run,
    pub f1: *mut u8,
    pub f2: T73_Position,
    pub f3: T73_Position,
    pub f4: T81_Run,
    pub f5: bool,
}
const _: () = { rt::check_layout::<T80_Entries>(const { rt::pick(64, 112) }, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T80_Entries, f0) == 0); assert!(core::mem::offset_of!(T80_Entries, f1) == const { rt::pick(20, 40) }); assert!(core::mem::offset_of!(T80_Entries, f2) == const { rt::pick(24, 48) }); assert!(core::mem::offset_of!(T80_Entries, f3) == const { rt::pick(32, 56) }); assert!(core::mem::offset_of!(T80_Entries, f4) == const { rt::pick(40, 64) }); assert!(core::mem::offset_of!(T80_Entries, f5) == const { rt::pick(60, 104) }); };

/// `std::collections::btree_map::lending::EntriesMut<std::string::String, boy_core::anarchy::Player>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T79_EntriesMut {
    pub f0: T80_Entries,
    pub f1: T10_Global,
}
const _: () = { rt::check_layout::<T79_EntriesMut>(const { rt::pick(64, 112) }, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T79_EntriesMut, f0) == 0); assert!(core::mem::offset_of!(T79_EntriesMut, f1) == const { rt::pick(64, 112) }); };

/// `std::collections::btree_map::iter::IterMut<std::string::String, boy_core::anarchy::Player>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T78_IterMut {
    pub f0: T79_EntriesMut,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T78_IterMut>(const { rt::pick_layout(68, 72, 120) }, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T78_IterMut, f0) == 0); assert!(core::mem::offset_of!(T78_IterMut, f1) == const { rt::pick(64, 112) }); };

/// `std::collections::btree_map::iter::ValuesMut<std::string::String, boy_core::anarchy::Player>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T77_ValuesMut {
    pub f0: T78_IterMut,
}
const _: () = { rt::check_layout::<T77_ValuesMut>(const { rt::pick_layout(68, 72, 120) }, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T77_ValuesMut, f0) == 0); };

/// `core::option::Option<non_null>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T85_Option(rt::Blob<{ const { rt::pick(4, 8) } }, { 1 }, true>);
const _: () = { rt::check_layout::<T85_Option>(const { rt::pick(4, 8) }, const { rt::pick(4, 8) }); };

impl T85_Option {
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

impl rt::Enum for T85_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, _ => 1 } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, _ => 1 } }
    }
}

/// `std::collections::btree_map::row::Taking<std::string::String, boy_core::input::Change>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T88_Taking {
    pub f0: T30_Block,
    pub f1: usize,
    pub f2: u32,
    pub f3: u16,
}
const _: () = { rt::check_layout::<T88_Taking>(const { rt::pick(16, 24) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T88_Taking, f0) == 0); assert!(core::mem::offset_of!(T88_Taking, f1) == const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T88_Taking, f2) == const { rt::pick(8, 16) }); assert!(core::mem::offset_of!(T88_Taking, f3) == const { rt::pick(12, 20) }); };

/// `alloc::boxed::Box<std::collections::btree_map::walks::Remains<std::string::String, boy_core::input::Change>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T90_Box {
    pub f0: *mut u8,
    pub f1: T10_Global,
}
const _: () = { rt::check_layout::<T90_Box>(const { rt::pick(4, 8) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T90_Box, f0) == 0); assert!(core::mem::offset_of!(T90_Box, f1) == const { rt::pick(4, 8) }); };

/// `core::option::Option<alloc::boxed::Box<std::collections::btree_map::walks::Remains<std::string::String, boy_core::input::Change>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T89_Option(rt::Blob<{ const { rt::pick(4, 8) } }, { 1 }, true>);
const _: () = { rt::check_layout::<T89_Option>(const { rt::pick(4, 8) }, const { rt::pick(4, 8) }); };

impl T89_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { size_of::<usize>() == 4 } { rt::put_tag(start, 0, 4, 0, true); } else { rt::put_tag(start, 0, 8, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T90_Box) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T89_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, _ => 1 } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, _ => 1 } }
    }
}

/// `std::collections::btree_map::walks::IntoEntries<std::string::String, boy_core::input::Change>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T87_IntoEntries {
    pub f0: T88_Taking,
    pub f1: T89_Option,
    pub f2: T88_Taking,
    pub f3: usize,
}
const _: () = { rt::check_layout::<T87_IntoEntries>(const { rt::pick(40, 64) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T87_IntoEntries, f0) == 0); assert!(core::mem::offset_of!(T87_IntoEntries, f1) == const { rt::pick(16, 24) }); assert!(core::mem::offset_of!(T87_IntoEntries, f2) == const { rt::pick(20, 32) }); assert!(core::mem::offset_of!(T87_IntoEntries, f3) == const { rt::pick(36, 56) }); };

/// `std::collections::btree_map::IntoIter<std::string::String, boy_core::input::Change>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T86_IntoIter {
    pub f0: T87_IntoEntries,
}
const _: () = { rt::check_layout::<T86_IntoIter>(const { rt::pick(40, 64) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T86_IntoIter, f0) == 0); };

/// `std::collections::btree_map::iter::Iter<std::string::String, boy_core::anarchy::Player>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T91_Iter {
    pub f0: T80_Entries,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T91_Iter>(const { rt::pick_layout(68, 72, 120) }, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T91_Iter, f0) == 0); assert!(core::mem::offset_of!(T91_Iter, f1) == const { rt::pick(64, 112) }); };

/// `generated_5515cc7a453fbe40<non_null, non_null>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T93_generated_5515cc7a453fbe40 {
    pub f0: *mut u8,
    pub f1: *mut u8,
}
const _: () = { rt::check_layout::<T93_generated_5515cc7a453fbe40>(const { rt::pick(8, 16) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T93_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T93_generated_5515cc7a453fbe40, f1) == const { rt::pick(4, 8) }); };

/// `core::option::Option<generated_5515cc7a453fbe40<non_null, non_null>>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T92_Option(rt::Blob<{ const { rt::pick(4, 8) } }, { 2 }, true>);
const _: () = { rt::check_layout::<T92_Option>(const { rt::pick(8, 16) }, const { rt::pick(4, 8) }); };

impl T92_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { size_of::<usize>() == 4 } { rt::put_tag(start, 0, 4, 0, true); } else { rt::put_tag(start, 0, 8, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T93_generated_5515cc7a453fbe40) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T92_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, _ => 1 } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, _ => 1 } }
    }
}

/// `generated_5515cc7a453fbe40<usize, usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T95_generated_5515cc7a453fbe40 {
    pub f0: usize,
    pub f1: usize,
}
const _: () = { rt::check_layout::<T95_generated_5515cc7a453fbe40>(const { rt::pick(8, 16) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T95_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T95_generated_5515cc7a453fbe40, f1) == const { rt::pick(4, 8) }); };

/// `generated_5515cc7a453fbe40<core::slice::RefSlice<u8>, core::slice::RefSlice<u8>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T96_generated_5515cc7a453fbe40 {
    pub f0: T4_RefSlice,
    pub f1: T4_RefSlice,
}
const _: () = { rt::check_layout::<T96_generated_5515cc7a453fbe40>(const { rt::pick(16, 32) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T96_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T96_generated_5515cc7a453fbe40, f1) == const { rt::pick(8, 16) }); };

/// `core::slot::Slot<generated_5515cc7a453fbe40<std::string::String, f64>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T97_Slot {
    pub f0: rt::Blob<{ const { rt::pick_layout(4, 8, 8) } }, { const { rt::pick_layout(5, 3, 4) } }, true>,
}
const _: () = { rt::check_layout::<T97_Slot>(const { rt::pick_layout(20, 24, 32) }, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T97_Slot, f0) == 0); };

/// `core::time::Duration`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T99_Duration {
    pub f0: u64,
    pub f1: u32,
}
const _: () = { rt::check_layout::<T99_Duration>(const { rt::pick_layout(12, 16, 16) }, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T99_Duration, f0) == 0); assert!(core::mem::offset_of!(T99_Duration, f1) == 8); };

/// `core::option::Option<core::time::Duration>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T100_Option(rt::Blob<{ const { rt::pick_layout(4, 8, 8) } }, { const { rt::pick_layout(4, 3, 3) } }, false>);
const _: () = { rt::check_layout::<T100_Option>(const { rt::pick_layout(16, 24, 24) }, const { rt::pick_layout(4, 8, 8) }); };

impl T100_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { align_of::<u64>() == 4 } { rt::put_tag(start, 0, 4, 0, true); } else { rt::put_tag(start, 0, 8, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T99_Duration) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { align_of::<u64>() == 4 } { rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 1, true); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 1, true); }
        it
    }

}

impl rt::Enum for T100_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { if const { align_of::<u64>() == 4 } { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, false) { 0 => 0, 1 => 1, _ => rt::unreachable() } } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `core::time::floats::TryFromFloatSecsError`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T102_TryFromFloatSecsError {
    pub f0: bool,
}
const _: () = { rt::check_layout::<T102_TryFromFloatSecsError>(1, 1); assert!(core::mem::offset_of!(T102_TryFromFloatSecsError, f0) == 0); };

/// `core::result::Result<core::time::Duration, core::time::floats::TryFromFloatSecsError>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T101_Result(rt::Blob<{ const { rt::pick_layout(4, 8, 8) } }, { const { rt::pick_layout(4, 3, 3) } }, false>);
const _: () = { rt::check_layout::<T101_Result>(const { rt::pick_layout(16, 24, 24) }, const { rt::pick_layout(4, 8, 8) }); };

impl T101_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: T99_Duration) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { align_of::<u64>() == 4 } { rt::put(start, 4, f0); rt::put_tag(start, 0, 1, 0, true); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 1, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T102_TryFromFloatSecsError) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 1, f0); rt::put_tag(start, 0, 1, 1, true);
        it
    }

}

impl rt::Enum for T101_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `core::num::TryFromIntError`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T104_TryFromIntError {
    pub f0: T62_Label,
}
const _: () = { rt::check_layout::<T104_TryFromIntError>(1, 1); assert!(core::mem::offset_of!(T104_TryFromIntError, f0) == 0); };

/// `core::result::Result<u32, core::num::TryFromIntError>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T103_Result(rt::Blob<{ 4 }, { 2 }, false>);
const _: () = { rt::check_layout::<T103_Result>(8, 4); };

impl T103_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: u32) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 4, f0); rt::put_tag(start, 0, 1, 0, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T104_TryFromIntError) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 1, f0); rt::put_tag(start, 0, 1, 1, true);
        it
    }

}

impl rt::Enum for T103_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() }
    }
}

/// `core::option::Option<std::string::String>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T115_Option(rt::Blob<{ const { rt::pick(4, 8) } }, { 3 }, true>);
const _: () = { rt::check_layout::<T115_Option>(const { rt::pick(12, 24) }, const { rt::pick(4, 8) }); };

impl T115_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { size_of::<usize>() == 4 } { rt::put_tag(start, 0, 4, 0, true); } else { rt::put_tag(start, 0, 8, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T12_String) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T115_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, _ => 1 } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, _ => 1 } }
    }
}

/// `core::option::Option<boy_core::anarchy::Player>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T117_Option(rt::Blob<{ 16 }, { const { rt::pick_layout(10, 11, 11) } }, false>);
const _: () = { rt::check_layout::<T117_Option>(const { rt::pick_layout(160, 176, 176) }, 16); };

impl T117_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 16, 8, 2, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T61_Player) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T117_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { match rt::tag(start, 16, 8, false) { 2 => 0, _ => 1 } } else { match rt::tag(start, 16, 8, is_aligned) { 2 => 0, _ => 1 } }
    }
}

/// `generated_f8fa5e1c5000811a<u8>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T122_generated_f8fa5e1c5000811a {
    pub f0: u8,
}
const _: () = { rt::check_layout::<T122_generated_f8fa5e1c5000811a>(1, 1); assert!(core::mem::offset_of!(T122_generated_f8fa5e1c5000811a, f0) == 0); };

/// `core::option::Option<bool>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T123_Option(rt::Blob<{ 1 }, { 1 }, false>);
const _: () = { rt::check_layout::<T123_Option>(1, 1); };

impl T123_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put_tag(start, 0, 1, 2, true);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: bool) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T123_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 2 => 0, _ => 1 }
    }
}

/// `core::result::Result<std::collections::focus::Focus<std::collections::btree_map::sorted::Sorted<std::string::String, boy_core::input::Change, impl std::string::impl-Ord-for-String>, std::string::String, boy_core::input::Change>, non_null>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T125_Result(rt::Blob<{ const { rt::pick(4, 8) } }, { 3 }, true>);
const _: () = { rt::check_layout::<T125_Result>(const { rt::pick(12, 24) }, const { rt::pick(4, 8) }); };

impl T125_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: T75_Focus) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: *mut u8) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { size_of::<usize>() == 4 } { rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 0, true); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 0, true); }
        it
    }

}

impl rt::Enum for T125_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { match rt::tag(start, 0, 4, is_aligned) { 0 => 1, _ => 0 } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 1, _ => 0 } }
    }
}

/// `core::slot::Slot<std::string::String>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T126_Slot {
    pub f0: rt::Blob<{ const { rt::pick(4, 8) } }, { 3 }, true>,
}
const _: () = { rt::check_layout::<T126_Slot>(const { rt::pick(12, 24) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T126_Slot, f0) == 0); };

/// `generated_5515cc7a453fbe40<std::collections::btree_map::runs::Run<std::string::String, boy_core::anarchy::Player>, std::collections::btree_map::runs::Run<std::string::String, boy_core::anarchy::Player>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T129_generated_5515cc7a453fbe40 {
    pub f0: T81_Run,
    pub f1: T81_Run,
}
const _: () = { rt::check_layout::<T129_generated_5515cc7a453fbe40>(const { rt::pick(40, 80) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T129_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T129_generated_5515cc7a453fbe40, f1) == const { rt::pick(20, 40) }); };

/// `generated_5515cc7a453fbe40<std::collections::btree_map::runs::Run<std::string::String, boy_core::anarchy::Player>, std::collections::btree_map::position::Position>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T130_generated_5515cc7a453fbe40 {
    pub f0: T81_Run,
    pub f1: T73_Position,
}
const _: () = { rt::check_layout::<T130_generated_5515cc7a453fbe40>(const { rt::pick_layout(28, 32, 48) }, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T130_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T130_generated_5515cc7a453fbe40, f1) == const { rt::pick_layout(20, 24, 40) }); };

/// `core::slot::Slot<boy_core::input::Change>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T132_Slot {
    pub f0: rt::Blob<{ 16 }, { const { rt::pick_layout(9, 10, 10) } }, false>,
}
const _: () = { rt::check_layout::<T132_Slot>(const { rt::pick_layout(144, 160, 160) }, 16); assert!(core::mem::offset_of!(T132_Slot, f0) == 0); };

/// `generated_5515cc7a453fbe40<std::collections::focus::Unshared<std::string::String>, non_null>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T135_generated_5515cc7a453fbe40 {
    pub f0: T30_Block,
    pub f1: *mut u8,
}
const _: () = { rt::check_layout::<T135_generated_5515cc7a453fbe40>(const { rt::pick(8, 16) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T135_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T135_generated_5515cc7a453fbe40, f1) == const { rt::pick(4, 8) }); };

/// `core::result::Result<generated_5515cc7a453fbe40<std::collections::focus::Unshared<std::string::String>, non_null>, ()>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T137_Result(rt::Blob<{ const { rt::pick(4, 8) } }, { 2 }, true>);
const _: () = { rt::check_layout::<T137_Result>(const { rt::pick(8, 16) }, const { rt::pick(4, 8) }); };

impl T137_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: T135_generated_5515cc7a453fbe40) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: ()) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { size_of::<usize>() == 4 } { rt::put(start, 0, f0); rt::put_tag(start, 0, 4, 0, true); } else { rt::put(start, 0, f0); rt::put_tag(start, 0, 8, 0, true); }
        it
    }

}

impl rt::Enum for T137_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { match rt::tag(start, 0, 4, is_aligned) { 0 => 1, _ => 0 } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 1, _ => 0 } }
    }
}

/// `core::option::Option<generated_5515cc7a453fbe40<std::collections::focus::Unshared<std::string::String>, non_null>>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T139_Option(rt::Blob<{ const { rt::pick(4, 8) } }, { 2 }, true>);
const _: () = { rt::check_layout::<T139_Option>(const { rt::pick(8, 16) }, const { rt::pick(4, 8) }); };

impl T139_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { size_of::<usize>() == 4 } { rt::put_tag(start, 0, 4, 0, true); } else { rt::put_tag(start, 0, 8, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T135_generated_5515cc7a453fbe40) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T139_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, _ => 1 } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, _ => 1 } }
    }
}

/// `generated_7f443bcd057b90f4`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T140_generated_7f443bcd057b90f4(rt::Blob<{ 1 }, { 0 }, false>);
const _: () = { rt::check_layout::<T140_generated_7f443bcd057b90f4>(0, 1); };

impl T140_generated_7f443bcd057b90f4 {
}

impl rt::Enum for T140_generated_7f443bcd057b90f4 {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        rt::unreachable()
    }
}

/// `core::result::Result<raw_pointer, core::alloc::allocator::AllocError>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T141_Result(rt::Blob<{ const { rt::pick(4, 8) } }, { 2 }, true>);
const _: () = { rt::check_layout::<T141_Result>(const { rt::pick(8, 16) }, const { rt::pick(4, 8) }); };

impl T141_Result {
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

impl rt::Enum for T141_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `generated_5515cc7a453fbe40<std::string::String, u64>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T145_generated_5515cc7a453fbe40 {
    pub f0: T12_String,
    pub f1: u64,
}
const _: () = { rt::check_layout::<T145_generated_5515cc7a453fbe40>(const { rt::pick_layout(20, 24, 32) }, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T145_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T145_generated_5515cc7a453fbe40, f1) == const { rt::pick_layout(12, 16, 24) }); };

/// `core::option::Option<generated_5515cc7a453fbe40<std::string::String, u64>>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T146_Option(rt::Blob<{ const { rt::pick_layout(4, 8, 8) } }, { const { rt::pick_layout(5, 3, 4) } }, true>);
const _: () = { rt::check_layout::<T146_Option>(const { rt::pick_layout(20, 24, 32) }, const { rt::pick_layout(4, 8, 8) }); };

impl T146_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { size_of::<usize>() == 4 } { rt::put_tag(start, 0, 4, 0, true); } else { rt::put_tag(start, 0, 8, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T145_generated_5515cc7a453fbe40) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T146_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, _ => 1 } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, _ => 1 } }
    }
}

/// `generated_2ddfb47c19085556<usize, u32, u16>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T147_generated_2ddfb47c19085556 {
    pub f0: usize,
    pub f1: u32,
    pub f2: u16,
}
const _: () = { rt::check_layout::<T147_generated_2ddfb47c19085556>(const { rt::pick(12, 16) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T147_generated_2ddfb47c19085556, f0) == 0); assert!(core::mem::offset_of!(T147_generated_2ddfb47c19085556, f1) == const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T147_generated_2ddfb47c19085556, f2) == const { rt::pick(8, 12) }); };

/// `core::option::Option<generated_5515cc7a453fbe40<std::string::String, boy_core::anarchy::Player>>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T148_Option(rt::Blob<{ 16 }, { const { rt::pick_layout(11, 12, 13) } }, true>);
const _: () = { rt::check_layout::<T148_Option>(const { rt::pick_layout(176, 192, 208) }, 16); };

impl T148_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { size_of::<usize>() == 4 } { rt::put_tag(start, 32, 8, 2, true); } else { rt::put_tag(start, 48, 8, 2, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T60_generated_5515cc7a453fbe40) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T148_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { match rt::tag(start, 32, 8, false) { 2 => 0, _ => 1 } } else { match rt::tag(start, 48, 8, is_aligned) { 2 => 0, _ => 1 } }
    }
}

/// `generated_2ddfb47c19085556<non_null, std::collections::btree_map::position::Path, std::collections::btree_map::position::Position>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T152_generated_2ddfb47c19085556 {
    pub f0: *mut u8,
    pub f1: T99_Duration,
    pub f2: T73_Position,
}
const _: () = { rt::check_layout::<T152_generated_2ddfb47c19085556>(const { rt::pick_layout(24, 32, 32) }, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T152_generated_2ddfb47c19085556, f0) == 0); assert!(core::mem::offset_of!(T152_generated_2ddfb47c19085556, f1) == const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T152_generated_2ddfb47c19085556, f2) == const { rt::pick_layout(16, 24, 24) }); };

/// `generated_5515cc7a453fbe40<usize, std::collections::btree_map::position::Position>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T155_generated_5515cc7a453fbe40 {
    pub f0: usize,
    pub f1: T73_Position,
}
const _: () = { rt::check_layout::<T155_generated_5515cc7a453fbe40>(const { rt::pick_layout(12, 16, 16) }, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T155_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T155_generated_5515cc7a453fbe40, f1) == const { rt::pick_layout(4, 8, 8) }); };

/// `std::collections::btree_map::walks::Remains<std::string::String, boy_core::input::Change>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T159_Remains {
    pub f0: T28_Node,
}
const _: () = { rt::check_layout::<T159_Remains>(const { rt::pick(24, 40) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T159_Remains, f0) == 0); };

/// `core::panicking::Location`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T160_Location(rt::Blob<{ const { rt::pick_layout(4, 8, 8) } }, { const { rt::pick_layout(3, 2, 2) } }, true>);
const _: () = { rt::check_layout::<T160_Location>(const { rt::pick_layout(12, 16, 16) }, const { rt::pick_layout(4, 8, 8) }); };

impl T160_Location {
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

impl rt::Enum for T160_Location {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { if const { align_of::<u64>() == 4 } { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, _ => 1 } } else { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, _ => 1 } }
    }
}

/// `generated_2ddfb47c19085556<u16, u16, u16>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T161_generated_2ddfb47c19085556 {
    pub f0: u16,
    pub f1: u16,
    pub f2: u16,
}
const _: () = { rt::check_layout::<T161_generated_2ddfb47c19085556>(6, 2); assert!(core::mem::offset_of!(T161_generated_2ddfb47c19085556, f0) == 0); assert!(core::mem::offset_of!(T161_generated_2ddfb47c19085556, f1) == 2); assert!(core::mem::offset_of!(T161_generated_2ddfb47c19085556, f2) == 4); };

/// `generated_6fd323230fcf4bdc<u16, u16, u16, u16>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T162_generated_6fd323230fcf4bdc {
    pub f0: u16,
    pub f1: u16,
    pub f2: u16,
    pub f3: u16,
}
const _: () = { rt::check_layout::<T162_generated_6fd323230fcf4bdc>(8, 2); assert!(core::mem::offset_of!(T162_generated_6fd323230fcf4bdc, f0) == 0); assert!(core::mem::offset_of!(T162_generated_6fd323230fcf4bdc, f1) == 2); assert!(core::mem::offset_of!(T162_generated_6fd323230fcf4bdc, f2) == 4); assert!(core::mem::offset_of!(T162_generated_6fd323230fcf4bdc, f3) == 6); };

/// `generated_2ddfb47c19085556<usize, usize, usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T163_generated_2ddfb47c19085556 {
    pub f0: usize,
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T163_generated_2ddfb47c19085556>(const { rt::pick(12, 24) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T163_generated_2ddfb47c19085556, f0) == 0); assert!(core::mem::offset_of!(T163_generated_2ddfb47c19085556, f1) == const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T163_generated_2ddfb47c19085556, f2) == const { rt::pick(8, 16) }); };

/// `core::result::Result<usize, usize>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T165_Result(rt::Blob<{ const { rt::pick(4, 8) } }, { 2 }, false>);
const _: () = { rt::check_layout::<T165_Result>(const { rt::pick(8, 16) }, const { rt::pick(4, 8) }); };

impl T165_Result {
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

impl rt::Enum for T165_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `generated_6fd323230fcf4bdc<non_null, core::result::Result<usize, usize>, std::collections::btree_map::position::Position, bool>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T166_generated_6fd323230fcf4bdc {
    pub f0: *mut u8,
    pub f1: T165_Result,
    pub f2: T73_Position,
    pub f3: bool,
}
const _: () = { rt::check_layout::<T166_generated_6fd323230fcf4bdc>(const { rt::pick_layout(24, 32, 40) }, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T166_generated_6fd323230fcf4bdc, f0) == 0); assert!(core::mem::offset_of!(T166_generated_6fd323230fcf4bdc, f1) == const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T166_generated_6fd323230fcf4bdc, f2) == const { rt::pick_layout(12, 16, 24) }); assert!(core::mem::offset_of!(T166_generated_6fd323230fcf4bdc, f3) == const { rt::pick_layout(20, 24, 32) }); };

/// `generated_5515cc7a453fbe40<non_null, std::collections::btree_map::position::Path>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T167_generated_5515cc7a453fbe40 {
    pub f0: *mut u8,
    pub f1: T99_Duration,
}
const _: () = { rt::check_layout::<T167_generated_5515cc7a453fbe40>(const { rt::pick_layout(16, 24, 24) }, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T167_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T167_generated_5515cc7a453fbe40, f1) == const { rt::pick_layout(4, 8, 8) }); };

/// `core::slot::Slot<boy_core::anarchy::Player>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T178_Slot {
    pub f0: rt::Blob<{ 16 }, { const { rt::pick_layout(10, 11, 11) } }, false>,
}
const _: () = { rt::check_layout::<T178_Slot>(const { rt::pick_layout(160, 176, 176) }, 16); assert!(core::mem::offset_of!(T178_Slot, f0) == 0); };

/// `core::slot::Slot<u64>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T181_Slot {
    pub f0: rt::Blob<{ const { rt::pick_layout(4, 8, 8) } }, { const { rt::pick_layout(2, 1, 1) } }, false>,
}
const _: () = { rt::check_layout::<T181_Slot>(8, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T181_Slot, f0) == 0); };

/// `generated_5515cc7a453fbe40<generated_5515cc7a453fbe40<std::string::String, boy_core::input::Change>, std::collections::btree_map::node::Node<std::string::String, boy_core::input::Change>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T189_generated_5515cc7a453fbe40 {
    pub f0: T18_generated_5515cc7a453fbe40,
    pub f1: T28_Node,
}
const _: () = { rt::check_layout::<T189_generated_5515cc7a453fbe40>(const { rt::pick_layout(192, 208, 240) }, 16); assert!(core::mem::offset_of!(T189_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T189_generated_5515cc7a453fbe40, f1) == const { rt::pick_layout(160, 176, 192) }); };

/// `core::option::Option<generated_5515cc7a453fbe40<generated_5515cc7a453fbe40<std::string::String, boy_core::input::Change>, std::collections::btree_map::node::Node<std::string::String, boy_core::input::Change>>>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T188_Option(rt::Blob<{ 16 }, { const { rt::pick_layout(12, 13, 15) } }, true>);
const _: () = { rt::check_layout::<T188_Option>(const { rt::pick_layout(192, 208, 240) }, 16); };

impl T188_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { size_of::<usize>() == 4 } { rt::put_tag(start, 32, 8, 18446744073709551615, true); } else { rt::put_tag(start, 48, 8, 18446744073709551615, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T189_generated_5515cc7a453fbe40) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T188_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { match rt::tag(start, 32, 8, false) { 18446744073709551615 => 0, _ => 1 } } else { match rt::tag(start, 48, 8, is_aligned) { 18446744073709551615 => 0, _ => 1 } }
    }
}

/// `core::option::Option<generated_5515cc7a453fbe40<non_null, std::collections::btree_map::position::Path>>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T190_Option(rt::Blob<{ const { rt::pick_layout(4, 8, 8) } }, { const { rt::pick_layout(4, 3, 3) } }, true>);
const _: () = { rt::check_layout::<T190_Option>(const { rt::pick_layout(16, 24, 24) }, const { rt::pick_layout(4, 8, 8) }); };

impl T190_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { size_of::<usize>() == 4 } { rt::put_tag(start, 0, 4, 0, true); } else { rt::put_tag(start, 0, 8, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T167_generated_5515cc7a453fbe40) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T190_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, _ => 1 } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, _ => 1 } }
    }
}

/// `core::panicking::LocationText`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T196_LocationText {
    pub f1: usize,
    pub f0: [u8; 277],
}
const _: () = { rt::check_layout::<T196_LocationText>(const { rt::pick(284, 288) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T196_LocationText, f1) == 0); assert!(core::mem::offset_of!(T196_LocationText, f0) == const { rt::pick(4, 8) }); };

/// `core::option::Option<usize>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T197_Option(rt::Blob<{ const { rt::pick(4, 8) } }, { 2 }, false>);
const _: () = { rt::check_layout::<T197_Option>(const { rt::pick(8, 16) }, const { rt::pick(4, 8) }); };

impl T197_Option {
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

impl rt::Enum for T197_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `simd [u8; 16]`
#[derive(Clone, Copy)]
#[repr(C, align(16))]
pub struct V199(pub [u8; 16]);
const _: () = { rt::check_layout::<V199>(16, 16); };

/// `simd [i8; 16]`
#[derive(Clone, Copy)]
#[repr(C, align(16))]
pub struct V200(pub [i8; 16]);
const _: () = { rt::check_layout::<V200>(16, 16); };

/// `generated_2ddfb47c19085556<u16, usize, std::collections::btree_map::room::Spare>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T201_generated_2ddfb47c19085556 {
    pub f0: u16,
    pub f1: usize,
    pub f2: T1_Wake,
}
const _: () = { rt::check_layout::<T201_generated_2ddfb47c19085556>(const { rt::pick(12, 24) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T201_generated_2ddfb47c19085556, f0) == 0); assert!(core::mem::offset_of!(T201_generated_2ddfb47c19085556, f1) == const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T201_generated_2ddfb47c19085556, f2) == const { rt::pick(8, 16) }); };

/// `generated_5515cc7a453fbe40<std::collections::btree_map::block::Block<std::string::String, boy_core::input::Change>, bool>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T202_generated_5515cc7a453fbe40 {
    pub f0: T30_Block,
    pub f1: bool,
}
const _: () = { rt::check_layout::<T202_generated_5515cc7a453fbe40>(const { rt::pick(8, 16) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T202_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T202_generated_5515cc7a453fbe40, f1) == const { rt::pick(4, 8) }); };

/// `generated_5515cc7a453fbe40<[u8; 277], usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T203_generated_5515cc7a453fbe40 {
    pub f0: [u8; 277],
    pub f1: usize,
}
const _: () = { rt::check_layout::<T203_generated_5515cc7a453fbe40>(const { rt::pick(284, 288) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T203_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T203_generated_5515cc7a453fbe40, f1) == 280); };

/// `core::cmp::Ordering`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T205_Ordering(rt::Blob<{ 1 }, { 1 }, false>);
const _: () = { rt::check_layout::<T205_Ordering>(1, 1); };

impl T205_Ordering {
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

impl rt::Enum for T205_Ordering {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        match rt::tag(start, 0, 1, is_aligned) { 255 => 0, 0 => 1, 1 => 2, _ => rt::unreachable() }
    }
}

/// `generated_5515cc7a453fbe40<generated_5515cc7a453fbe40<std::string::String, boy_core::anarchy::Player>, std::collections::btree_map::node::Node<std::string::String, boy_core::anarchy::Player>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T207_generated_5515cc7a453fbe40 {
    pub f0: T60_generated_5515cc7a453fbe40,
    pub f1: T28_Node,
}
const _: () = { rt::check_layout::<T207_generated_5515cc7a453fbe40>(const { rt::pick_layout(208, 224, 256) }, 16); assert!(core::mem::offset_of!(T207_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T207_generated_5515cc7a453fbe40, f1) == const { rt::pick_layout(176, 192, 208) }); };

/// `core::option::Option<generated_5515cc7a453fbe40<generated_5515cc7a453fbe40<std::string::String, boy_core::anarchy::Player>, std::collections::btree_map::node::Node<std::string::String, boy_core::anarchy::Player>>>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T206_Option(rt::Blob<{ 16 }, { const { rt::pick_layout(13, 14, 16) } }, true>);
const _: () = { rt::check_layout::<T206_Option>(const { rt::pick_layout(208, 224, 256) }, 16); };

impl T206_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { size_of::<usize>() == 4 } { rt::put_tag(start, 32, 8, 2, true); } else { rt::put_tag(start, 48, 8, 2, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T207_generated_5515cc7a453fbe40) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T206_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { match rt::tag(start, 32, 8, false) { 2 => 0, _ => 1 } } else { match rt::tag(start, 48, 8, is_aligned) { 2 => 0, _ => 1 } }
    }
}

/// `generated_5515cc7a453fbe40<generated_5515cc7a453fbe40<std::string::String, u64>, std::collections::btree_map::node::Node<std::string::String, u64>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T209_generated_5515cc7a453fbe40 {
    pub f0: T145_generated_5515cc7a453fbe40,
    pub f1: T28_Node,
}
const _: () = { rt::check_layout::<T209_generated_5515cc7a453fbe40>(const { rt::pick_layout(44, 48, 72) }, const { rt::pick_layout(4, 8, 8) }); assert!(core::mem::offset_of!(T209_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T209_generated_5515cc7a453fbe40, f1) == const { rt::pick_layout(20, 24, 32) }); };

/// `core::option::Option<generated_5515cc7a453fbe40<generated_5515cc7a453fbe40<std::string::String, u64>, std::collections::btree_map::node::Node<std::string::String, u64>>>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T208_Option(rt::Blob<{ const { rt::pick_layout(4, 8, 8) } }, { const { rt::pick_layout(11, 6, 9) } }, true>);
const _: () = { rt::check_layout::<T208_Option>(const { rt::pick_layout(44, 48, 72) }, const { rt::pick_layout(4, 8, 8) }); };

impl T208_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { size_of::<usize>() == 4 } { rt::put_tag(start, 0, 4, 0, true); } else { rt::put_tag(start, 0, 8, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T209_generated_5515cc7a453fbe40) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        rt::put(start, 0, f0);
        it
    }

}

impl rt::Enum for T208_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, _ => 1 } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, _ => 1 } }
    }
}

/// `simd [u8; 32]`
#[derive(Clone, Copy)]
#[repr(C, align(32))]
pub struct V210(pub [u8; 32]);
const _: () = { rt::check_layout::<V210>(32, 32); };

/// `simd [i8; 32]`
#[derive(Clone, Copy)]
#[repr(C, align(32))]
pub struct V211(pub [i8; 32]);
const _: () = { rt::check_layout::<V211>(32, 32); };

/// `generated_2ddfb47c19085556<[u8; 256], usize, usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T213_generated_2ddfb47c19085556 {
    pub f0: [u8; 256],
    pub f1: usize,
    pub f2: usize,
}
const _: () = { rt::check_layout::<T213_generated_2ddfb47c19085556>(const { rt::pick(264, 272) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T213_generated_2ddfb47c19085556, f0) == 0); assert!(core::mem::offset_of!(T213_generated_2ddfb47c19085556, f1) == 256); assert!(core::mem::offset_of!(T213_generated_2ddfb47c19085556, f2) == const { rt::pick(260, 264) }); };

/// `generated_5515cc7a453fbe40<[u8; 11], usize>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T214_generated_5515cc7a453fbe40 {
    pub f0: [u8; 11],
    pub f1: usize,
}
const _: () = { rt::check_layout::<T214_generated_5515cc7a453fbe40>(const { rt::pick(16, 24) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T214_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T214_generated_5515cc7a453fbe40, f1) == const { rt::pick(12, 16) }); };

/// `core::result::Result<usize, generated_5515cc7a453fbe40<usize, usize>>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T215_Result(rt::Blob<{ const { rt::pick(4, 8) } }, { 3 }, false>);
const _: () = { rt::check_layout::<T215_Result>(const { rt::pick(12, 24) }, const { rt::pick(4, 8) }); };

impl T215_Result {
    #[inline(always)]
    pub const unsafe fn v0(f0: usize) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { size_of::<usize>() == 4 } { rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 0, true); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T95_generated_5515cc7a453fbe40) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { size_of::<usize>() == 4 } { rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 1, true); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 1, true); }
        it
    }

}

impl rt::Enum for T215_Result {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `generated_5515cc7a453fbe40<core::option::Option<usize>, core::option::Option<usize>>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T218_generated_5515cc7a453fbe40 {
    pub f0: T197_Option,
    pub f1: T197_Option,
}
const _: () = { rt::check_layout::<T218_generated_5515cc7a453fbe40>(const { rt::pick(16, 32) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T218_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T218_generated_5515cc7a453fbe40, f1) == const { rt::pick(8, 16) }); };

/// `generated_5515cc7a453fbe40<usize, bool>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T224_generated_5515cc7a453fbe40 {
    pub f0: usize,
    pub f1: bool,
}
const _: () = { rt::check_layout::<T224_generated_5515cc7a453fbe40>(const { rt::pick(8, 16) }, const { rt::pick(4, 8) }); assert!(core::mem::offset_of!(T224_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T224_generated_5515cc7a453fbe40, f1) == const { rt::pick(4, 8) }); };

/// `core::option::Option<core::option::Option<std::string::String>>`
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct T225_Option(rt::Blob<{ const { rt::pick(4, 8) } }, { 4 }, true>);
const _: () = { rt::check_layout::<T225_Option>(const { rt::pick(16, 32) }, const { rt::pick(4, 8) }); };

impl T225_Option {
    #[inline(always)]
    pub const unsafe fn v0() -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { size_of::<usize>() == 4 } { rt::put_tag(start, 0, 4, 0, true); } else { rt::put_tag(start, 0, 8, 0, true); }
        it
    }

    #[inline(always)]
    pub const unsafe fn v1(f0: T115_Option) -> Self {
        let mut it = rt::uninit::<Self>();
        let start = (&raw mut it).cast::<u8>();
        if const { size_of::<usize>() == 4 } { rt::put(start, 4, f0); rt::put_tag(start, 0, 4, 1, true); } else { rt::put(start, 8, f0); rt::put_tag(start, 0, 8, 1, true); }
        it
    }

}

impl rt::Enum for T225_Option {
    #[inline(always)]
    unsafe fn variant(start: *const u8, is_aligned: bool) -> u32 {
        if const { size_of::<usize>() == 4 } { match rt::tag(start, 0, 4, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } } else { match rt::tag(start, 0, 8, is_aligned) { 0 => 0, 1 => 1, _ => rt::unreachable() } }
    }
}

/// `generated_5515cc7a453fbe40<i8, i8>`
#[derive(Clone, Copy)]
#[repr(C)]
pub struct T226_generated_5515cc7a453fbe40 {
    pub f0: i8,
    pub f1: i8,
}
const _: () = { rt::check_layout::<T226_generated_5515cc7a453fbe40>(2, 1); assert!(core::mem::offset_of!(T226_generated_5515cc7a453fbe40, f0) == 0); assert!(core::mem::offset_of!(T226_generated_5515cc7a453fbe40, f1) == 1); };

/// `boy_core::playback::impl-Track::active`
pub unsafe fn f0_active(mut _0: T0_Track) -> bool {
    let mut _1: bool;
    let mut _5: u32;
    _5 = rt::Enum::variant_of(&_0);
    match _5 as u32 {
        1 | 2 => {
            _1 = true;
        }
        _ => {
            _1 = false;
        }
    }
    return _1;
}

/// `boy_core::playback::impl-Track::update`
pub unsafe fn f1_update(mut _0: T0_Track, mut _1: bool) -> T0_Track {
    let mut _2: T0_Track;
    let mut _3: T64_generated_5515cc7a453fbe40;
    let mut _4: bool;
    let mut _5: bool;
    let mut _6: bool;
    let mut _7: bool;
    _4 = f0_active(_0);
    _3 = T64_generated_5515cc7a453fbe40 { f0: _4, f1: _1 };
    _5 = _3.f0;
    if _5 {
        _6 = _3.f1;
        if _6 {
            _2 = T0_Track::v2();
        } else {
            _2 = T0_Track::v3();
        }
    } else {
        _7 = _3.f1;
        if _7 {
            _2 = T0_Track::v1();
        } else {
            _2 = T0_Track::v0();
        }
    }
    return _2;
}

/// `boy_core::playback::playing`
pub unsafe fn f2_playing(mut _0: T0_Track, mut _1: T0_Track) -> bool {
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: bool;
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _3 = f0_active(_0);
                    if _3 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _4 = f0_active(_1);
                if _4 {
                } else {
                    break 'b1;
                }
            }
            _2 = true;
            break 'b0;
        }
        _2 = false;
    }
    return _2;
}

/// `boy_core::playback::wake`
pub unsafe fn f3_wake(mut _0: bool, mut _1: bool) -> T1_Wake {
    let mut _2: T1_Wake;
    if _0 {
        _2 = T1_Wake::v0();
    } else {
        if _1 {
            _2 = T1_Wake::v1();
        } else {
            _2 = T1_Wake::v2();
        }
    }
    return _2;
}

/// `boy_core::playback::skipped`
pub unsafe fn f4_skipped(mut _0: u128, mut _1: u128) -> bool {
    let mut _2: bool;
    _2 = _0 >= _1;
    return _2;
}

/// `boy_core::playback::reanchor`
pub unsafe fn f5_reanchor(mut _0: T0_Track, mut _1: bool) -> bool {
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: bool;
    let mut _8: u32;
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _8 = rt::Enum::variant_of(&_0);
                    match _8 as u32 {
                        1 => {
                            _3 = true;
                        }
                        _ => {
                            _3 = false;
                        }
                    }
                    if _3 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _8 = rt::Enum::variant_of(&_0);
                match _8 as u32 {
                    2 => {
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
                if _1 {
                } else {
                    break 'b1;
                }
            }
            _2 = true;
            break 'b0;
        }
        _2 = false;
    }
    return _2;
}

/// `boy_core::status::tick`
pub unsafe fn f6_tick(mut _0: T2_Option, mut _1: T2_Option, mut _2: u64) -> T2_Option {
    let mut _3: T2_Option;
    let mut _4: *mut u8;
    let mut _5: T65_generated_5515cc7a453fbe40;
    let mut _6: u64;
    let mut _7: u64;
    let mut _8: u64;
    let mut _9: u64;
    let mut _13: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T65_generated_5515cc7a453fbe40>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _5 = T65_generated_5515cc7a453fbe40 { f0: _0, f1: _1 };
        _4.cast::<T65_generated_5515cc7a453fbe40>().write(_5);
        'b0: {
            'b1: {
                _13 = <T2_Option as rt::Enum>::variant(_4, true);
                match _13 as u32 {
                    1 => {
                        _13 = <T2_Option as rt::Enum>::variant(_4.wrapping_add(const { rt::pick_layout(12, 16, 16) }), true);
                        match _13 as u32 {
                            1 => {
                                _7 = _4.wrapping_add(const { rt::pick_layout(4, 8, 8) }).cast::<u64>().read();
                                _8 = _4.wrapping_add(const { rt::pick_layout(16, 24, 24) }).cast::<u64>().read();
                                _9 = f37_max(_7, _8);
                                _3 = f38_advance(_9, _2);
                                break 'b0;
                            }
                            0 => {
                                _6 = _4.wrapping_add(const { rt::pick_layout(4, 8, 8) }).cast::<u64>().read();
                                break 'b1;
                            }
                            _ => {
                                rt::unreachable();
                            }
                        }
                    }
                    0 => {
                        _13 = <T2_Option as rt::Enum>::variant(_4.wrapping_add(const { rt::pick_layout(12, 16, 16) }), true);
                        match _13 as u32 {
                            1 => {
                                _6 = _4.wrapping_add(const { rt::pick_layout(16, 24, 24) }).cast::<u64>().read();
                                break 'b1;
                            }
                            0 => {
                                _3 = T2_Option::v1(_2);
                                break 'b0;
                            }
                            _ => {
                                rt::unreachable();
                            }
                        }
                    }
                    _ => {
                        rt::unreachable();
                    }
                }
            }
            _3 = f38_advance(_6, _2);
            break 'b0;
        }
    }
    return _3;
}

/// `boy_core::input::max_command`
pub unsafe fn f7_max_command() -> usize {
    let mut _0: usize;
    _0 = 1024usize;
    return _0;
}

/// `boy_core::input::accepts`
pub unsafe fn f8_accepts(mut _0: T3_RefStr) -> bool {
    let mut _1: bool;
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: bool;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: bool;
    let mut _9: T4_RefSlice;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: bool;
    let mut _13: T4_RefSlice;
    let mut _14: *mut u8;
    let mut _15: *mut u8;
    'b0: {
        'b1: {
            _6 = f39_is_empty(_0);
            _2 = !_6;
            if _2 {
            } else {
                break 'b1;
            }
            _7 = f40_len(_0);
            _3 = _7 <= 64usize;
            if _3 {
            } else {
                break 'b1;
            }
            _9 = f41_as_bytes(_0);
            _11 = S0_promoted_0.get();
            _10 = _11;
            _8 = f42_contains(_9, _10);
            _4 = !_8;
            if _4 {
            } else {
                break 'b1;
            }
            _13 = f41_as_bytes(_0);
            _15 = S1_promoted_1.get();
            _14 = _15;
            _12 = f42_contains(_13, _14);
            _5 = !_12;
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

/// `boy_core::input::echo`
pub unsafe fn f9_echo(mut _0: T5_Option, mut _1: T2_Option) -> T6_Option {
    let mut _2: T6_Option;
    let mut _3: u32;
    let mut _4: u64;
    let mut _5: u32;
    let mut _6: T6_Option;
    let mut _7: u64;
    let mut _8: T6_Option;
    let mut _9: bool;
    let mut _10: u64;
    let mut _11: T6_Option;
    let mut _12: T7_Echo;
    let mut _16: u32;
    _16 = rt::Enum::variant_of(&_0);
    match _16 as u32 {
        1 => {
            _5 = rt::field::<_, u32>(&_0, 1, 4);
            _3 = _5;
        }
        0 => {
            _6 = T6_Option::v0();
            return _6;
        }
        _ => {
            rt::unreachable();
        }
    }
    _16 = rt::Enum::variant_of(&_1);
    match _16 as u32 {
        1 => {
            _7 = rt::field::<_, u64>(&_1, 1, const { rt::pick_layout(4, 8, 8) });
            _4 = _7;
        }
        0 => {
            _8 = T6_Option::v0();
            return _8;
        }
        _ => {
            rt::unreachable();
        }
    }
    _10 = rt::Int::shl(1u64, 53i32 as u64);
    _9 = _4 >= _10;
    if _9 {
        _11 = T6_Option::v0();
        return _11;
    }
    _12 = T7_Echo { f0: _3, f1: _4 };
    _2 = T6_Option::v1(_12);
    return _2;
}

/// `boy_core::input::stages`
pub unsafe fn f10_stages(mut _0: T8_Vec) -> T15_Stages {
    let mut _1: T15_Stages;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T66_Option;
    let mut _6: T66_Option;
    let mut _7: T66_Option;
    let mut _8: T67_IntoIter;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: T70_Option;
    let mut _13: *mut u8;
    let mut _14: f64;
    let mut _15: T12_String;
    let mut _16: bool;
    let mut _17: bool;
    let mut _18: *mut u8;
    let mut _19: *mut u8;
    let mut _20: *mut u8;
    let mut _21: *mut u8;
    let mut _22: *mut u8;
    let mut _23: T3_RefStr;
    let mut _24: *mut u8;
    let mut _25: T66_Option;
    let mut _26: T16_Option;
    let mut _27: bool;
    let mut _28: bool;
    let mut _29: *mut u8;
    let mut _30: *mut u8;
    let mut _31: *mut u8;
    let mut _32: *mut u8;
    let mut _33: *mut u8;
    let mut _34: T3_RefStr;
    let mut _35: *mut u8;
    let mut _36: T66_Option;
    let mut _37: T16_Option;
    let mut _38: bool;
    let mut _39: bool;
    let mut _40: *mut u8;
    let mut _41: *mut u8;
    let mut _42: *mut u8;
    let mut _43: *mut u8;
    let mut _44: *mut u8;
    let mut _45: T3_RefStr;
    let mut _46: *mut u8;
    let mut _47: T66_Option;
    let mut _48: T16_Option;
    let mut _49: T16_Option;
    let mut _50: T66_Option;
    let mut _51: T16_Option;
    let mut _52: T16_Option;
    let mut _53: T66_Option;
    let mut _54: T16_Option;
    let mut _55: T16_Option;
    let mut _56: T66_Option;
    let mut _57: T16_Option;
    let mut _58: *mut u8;
    let mut _61: u32;
    let mut _62: ();
    {
        let mut storage = core::mem::MaybeUninit::<T66_Option>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T66_Option>::uninit();
            _3 = (&raw mut storage).cast::<u8>();
            {
                let mut storage = core::mem::MaybeUninit::<T66_Option>::uninit();
                _4 = (&raw mut storage).cast::<u8>();
                _5 = T66_Option::v0();
                _2.cast::<T66_Option>().write(_5);
                _6 = T66_Option::v0();
                _3.cast::<T66_Option>().write(_6);
                _7 = T66_Option::v0();
                _4.cast::<T66_Option>().write(_7);
                _8 = f43_into_iter(_0);
                'b0: {
                    'b1: {
                        {
                            let mut storage = core::mem::MaybeUninit::<T67_IntoIter>::uninit();
                            _9 = (&raw mut storage).cast::<u8>();
                            _9.cast::<T67_IntoIter>().write(_8);
                            'b2: {
                                'l3: loop {
                                    {
                                        let mut storage = core::mem::MaybeUninit::<T70_Option>::uninit();
                                        _10 = (&raw mut storage).cast::<u8>();
                                        _11 = _9;
                                        _12 = f44_next(_11);
                                        _10.cast::<T70_Option>().write(_12);
                                        _61 = <T70_Option as rt::Enum>::variant(_10, true);
                                        match _61 as u32 {
                                            1 => {
                                                {
                                                    let mut storage = core::mem::MaybeUninit::<T12_String>::uninit();
                                                    _13 = (&raw mut storage).cast::<u8>();
                                                    _15 = _10.cast::<T12_String>().read();
                                                    _13.cast::<T12_String>().write(_15);
                                                    _14 = _10.wrapping_add(const { rt::pick_layout(12, 16, 24) }).cast::<f64>().read();
                                                    'b4: {
                                                        'b5: {
                                                            {
                                                                let mut storage = core::mem::MaybeUninit::<T3_RefStr>::uninit();
                                                                _19 = (&raw mut storage).cast::<u8>();
                                                                _20 = _13;
                                                                _23 = f45_deref(_20);
                                                                _19.cast::<T3_RefStr>().write(_23);
                                                                _18 = _19;
                                                                _22 = S2_promoted_0.get();
                                                                _21 = _22;
                                                                _16 = f46_eq(_18, _21);
                                                            }
                                                            if _16 {
                                                            } else {
                                                                break 'b5;
                                                            }
                                                            _24 = _2;
                                                            _17 = f47_is_none(_24);
                                                            if _17 {
                                                            } else {
                                                                break 'b5;
                                                            }
                                                            _26 = f48_timestamp(_14);
                                                            _25 = T66_Option::v1(_26);
                                                            _2.cast::<T66_Option>().write(_25);
                                                            break 'b4;
                                                        }
                                                        'b6: {
                                                            'b7: {
                                                                {
                                                                    let mut storage = core::mem::MaybeUninit::<T3_RefStr>::uninit();
                                                                    _30 = (&raw mut storage).cast::<u8>();
                                                                    _31 = _13;
                                                                    _34 = f45_deref(_31);
                                                                    _30.cast::<T3_RefStr>().write(_34);
                                                                    _29 = _30;
                                                                    _33 = S3_promoted_1.get();
                                                                    _32 = _33;
                                                                    _27 = f46_eq(_29, _32);
                                                                }
                                                                if _27 {
                                                                } else {
                                                                    break 'b7;
                                                                }
                                                                _35 = _3;
                                                                _28 = f47_is_none(_35);
                                                                if _28 {
                                                                } else {
                                                                    break 'b7;
                                                                }
                                                                _37 = f48_timestamp(_14);
                                                                _36 = T66_Option::v1(_37);
                                                                _3.cast::<T66_Option>().write(_36);
                                                                break 'b6;
                                                            }
                                                            'b8: {
                                                                'b9: {
                                                                    {
                                                                        let mut storage = core::mem::MaybeUninit::<T3_RefStr>::uninit();
                                                                        _41 = (&raw mut storage).cast::<u8>();
                                                                        _42 = _13;
                                                                        _45 = f45_deref(_42);
                                                                        _41.cast::<T3_RefStr>().write(_45);
                                                                        _40 = _41;
                                                                        _44 = S4_promoted_2.get();
                                                                        _43 = _44;
                                                                        _38 = f46_eq(_40, _43);
                                                                    }
                                                                    if _38 {
                                                                    } else {
                                                                        break 'b9;
                                                                    }
                                                                    _46 = _4;
                                                                    _39 = f47_is_none(_46);
                                                                    if _39 {
                                                                    } else {
                                                                        break 'b9;
                                                                    }
                                                                    _48 = f48_timestamp(_14);
                                                                    _47 = T66_Option::v1(_48);
                                                                    _4.cast::<T66_Option>().write(_47);
                                                                    break 'b8;
                                                                }
                                                            }
                                                        }
                                                    }
                                                    _58 = _13;
                                                    _62 = f49_drop(_58);
                                                }
                                            }
                                            0 => {
                                                _58 = _10;
                                                _62 = f50_drop(_58);
                                                break 'b2;
                                            }
                                            _ => {
                                                rt::unreachable();
                                            }
                                        }
                                    }
                                }
                            }
                            _58 = _9;
                            _62 = f51_drop(_58);
                        }
                        break 'b0;
                    }
                }
                _50 = _2.cast::<T66_Option>().read();
                _51 = T16_Option::v0();
                _49 = f52_unwrap_or(_50, _51);
                _53 = _3.cast::<T66_Option>().read();
                _54 = T16_Option::v0();
                _52 = f52_unwrap_or(_53, _54);
                _56 = _4.cast::<T66_Option>().read();
                _57 = T16_Option::v0();
                _55 = f52_unwrap_or(_56, _57);
                _1 = T15_Stages { f0: _49, f1: _52, f2: _55 };
            }
        }
    }
    return _1;
}

/// `boy_core::input::impl-Batch::len`
pub unsafe fn f11_len(mut _0: *mut u8) -> usize {
    let mut _1: usize;
    let mut _2: *mut u8;
    _2 = _0;
    _1 = f53_len(_2);
    return _1;
}

/// `boy_core::input::impl-Batch::is_empty`
pub unsafe fn f12_is_empty(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _2: *mut u8;
    _2 = _0;
    _1 = f54_is_empty(_2);
    return _1;
}

/// `boy_core::input::impl-Batch::pop_first`
pub unsafe fn f13_pop_first(mut _0: *mut u8) -> T17_Option {
    let mut _1: T17_Option;
    let mut _2: *mut u8;
    _2 = _0;
    _1 = f55_pop_first(_2);
    return _1;
}

/// `boy_core::input::impl-Queue::new`
pub unsafe fn f14_new() -> T22_Queue {
    let mut _0: T22_Queue;
    let mut _1: T23_Option;
    _1 = T23_Option::v0();
    _0 = T22_Queue { f0: _1 };
    return _0;
}

/// `boy_core::input::impl-Queue::accepting`
pub unsafe fn f15_accepting(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _2: *mut u8;
    _2 = _0;
    _1 = f56_is_some(_2);
    return _1;
}

/// `boy_core::input::impl-Queue::resume`
pub unsafe fn f16_resume(mut _0: *mut u8) -> () {
    let mut _1: T23_Option;
    let mut _2: T24_Batch;
    let mut _3: *mut u8;
    let mut _7: ();
    _2 = f57_new();
    _1 = T23_Option::v1(_2);
    _3 = _0;
    _7 = f58_drop(_3);
    _3.cast::<T23_Option>().write(_1);
    return ();
}

/// `boy_core::input::impl-Queue::park`
pub unsafe fn f17_park(mut _0: *mut u8) -> () {
    let mut _1: T23_Option;
    let mut _2: *mut u8;
    let mut _6: ();
    _1 = T23_Option::v0();
    _2 = _0;
    _6 = f58_drop(_2);
    _2.cast::<T23_Option>().write(_1);
    return ();
}

/// `boy_core::input::impl-Queue::take`
pub unsafe fn f18_take(mut _0: *mut u8) -> T24_Batch {
    let mut _1: T24_Batch;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _5: *mut u8;
    let mut _6: T24_Batch;
    let mut _10: u32;
    _2 = _0;
    _10 = <T23_Option as rt::Enum>::variant(_2, true);
    match _10 as u32 {
        0 => {
            _1 = f57_new();
        }
        1 => {
            _3 = _2;
            _6 = f57_new();
            _5 = _3;
            _1 = f59_replace(_5, _6);
        }
        _ => {
            rt::unreachable();
        }
    }
    return _1;
}

/// `boy_core::input::impl-Queue::record`
pub unsafe fn f19_record(mut _0: *mut u8, mut _1: T12_String, mut _2: T34_Command) -> () {
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T71_Entry;
    let mut _8: *mut u8;
    let mut _9: T19_Change;
    let mut _10: T20_Option;
    let mut _11: T12_String;
    let mut _12: T19_Change;
    let mut _13: T19_Change;
    let mut _14: bool;
    let mut _15: *mut u8;
    let mut _18: u32;
    let mut _19: ();
    {
        let mut storage = core::mem::MaybeUninit::<T12_String>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        _14 = false;
        _3.cast::<T12_String>().write(_1);
        _14 = true;
        'b0: {
            'b1: {
                _4 = _0;
                _18 = <T23_Option as rt::Enum>::variant(_4, true);
                match _18 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b1;
                    }
                }
                _5 = _4;
                _8 = _5;
                _11 = _3.cast::<T12_String>().read();
                _14 = false;
                _7 = f60_entry(_8, _11);
                _10 = T20_Option::v0();
                _9 = T19_Change { f0: false, f1: _10, f2: false };
                _6 = f61_or_insert(_7, _9);
                _13 = _6.cast::<T19_Change>().read();
                _12 = f62_coalesce(_13, _2);
                _6.cast::<T19_Change>().write(_12);
                break 'b0;
            }
        }
        if _14 {
            _15 = _3;
            _19 = f49_drop(_15);
        }
        _14 = false;
        return ();
    }
    rt::unreachable()
}

/// `boy_core::status::breakdown`
pub unsafe fn f20_breakdown(mut _0: u128, mut _1: u128, mut _2: T15_Stages) -> T8_Vec {
    let mut _3: T8_Vec;
    let mut _4: *mut u8;
    let mut _5: T16_Option;
    let mut _6: T16_Option;
    let mut _7: T16_Option;
    let mut _8: T8_Vec;
    let mut _10: *mut u8;
    let mut _11: T63_Component;
    let mut _12: T62_Label;
    let mut _13: ();
    let mut _14: *mut u8;
    let mut _15: T62_Label;
    let mut _16: T16_Option;
    let mut _17: T16_Option;
    let mut _18: *mut u8;
    let mut _19: T62_Label;
    let mut _20: T16_Option;
    let mut _21: *mut u8;
    let mut _22: T62_Label;
    let mut _23: T16_Option;
    let mut _24: u128;
    let mut _26: *mut u8;
    let mut _27: T63_Component;
    let mut _28: T62_Label;
    let mut _29: u128;
    let mut _30: ();
    let mut _34: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T8_Vec>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _8 = f63_with_capacity(5usize);
        _4.cast::<T8_Vec>().write(_8);
        _12 = T62_Label::v0();
        _11 = f64_component(_12, _0);
        _10 = _4;
        _13 = f65_push(_10, _11);
        _14 = _4;
        _15 = T62_Label::v1();
        _16 = _2.f0;
        _17 = T16_Option::v0();
        _5 = f66_stage(_14, _15, _1, _16, _17);
        _18 = _4;
        _19 = T62_Label::v2();
        _20 = _2.f1;
        _6 = f66_stage(_18, _19, _1, _20, _5);
        _21 = _4;
        _22 = T62_Label::v3();
        _23 = _2.f2;
        _7 = f66_stage(_21, _22, _1, _23, _6);
        'b0: {
            'b1: {
                _34 = rt::Enum::variant_of(&_7);
                match _34 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b1;
                    }
                }
                _24 = rt::field::<_, u128>(&_7, 1, 16);
                _28 = T62_Label::v4();
                _29 = f67_saturating_sub(_1, _24);
                _27 = f64_component(_28, _29);
                _26 = _4;
                _30 = f65_push(_26, _27);
                break 'b0;
            }
        }
        _3 = _4.cast::<T8_Vec>().read();
    }
    return _3;
}

/// `boy_core::stats::impl-Stats::new`
pub unsafe fn f21_new(mut _0: u64) -> T37_Stats {
    let mut _1: T37_Stats;
    _1 = T37_Stats { f0: _0, f1: _0, f2: 0u64, f3: 0u64, f4: 0u64 };
    return _1;
}

/// `boy_core::stats::impl-Stats::resume`
pub unsafe fn f22_resume(mut _0: *mut u8, mut _1: u64) -> () {
    _0.wrapping_add(8).cast::<u64>().write(_1);
    return ();
}

/// `boy_core::stats::impl-Stats::frame`
pub unsafe fn f23_frame(mut _0: *mut u8, mut _1: u64, mut _2: bool, mut _3: bool) -> () {
    let mut _4: u64;
    let mut _5: u64;
    let mut _6: u64;
    let mut _7: u64;
    let mut _8: u64;
    let mut _9: u64;
    let mut _10: u64;
    let mut _11: u64;
    _5 = _0.wrapping_add(8).cast::<u64>().read();
    _4 = f68_saturating_sub(_1, _5);
    _0.wrapping_add(8).cast::<u64>().write(_1);
    _7 = _0.wrapping_add(16).cast::<u64>().read();
    _6 = f69_saturating_add(_7, _4);
    _0.wrapping_add(16).cast::<u64>().write(_6);
    if _2 {
        _9 = _0.wrapping_add(24).cast::<u64>().read();
        _8 = f69_saturating_add(_9, _4);
        _0.wrapping_add(24).cast::<u64>().write(_8);
    }
    if _3 {
        _11 = _0.wrapping_add(32).cast::<u64>().read();
        _10 = f69_saturating_add(_11, _4);
        _0.wrapping_add(32).cast::<u64>().write(_10);
    }
    return ();
}

/// `boy_core::stats::impl-Stats::report`
pub unsafe fn f24_report(mut _0: T37_Stats, mut _1: u64) -> T38_Report {
    let mut _2: T38_Report;
    let mut _3: u64;
    let mut _4: u64;
    let mut _5: u64;
    let mut _6: u64;
    let mut _7: u64;
    let mut _8: u64;
    let mut _9: u64;
    let mut _10: u64;
    let mut _11: u64;
    _8 = _0.f3;
    _3 = f70_secs(_8);
    _9 = _0.f4;
    _4 = f70_secs(_9);
    _10 = _0.f2;
    _5 = f70_secs(_10);
    _11 = _0.f0;
    _7 = f68_saturating_sub(_1, _11);
    _6 = f70_secs(_7);
    _2 = T38_Report { f0: _3, f1: _4, f2: _5, f3: _6 };
    return _2;
}

/// `boy_core::anarchy::press`
pub unsafe fn f25_press(mut _0: u8, mut _1: u8) -> u8 {
    let mut _2: u8;
    let mut _3: bool;
    let mut _4: u8;
    _3 = _1 < 8u8;
    if _3 {
        _4 = rt::Int::shl(1u8, _1 as u64);
        _2 = _0 | _4;
    } else {
        _2 = _0;
    }
    return _2;
}

/// `boy_core::anarchy::held`
pub unsafe fn f26_held(mut _0: u8, mut _1: u8) -> bool {
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: u8;
    let mut _6: u8;
    'b0: {
        'b1: {
            _3 = _1 < 8u8;
            if _3 {
            } else {
                break 'b1;
            }
            _6 = rt::Int::shl(1u8, _1 as u64);
            _5 = _0 & _6;
            _4 = _5 != 0u8;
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

/// `boy_core::anarchy::impl-Tally::passed`
pub unsafe fn f27_passed(mut _0: T39_Tally) -> bool {
    let mut _1: bool;
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: u64;
    let mut _5: u64;
    let mut _6: u64;
    'b0: {
        'b1: {
            _4 = _0.f0;
            _2 = _4 > 0u64;
            if _2 {
            } else {
                break 'b1;
            }
            _5 = _0.f0;
            _6 = _0.f1;
            _3 = _5 >= _6;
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

/// `boy_core::anarchy::impl-Crowd::new`
pub unsafe fn f28_new(mut _0: u8) -> T40_Crowd {
    let mut _1: T40_Crowd;
    let mut _2: T25_BTreeMap;
    let mut _3: T25_BTreeMap;
    let mut _4: T2_Option;
    _2 = f71_new();
    _3 = f71_new();
    _4 = T2_Option::v0();
    _1 = T40_Crowd { f0: _0, f1: _2, f2: _3, f3: _4 };
    return _1;
}

/// `boy_core::anarchy::impl-Crowd::park`
pub unsafe fn f29_park(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: ();
    let mut _3: *mut u8;
    let mut _4: ();
    _1 = _0.wrapping_add(const { rt::pick(4, 8) });
    _2 = f73_clear(_1);
    _3 = _0.wrapping_add(const { rt::pick(36, 64) });
    _4 = f74_clear(_3);
    return ();
}

/// `boy_core::anarchy::impl-Crowd::reset`
pub unsafe fn f30_reset(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: ();
    let mut _3: T77_ValuesMut;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: T85_Option;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _12: u32;
    let mut _13: ();
    _1 = _0.wrapping_add(const { rt::pick(36, 64) });
    _2 = f74_clear(_1);
    _4 = _0.wrapping_add(const { rt::pick(4, 8) });
    _3 = f75_values_mut(_4);
    'b0: {
        'b1: {
            {
                let mut storage = core::mem::MaybeUninit::<T77_ValuesMut>::uninit();
                _5 = (&raw mut storage).cast::<u8>();
                _5.cast::<T77_ValuesMut>().write(_3);
                'b2: {
                    'l3: loop {
                        _7 = _5;
                        _6 = f76_next(_7);
                        _12 = rt::Enum::variant_of(&_6);
                        match _12 as u32 {
                            1 => {
                                _8 = rt::field::<_, *mut u8>(&_6, 1, 0);
                                _8.wrapping_add(1).write(0u8);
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
                _9 = _5;
                _13 = f77_drop(_9);
            }
            break 'b0;
        }
    }
    return ();
}

/// `boy_core::anarchy::impl-Crowd::frame`
pub unsafe fn f31_frame(mut _0: *mut u8, mut _1: T24_Batch, mut _2: u64, mut _3: u128, mut _4: u128) -> T39_Tally {
    let mut _5: T39_Tally;
    let mut _6: T39_Tally;
    let mut _7: *mut u8;
    let mut _8: ();
    let mut _9: T86_IntoIter;
    let mut _10: T25_BTreeMap;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: T17_Option;
    let mut _15: T12_String;
    let mut _16: T19_Change;
    let mut _17: *mut u8;
    let mut _18: ();
    let mut _19: *mut u8;
    let mut _20: bool;
    let mut _21: *mut u8;
    let mut _22: ();
    let mut _23: T2_Option;
    let mut _24: *mut u8;
    let mut _27: u32;
    let mut _28: ();
    _7 = _0;
    _8 = f78_expire(_7, _2);
    _10 = _1.f0;
    _9 = f79_into_iter(_10);
    'b0: {
        'b1: {
            {
                let mut storage = core::mem::MaybeUninit::<T86_IntoIter>::uninit();
                _11 = (&raw mut storage).cast::<u8>();
                _11.cast::<T86_IntoIter>().write(_9);
                'b2: {
                    'l3: loop {
                        {
                            let mut storage = core::mem::MaybeUninit::<T17_Option>::uninit();
                            _12 = (&raw mut storage).cast::<u8>();
                            _13 = _11;
                            _14 = f80_next(_13);
                            _12.cast::<T17_Option>().write(_14);
                            _27 = <T17_Option as rt::Enum>::variant(_12, true);
                            match _27 as u32 {
                                1 => {
                                    _15 = _12.cast::<T12_String>().read();
                                    _16 = _12.wrapping_add(const { rt::pick(16, 32) }).cast::<T19_Change>().read();
                                    _17 = _0;
                                    _18 = f81_apply(_17, _15, _16, _2, _3, _4);
                                }
                                0 => {
                                    _24 = _12;
                                    _28 = f82_drop(_24);
                                    break 'b2;
                                }
                                _ => {
                                    rt::unreachable();
                                }
                            }
                        }
                    }
                }
                _24 = _11;
                _28 = f83_drop(_24);
            }
            break 'b0;
        }
    }
    _19 = _0;
    _6 = f84_tally(_19);
    _20 = f27_passed(_6);
    if _20 {
        _21 = _0;
        _22 = f30_reset(_21);
        _23 = T2_Option::v1(_2);
        _0.wrapping_add(const { rt::pick_layout(68, 72, 120) }).cast::<T2_Option>().write(_23);
    }
    _5 = _6;
    return _5;
}

/// `boy_core::anarchy::impl-Crowd::union`
pub unsafe fn f32_union(mut _0: *mut u8, mut _1: T57_Option) -> u8 {
    let mut _2: u8;
    let mut _3: u8;
    let mut _4: T91_Iter;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: T92_Option;
    let mut _10: *mut u8;
    let mut _11: bool;
    let mut _12: T57_Option;
    let mut _13: T30_Block;
    let mut _14: *mut u8;
    let mut _15: u8;
    let mut _16: *mut u8;
    let mut _19: u32;
    let mut _20: ();
    _3 = 0u8;
    _5 = _0.wrapping_add(const { rt::pick(4, 8) });
    _4 = f85_iter(_5);
    'b0: {
        'b1: {
            {
                let mut storage = core::mem::MaybeUninit::<T91_Iter>::uninit();
                _6 = (&raw mut storage).cast::<u8>();
                _6.cast::<T91_Iter>().write(_4);
                'b2: {
                    'l3: loop {
                        {
                            let mut storage = core::mem::MaybeUninit::<T92_Option>::uninit();
                            _7 = (&raw mut storage).cast::<u8>();
                            _8 = _6;
                            _9 = f86_next(_8);
                            _7.cast::<T92_Option>().write(_9);
                            _19 = <T92_Option as rt::Enum>::variant(_7, true);
                            match _19 as u32 {
                                1 => {
                                    _10 = rt::non_null(_7.wrapping_add(const { rt::pick(4, 8) }).cast::<*mut u8>().read());
                                    _12 = _1;
                                    _14 = _10;
                                    _13 = T30_Block { f0: rt::non_null_field(_14) };
                                    _11 = f87_is_none_or(_12, _13);
                                    if _11 {
                                        _15 = _10.wrapping_add(1).read();
                                        _3 = _3 | _15;
                                    }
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
                }
                _16 = _6;
                _20 = f88_drop(_16);
            }
            break 'b0;
        }
    }
    _2 = _3;
    return _2;
}

/// `boy_core::anarchy::impl-Crowd::players`
pub unsafe fn f33_players(mut _0: *mut u8) -> T8_Vec {
    let mut _1: T8_Vec;
    let mut _2: *mut u8;
    let mut _3: usize;
    let mut _4: *mut u8;
    let mut _5: T8_Vec;
    let mut _6: T91_Iter;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: T92_Option;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _15: *mut u8;
    let mut _16: T60_generated_5515cc7a453fbe40;
    let mut _17: T12_String;
    let mut _18: ();
    let mut _19: T61_Player;
    let mut _20: *mut u8;
    let mut _23: u32;
    let mut _24: ();
    {
        let mut storage = core::mem::MaybeUninit::<T8_Vec>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _4 = _0.wrapping_add(const { rt::pick(4, 8) });
        _3 = f53_len(_4);
        _5 = f90_with_capacity(_3);
        _2.cast::<T8_Vec>().write(_5);
        _7 = _0.wrapping_add(const { rt::pick(4, 8) });
        _6 = f85_iter(_7);
        'b0: {
            'b1: {
                {
                    let mut storage = core::mem::MaybeUninit::<T91_Iter>::uninit();
                    _8 = (&raw mut storage).cast::<u8>();
                    _8.cast::<T91_Iter>().write(_6);
                    'b2: {
                        'l3: loop {
                            {
                                let mut storage = core::mem::MaybeUninit::<T92_Option>::uninit();
                                _9 = (&raw mut storage).cast::<u8>();
                                _10 = _8;
                                _11 = f86_next(_10);
                                _9.cast::<T92_Option>().write(_11);
                                _23 = <T92_Option as rt::Enum>::variant(_9, true);
                                match _23 as u32 {
                                    1 => {
                                        _12 = rt::non_null(_9.cast::<*mut u8>().read());
                                        _13 = rt::non_null(_9.wrapping_add(const { rt::pick(4, 8) }).cast::<*mut u8>().read());
                                        _17 = f91_clone(_12);
                                        _19 = _13.cast::<T61_Player>().read();
                                        _16 = T60_generated_5515cc7a453fbe40 { f0: _17, f1: _19 };
                                        _15 = _2;
                                        _18 = f92_push(_15, _16);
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
                    }
                    _20 = _8;
                    _24 = f88_drop(_20);
                }
                break 'b0;
            }
        }
        _1 = _2.cast::<T8_Vec>().read();
    }
    return _1;
}

/// `boy_core::input::Batch::impl-Drop::drop`
#[inline]
pub unsafe fn f34_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f93_drop(_1);
    return ();
}

/// `boy_core::input::Queue::impl-Drop::drop`
#[inline]
pub unsafe fn f35_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f58_drop(_1);
    return ();
}

/// `boy_core::anarchy::Crowd::impl-Drop::drop`
#[inline]
pub unsafe fn f36_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0.wrapping_add(const { rt::pick(4, 8) });
    _5 = f94_drop(_1);
    _1 = _0.wrapping_add(const { rt::pick(36, 64) });
    _5 = f95_drop(_1);
    return ();
}

/// `core::cmp::impl-u64::max`
#[inline]
pub unsafe fn f37_max(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64;
    _2 = Ord::max(_0, _1);
    return _2;
}

/// `boy_core::status::advance`
pub unsafe fn f38_advance(mut _0: u64, mut _1: u64) -> T2_Option {
    let mut _2: T2_Option;
    let mut _3: u64;
    let mut _4: u64;
    let mut _5: T2_Option;
    let mut _6: u64;
    let mut _7: T2_Option;
    let mut _11: u32;
    _5 = f96_checked_add(_0, 1u64);
    _11 = rt::Enum::variant_of(&_5);
    match _11 as u32 {
        1 => {
            _6 = rt::field::<_, u64>(&_5, 1, const { rt::pick_layout(4, 8, 8) });
            _4 = _6;
        }
        0 => {
            _7 = T2_Option::v0();
            return _7;
        }
        _ => {
            rt::unreachable();
        }
    }
    _3 = f37_max(_1, _4);
    _2 = T2_Option::v1(_3);
    return _2;
}

/// `core::str::impl-RefStr-a::is_empty`
#[inline]
pub unsafe fn f39_is_empty(mut _0: T3_RefStr) -> bool {
    let mut _1: bool;
    let mut _2: usize;
    let mut _3: T4_RefSlice;
    _3 = _0.f0;
    _2 = f97_len(_3);
    _1 = _2 == 0usize;
    return _1;
}

/// `core::str::impl-RefStr-a::len`
#[inline]
pub unsafe fn f40_len(mut _0: T3_RefStr) -> usize {
    let mut _1: usize;
    let mut _2: T4_RefSlice;
    _2 = _0.f0;
    _1 = f97_len(_2);
    return _1;
}

/// `core::str::impl-RefStr-a::as_bytes`
#[inline]
pub unsafe fn f41_as_bytes(mut _0: T3_RefStr) -> T4_RefSlice {
    let mut _1: *mut u8;
    let mut _2: T4_RefSlice;
    let mut _3: T4_RefSlice;
    let mut _4: *mut u8;
    let mut _6: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T3_RefStr>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T3_RefStr>().write(_0);
        _6 = _1.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
        _4 = rt::non_null(_1.cast::<*mut u8>().read());
        _3 = T4_RefSlice { f0: rt::non_null_field(_4), f1: _6 };
        _6 = _3.f1;
        _4 = _3.f0;
        _2 = T4_RefSlice { f0: rt::non_null_field(_4), f1: _6 };
        return _2;
    }
    rt::unreachable()
}

/// `boy_core::input::accepts::promoted-0`
pub static S0_promoted_0: rt::Static<u8> = rt::Static::new(unsafe { 47u8 });

/// `core::slice::search::impl-RefSlice-a-T::contains<u8, impl core::cmp::scalars::impl-PartialEq-for-u8>`
#[inline]
pub unsafe fn f42_contains(mut _0: T4_RefSlice, mut _1: *mut u8) -> bool {
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: T95_generated_5515cc7a453fbe40;
    let mut _7: usize;
    let mut _8: bool;
    let mut _9: bool;
    let mut _10: bool;
    let mut _11: *mut u8;
    let mut _12: usize;
    let mut _13: bool;
    let mut _14: bool;
    let mut _15: T4_RefSlice;
    let mut _16: *mut u8;
    let mut _17: T96_generated_5515cc7a453fbe40;
    let mut _18: *mut u8;
    let mut _20: usize;
    let mut _24: *mut u8;
    _3 = f97_len(_0);
    _8 = _3 < 32usize;
    if _8 {
        _7 = _3;
    } else {
        _7 = 4usize;
    }
    _6 = T95_generated_5515cc7a453fbe40 { f0: 0usize, f1: _7 };
    _4 = _6.f0;
    _5 = _6.f1;
    'b0: {
        'l1: loop {
            _9 = _4 < _5;
            if _9 {
                _12 = _4;
                _20 = _0.f1;
                _18 = _0.f0;
                _20 = rt::Int::sub(_20, _12);
                _20 = rt::Int::sub(_20, 1usize);
                _24 = _18.wrapping_add(_12);
                _11 = _24;
                _10 = f98_eq(_11, _1);
                if _10 {
                    return true;
                }
                _4 = rt::Int::add(_4, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    _13 = _5 < _3;
    if _13 {
        {
            let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
            _16 = (&raw mut storage).cast::<u8>();
            _17 = f99_split_at(_0, _5);
            _16.cast::<T96_generated_5515cc7a453fbe40>().write(_17);
            _20 = _16.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
            _18 = rt::non_null(_16.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
            _15 = T4_RefSlice { f0: rt::non_null_field(_18), f1: _20 };
            _14 = f100_contains(_15, _1);
            return _14;
        }
    }
    _2 = false;
    return _2;
}

/// `boy_core::input::accepts::promoted-1`
pub static S1_promoted_1: rt::Static<u8> = rt::Static::new(unsafe { 92u8 });

/// `alloc::vec::impl-IntoIterator-for-Vec-T-A::into_iter<generated_5515cc7a453fbe40<std::string::String, f64>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f43_into_iter(mut _0: T8_Vec) -> T67_IntoIter {
    let mut _1: T67_IntoIter;
    _1 = f101_new(_0);
    return _1;
}

/// `alloc::vec::into_iter::impl-Iterator-for-IntoIter-T-A::next<generated_5515cc7a453fbe40<std::string::String, f64>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f44_next(mut _0: *mut u8) -> T70_Option {
    let mut _1: T70_Option;
    let mut _2: T11_generated_5515cc7a453fbe40;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: T70_Option;
    let mut _8: T4_RefSlice;
    let mut _9: *mut u8;
    let mut _10: usize;
    let mut _11: *mut u8;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: *mut u8;
    let mut _16: usize;
    let mut _20: *mut u8;
    _4 = _0.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
    _6 = _0;
    _5 = f102_len(_6);
    _3 = _4 == _5;
    if _3 {
        _7 = T70_Option::v0();
        return _7;
    }
    _9 = _0;
    _8 = f103_deref_mut(_9);
    _10 = _0.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
    _16 = _8.f1;
    _14 = _8.f0;
    _16 = rt::Int::sub(_16, _10);
    _16 = rt::Int::sub(_16, 1usize);
    _20 = _14.cast::<T97_Slot>().wrapping_add(_10).cast::<u8>();
    _11 = _20;
    _2 = f104_take(_11);
    _12 = _0.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
    _13 = rt::Int::add(_12, 1usize);
    _0.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().write(_13);
    _1 = T70_Option::v1(_2);
    return _1;
}

/// `std::string::impl-DerefStr-for-String::deref`
#[inline]
pub unsafe fn f45_deref(mut _0: *mut u8) -> T3_RefStr {
    let mut _1: T3_RefStr;
    _1 = f105_as_str(_0);
    return _1;
}

/// `boy_core::input::stages::promoted-0`
pub static S2_promoted_0: rt::Static<T3_RefStr> = rt::Static::new(unsafe { T3_RefStr { f0: T4_RefSlice { f0: S5_string_0.get(), f1: 8usize } } });

/// `core::str::traits::impl-PartialEq-for-str::eq`
#[inline]
pub unsafe fn f46_eq(mut _0: *mut u8, mut _1: *mut u8) -> bool {
    let mut _2: bool;
    let mut _3: T4_RefSlice;
    let mut _4: T4_RefSlice;
    let mut _5: *mut u8;
    let mut _7: usize;
    _7 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
    _5 = rt::non_null(_0.cast::<*mut u8>().read());
    _3 = T4_RefSlice { f0: rt::non_null_field(_5), f1: _7 };
    _7 = _1.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
    _5 = rt::non_null(_1.cast::<*mut u8>().read());
    _4 = T4_RefSlice { f0: rt::non_null_field(_5), f1: _7 };
    _2 = f106_are_equal(_3, _4);
    return _2;
}

/// `core::option::impl-Option-T::is_none<core::option::Option<u128>>`
#[inline]
pub unsafe fn f47_is_none(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _5: u32;
    _5 = <T66_Option as rt::Enum>::variant(_0, true);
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

/// `boy_core::input::timestamp`
pub unsafe fn f48_timestamp(mut _0: f64) -> T16_Option {
    let mut _1: T16_Option;
    let mut _2: f64;
    let mut _3: *mut u8;
    let mut _4: f64;
    let mut _5: T100_Option;
    let mut _6: T101_Result;
    let mut _7: f64;
    let mut _8: u64;
    let mut _9: T99_Duration;
    let mut _10: T16_Option;
    let mut _11: u128;
    let mut _12: *mut u8;
    let mut _16: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T99_Duration>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        _4 = f107_new(_0);
        _2 = _4 / f64::from_bits(0x408f400000000000);
        _8 = f108_to_bits(_2);
        _7 = f109_from_bits(_8);
        _6 = f110_try_from_secs_f64(_7);
        _5 = f111_ok(_6);
        _16 = rt::Enum::variant_of(&_5);
        match _16 as u32 {
            1 => {
                _9 = rt::field::<_, T99_Duration>(&_5, 1, const { rt::pick_layout(4, 8, 8) });
                _3.cast::<T99_Duration>().write(_9);
            }
            0 => {
                _10 = T16_Option::v0();
                return _10;
            }
            _ => {
                rt::unreachable();
            }
        }
        _12 = _3;
        _11 = f112_as_nanos(_12);
        _1 = T16_Option::v1(_11);
    }
    return _1;
}

/// `boy_core::input::stages::promoted-1`
pub static S3_promoted_1: rt::Static<T3_RefStr> = rt::Static::new(unsafe { T3_RefStr { f0: T4_RefSlice { f0: S6_string_1.get(), f1: 7usize } } });

/// `boy_core::input::stages::promoted-2`
pub static S4_promoted_2: rt::Static<T3_RefStr> = rt::Static::new(unsafe { T3_RefStr { f0: T4_RefSlice { f0: S7_string_2.get(), f1: 8usize } } });

/// `std::string::String::impl-Drop::drop`
#[inline]
pub unsafe fn f49_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f113_drop(_1);
    return ();
}

/// `core::option::Option::impl-Drop::drop<generated_5515cc7a453fbe40<std::string::String, f64>, impl core::ops::impl-Drop-for-A-B<std::string::String, f64, impl std::string::String::impl-Drop, impl core::ops::impl-Drop-for-T<f64>>>`
#[inline]
pub unsafe fn f50_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _4: u32;
    let mut _5: ();
    _4 = <T70_Option as rt::Enum>::variant(_0, true);
    match _4 as u32 {
        0 => {
            return ();
        }
        1 => {
            _1 = _0;
            _5 = f114_drop(_1);
            return ();
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `alloc::vec::into_iter::impl-Drop-for-IntoIter-T-A::drop<generated_5515cc7a453fbe40<std::string::String, f64>, alloc::alloc::Global, impl core::ops::impl-Drop-for-A-B<std::string::String, f64, impl std::string::String::impl-Drop, impl core::ops::impl-Drop-for-T<f64>>, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
#[inline]
pub unsafe fn f51_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: usize;
    let mut _3: *mut u8;
    let mut _4: T4_RefSlice;
    let mut _5: *mut u8;
    let mut _7: T4_RefSlice;
    let mut _8: usize;
    let mut _9: ();
    let mut _10: *mut u8;
    let mut _11: ();
    let mut _12: *mut u8;
    let mut _14: usize;
    let mut _16: ();
    _1 = _0;
    _3 = _1;
    _2 = f102_len(_3);
    _5 = _1;
    _4 = f103_deref_mut(_5);
    _8 = _1.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
    _14 = _4.f1;
    _12 = _4.f0;
    _7 = T4_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
    _9 = f115_drop_run(_7, _8, _2);
    _10 = _1;
    _11 = f116_set_slot_count(_10, 0usize);
    _1.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().write(0usize);
    _12 = _0;
    _16 = f117_drop(_12);
    return ();
}

/// `core::option::impl-Option-T-2::unwrap_or<core::option::Option<u128>, impl core::option::Option::impl-Drop<u128, impl core::ops::impl-Drop-for-T<u128>>>`
#[inline]
pub unsafe fn f52_unwrap_or(mut _0: T66_Option, mut _1: T16_Option) -> T16_Option {
    let mut _2: *mut u8;
    let mut _3: T16_Option;
    let mut _4: T16_Option;
    let mut _5: ();
    let mut _6: bool;
    let mut _7: *mut u8;
    let mut _10: u32;
    let mut _11: ();
    {
        let mut storage = core::mem::MaybeUninit::<T66_Option>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _6 = false;
        _2.cast::<T66_Option>().write(_0);
        _6 = true;
        _10 = <T66_Option as rt::Enum>::variant(_2, true);
        match _10 as u32 {
            1 => {
                _6 = false;
                _4 = _2.cast::<T16_Option>().read();
                _5 = f118_drop(_1);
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
            _11 = f119_drop(_7);
        }
        _6 = false;
        return _3;
    }
    rt::unreachable()
}

/// `std::collections::btree_map::impl-BTreeMap-K-V::len<std::string::String, boy_core::input::Change, impl std::string::impl-Ord-for-String>`
/// `std::collections::btree_map::impl-BTreeMap-K-V::len<std::string::String, boy_core::anarchy::Player, impl std::string::impl-Ord-for-String>`
/// `std::collections::btree_map::impl-BTreeMap-K-V::len<std::string::String, u64, impl std::string::impl-Ord-for-String>`
#[inline]
pub unsafe fn f53_len(mut _0: *mut u8) -> usize {
    let mut _1: usize;
    let mut _2: *mut u8;
    _2 = _0;
    _1 = f120_len(_2);
    return _1;
}

/// `std::collections::btree_map::impl-BTreeMap-K-V::is_empty<std::string::String, boy_core::input::Change, impl std::string::impl-Ord-for-String>`
#[inline]
pub unsafe fn f54_is_empty(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _2: usize;
    _2 = f53_len(_0);
    _1 = _2 == 0usize;
    return _1;
}

/// `std::collections::btree_map::impl-BTreeMap-K-V-2::pop_first<std::string::String, boy_core::input::Change, impl std::string::impl-Ord-for-String, impl std::string::String::impl-Drop, impl boy_core::input::Change::impl-Drop>`
#[inline]
pub unsafe fn f55_pop_first(mut _0: *mut u8) -> T17_Option {
    let mut _1: T17_Option;
    let mut _2: *mut u8;
    _2 = _0;
    _1 = f121_pop_first(_2);
    return _1;
}

/// `core::option::impl-Option-T::is_some<boy_core::input::Batch>`
#[inline]
pub unsafe fn f56_is_some(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _5: u32;
    _5 = <T23_Option as rt::Enum>::variant(_0, true);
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

/// `boy_core::input::impl-Batch::new`
pub unsafe fn f57_new() -> T24_Batch {
    let mut _0: T24_Batch;
    let mut _1: T25_BTreeMap;
    _1 = f71_new();
    _0 = T24_Batch { f0: _1 };
    return _0;
}

/// `core::option::Option::impl-Drop::drop<boy_core::input::Batch, impl boy_core::input::Batch::impl-Drop>`
#[inline]
pub unsafe fn f58_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _4: u32;
    let mut _5: ();
    _4 = <T23_Option as rt::Enum>::variant(_0, true);
    match _4 as u32 {
        0 => {
            return ();
        }
        1 => {
            _1 = _0;
            _5 = f34_drop(_1);
            return ();
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `core::mem::replace<boy_core::input::Batch>`
#[inline]
pub unsafe fn f59_replace(mut _0: *mut u8, mut _1: T24_Batch) -> T24_Batch {
    let mut _2: T24_Batch;
    let mut _3: *mut u8;
    let mut _4: T24_Batch;
    let mut _5: *mut u8;
    let mut _6: ();
    _3 = _0;
    _5 = _3;
    _4 = _5.cast::<T24_Batch>().read();
    _3.cast::<T24_Batch>().write(_1);
    _6 = ();
    _2 = _4;
    return _2;
}

/// `std::collections::btree_map::impl-BTreeMap-K-V-2::entry<std::string::String, boy_core::input::Change, impl std::string::impl-Ord-for-String, impl std::string::String::impl-Drop, impl boy_core::input::Change::impl-Drop>`
pub unsafe fn f60_entry(mut _0: *mut u8, mut _1: T12_String) -> T71_Entry {
    let mut _2: T71_Entry;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = f123_entry(_3, _1);
    return _2;
}

/// `std::collections::btree_map::entry::impl-Entry-a-K-V::or_insert<std::string::String, boy_core::input::Change, impl std::string::impl-Ord-for-String, impl boy_core::input::Change::impl-Drop>`
pub unsafe fn f61_or_insert(mut _0: T71_Entry, mut _1: T19_Change) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: T74_OccupiedEntry;
    let mut _5: *mut u8;
    let mut _6: T72_VacantEntry;
    let mut _7: T19_Change;
    let mut _8: *mut u8;
    let mut _11: u32;
    let mut _12: ();
    {
        let mut storage = core::mem::MaybeUninit::<T19_Change>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T19_Change>().write(_1);
        _11 = rt::Enum::variant_of(&_0);
        match _11 as u32 {
            1 => {
                _4 = rt::field::<_, T74_OccupiedEntry>(&_0, 1, const { rt::pick_layout(4, 8, 8) });
                _5 = f124_into_mut(_4);
                _8 = _2;
                _12 = f88_drop(_8);
                return _5;
            }
            0 => {
                _6 = rt::field::<_, T72_VacantEntry>(&_0, 0, const { rt::pick_layout(4, 8, 8) });
                _7 = _2.cast::<T19_Change>().read();
                _3 = f126_insert(_6, _7);
            }
            _ => {
                rt::unreachable();
            }
        }
        return _3;
    }
    rt::unreachable()
}

/// `boy_core::input::coalesce`
pub unsafe fn f62_coalesce(mut _0: T19_Change, mut _1: T34_Command) -> T19_Change {
    let mut _2: T19_Change;
    let mut _3: T20_Option;
    let mut _4: bool;
    let mut _5: T20_Option;
    let mut _6: T21_Buttons;
    let mut _7: T20_Option;
    let mut _8: bool;
    let mut _9: bool;
    let mut _13: u32;
    _13 = rt::Enum::variant_of(&_1);
    match _13 as u32 {
        0 => {
            _3 = T20_Option::v0();
            _2 = T19_Change { f0: true, f1: _3, f2: false };
        }
        1 => {
            _4 = _0.f0;
            _5 = _0.f1;
            _2 = T19_Change { f0: _4, f1: _5, f2: true };
        }
        2 => {
            _6 = rt::field::<_, T21_Buttons>(&_1, 2, 0);
            _7 = T20_Option::v1(_6);
            _8 = _0.f0;
            _9 = _0.f2;
            _2 = T19_Change { f0: _8, f1: _7, f2: _9 };
        }
        _ => {
            rt::unreachable();
        }
    }
    return _2;
}

/// `alloc::vec::impl-Vec-T::with_capacity<boy_core::status::Component>`
#[inline]
pub unsafe fn f63_with_capacity(mut _0: usize) -> T8_Vec {
    let mut _1: T8_Vec;
    let mut _2: T9_Header;
    let mut _3: *mut u8;
    let mut _4: T10_Global;
    _3 = f127_allocate(_0);
    _2 = T9_Header { f0: rt::non_null_field(_3), f1: _0, f2: 0usize };
    _4 = T10_Global {  };
    _1 = T8_Vec { f0: _2, f1: _4 };
    return _1;
}

/// `boy_core::status::component`
pub unsafe fn f64_component(mut _0: T62_Label, mut _1: u128) -> T63_Component {
    let mut _2: T63_Component;
    let mut _3: T62_Label;
    let mut _4: u32;
    let mut _5: T103_Result;
    let mut _6: u128;
    _3 = _0;
    _6 = rt::Int::div(_1, 1000000u128);
    _5 = f128_try_from(_6);
    _4 = f129_unwrap_or(_5, 4294967295u32);
    _2 = T63_Component { f0: _3, f1: _4 };
    return _2;
}

/// `alloc::vec::impl-Vec-T-A::push<boy_core::status::Component, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f65_push(mut _0: *mut u8, mut _1: T63_Component) -> () {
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
        _8 = size_of::<T63_Component>();
        _7 = f130_doubled(_4, _8);
        _10 = _0.wrapping_add(const { rt::pick(12, 24) });
        _11 = rt::non_null(_2.cast::<*mut u8>().read());
        _9 = f131_grow_to(_10, _11, _4, _7);
        _2.cast::<*mut u8>().write(_9);
        _2.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().write(_7);
    }
    _13 = rt::non_null(_2.cast::<*mut u8>().read());
    _12 = f132_slot(_13, _4);
    _12.cast::<T63_Component>().write(_1);
    _14 = ();
    _15 = rt::Int::add(_4, 1usize);
    _2.wrapping_add(const { rt::pick(8, 16) }).cast::<usize>().write(_15);
    return ();
}

/// `boy_core::status::stage`
pub unsafe fn f66_stage(mut _0: *mut u8, mut _1: T62_Label, mut _2: u128, mut _3: T16_Option, mut _4: T16_Option) -> T16_Option {
    let mut _5: T16_Option;
    let mut _6: u128;
    let mut _8: *mut u8;
    let mut _9: T63_Component;
    let mut _10: T62_Label;
    let mut _11: u128;
    let mut _12: ();
    let mut _13: T16_Option;
    let mut _14: u128;
    let mut _15: u128;
    let mut _19: u32;
    'b0: {
        'b1: {
            _19 = rt::Enum::variant_of(&_3);
            match _19 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _6 = rt::field::<_, u128>(&_3, 1, 16);
            _10 = _1;
            _11 = f67_saturating_sub(_2, _6);
            _9 = f64_component(_10, _11);
            _8 = _0;
            _12 = f65_push(_8, _9);
            _19 = rt::Enum::variant_of(&_4);
            match _19 as u32 {
                1 => {
                    _15 = rt::field::<_, u128>(&_4, 1, 16);
                    _14 = f133_min(_6, _15);
                }
                0 => {
                    _14 = _6;
                }
                _ => {
                    rt::unreachable();
                }
            }
            _13 = T16_Option::v1(_14);
            return _13;
        }
    }
    _5 = _4;
    return _5;
}

/// `core::num::unsigned::arithmetic::impl-u128::saturating_sub`
#[inline]
pub unsafe fn f67_saturating_sub(mut _0: u128, mut _1: u128) -> u128 {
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

/// `core::num::unsigned::arithmetic::impl-u64::saturating_sub`
#[inline]
pub unsafe fn f68_saturating_sub(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64;
    _2 = _0.saturating_sub(_1);
    return _2;
}

/// `core::num::unsigned::arithmetic::impl-u64::saturating_add`
#[inline]
pub unsafe fn f69_saturating_add(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64;
    _2 = _0.saturating_add(_1);
    return _2;
}

/// `boy_core::stats::secs`
pub unsafe fn f70_secs(mut _0: u64) -> u64 {
    let mut _1: u64;
    let mut _2: f64;
    let mut _3: f64;
    let mut _4: f64;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T99_Duration;
    {
        let mut storage = core::mem::MaybeUninit::<T99_Duration>::uninit();
        _6 = (&raw mut storage).cast::<u8>();
        _7 = f134_from_nanos(_0);
        _6.cast::<T99_Duration>().write(_7);
        _5 = _6;
        _4 = f135_as_secs_f64(_5);
        _3 = f107_new(_4);
        _2 = f136_round(_3);
        _1 = f137_cast(_2);
    }
    return _1;
}

/// `std::collections::btree_map::impl-BTreeMap-K-V::new<std::string::String, boy_core::anarchy::Player, impl std::string::impl-Ord-for-String>`
/// `std::collections::btree_map::impl-BTreeMap-K-V::new<std::string::String, u64, impl std::string::impl-Ord-for-String>`
/// `std::collections::btree_map::impl-BTreeMap-K-V::new<std::string::String, boy_core::input::Change, impl std::string::impl-Ord-for-String>`
#[inline]
pub unsafe fn f71_new() -> T25_BTreeMap {
    let mut _0: T25_BTreeMap;
    let mut _1: T26_Sorted;
    let mut _2: T27_RawMap;
    _2 = f138_new();
    _1 = T26_Sorted { f0: _2 };
    _0 = T25_BTreeMap { f0: _1 };
    return _0;
}

/// `std::collections::btree_map::impl-BTreeMap-K-V-2::clear<std::string::String, boy_core::anarchy::Player, impl std::string::impl-Ord-for-String, impl std::string::String::impl-Drop, impl boy_core::anarchy::Player::impl-Drop>`
#[inline]
pub unsafe fn f73_clear(mut _0: *mut u8) -> () {
    let mut _1: T25_BTreeMap;
    let mut _2: *mut u8;
    let mut _6: ();
    _1 = f71_new();
    _2 = _0;
    _6 = f94_drop(_2);
    _2.cast::<T25_BTreeMap>().write(_1);
    return ();
}

/// `std::collections::btree_map::impl-BTreeMap-K-V-2::clear<std::string::String, u64, impl std::string::impl-Ord-for-String, impl std::string::String::impl-Drop, impl core::ops::impl-Drop-for-T<u64>>`
#[inline]
pub unsafe fn f74_clear(mut _0: *mut u8) -> () {
    let mut _1: T25_BTreeMap;
    let mut _2: *mut u8;
    let mut _6: ();
    _1 = f71_new();
    _2 = _0;
    _6 = f95_drop(_2);
    _2.cast::<T25_BTreeMap>().write(_1);
    return ();
}

/// `std::collections::btree_map::impl-BTreeMap-K-V::values_mut<std::string::String, boy_core::anarchy::Player, impl std::string::impl-Ord-for-String>`
#[inline]
pub unsafe fn f75_values_mut(mut _0: *mut u8) -> T77_ValuesMut {
    let mut _1: T77_ValuesMut;
    let mut _2: T78_IterMut;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = f140_iter_mut(_3);
    _1 = T77_ValuesMut { f0: _2 };
    return _1;
}

/// `std::collections::btree_map::iter::impl-Iterator-for-ValuesMut-a-K-V::next<std::string::String, boy_core::anarchy::Player>`
#[inline(always)]
pub unsafe fn f76_next(mut _0: *mut u8) -> T85_Option {
    let mut _1: T85_Option;
    let mut _2: *mut u8;
    let mut _3: T93_generated_5515cc7a453fbe40;
    let mut _4: T92_Option;
    let mut _5: *mut u8;
    let mut _6: T93_generated_5515cc7a453fbe40;
    let mut _7: T85_Option;
    let mut _8: *mut u8;
    let mut _11: u32;
    _5 = _0;
    _4 = f141_next(_5);
    _11 = rt::Enum::variant_of(&_4);
    match _11 as u32 {
        1 => {
            _6 = rt::field::<_, T93_generated_5515cc7a453fbe40>(&_4, 1, 0);
            _3 = _6;
        }
        0 => {
            _7 = T85_Option::v0();
            return _7;
        }
        _ => {
            rt::unreachable();
        }
    }
    _8 = _3.f1;
    _2 = _8;
    _1 = T85_Option::v1(rt::non_null_field(_2));
    return _1;
}

/// `std::collections::btree_map::iter::impl-Drop-for-ValuesMut-a-K-V::drop<std::string::String, boy_core::anarchy::Player>`
#[inline]
pub unsafe fn f77_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f142_drop(_1);
    return ();
}

/// `boy_core::anarchy::impl-Crowd::expire`
pub unsafe fn f78_expire(mut _0: *mut u8, mut _1: u64) -> () {
    let mut _2: *mut u8;
    let mut _3: T8_Vec;
    let mut _4: T91_Iter;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: T92_Option;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: bool;
    let mut _13: bool;
    let mut _14: u64;
    let mut _16: *mut u8;
    let mut _17: T12_String;
    let mut _18: ();
    let mut _19: T67_IntoIter;
    let mut _20: T8_Vec;
    let mut _21: *mut u8;
    let mut _22: T115_Option;
    let mut _23: *mut u8;
    let mut _24: *mut u8;
    let mut _25: T12_String;
    let mut _26: T2_Option;
    let mut _28: *mut u8;
    let mut _29: *mut u8;
    let mut _30: *mut u8;
    let mut _33: u32;
    let mut _34: ();
    {
        let mut storage = core::mem::MaybeUninit::<T8_Vec>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _3 = f143_new();
        _2.cast::<T8_Vec>().write(_3);
        _5 = _0.wrapping_add(const { rt::pick(36, 64) });
        _4 = f144_iter(_5);
        'b0: {
            'b1: {
                {
                    let mut storage = core::mem::MaybeUninit::<T91_Iter>::uninit();
                    _6 = (&raw mut storage).cast::<u8>();
                    _6.cast::<T91_Iter>().write(_4);
                    'b2: {
                        'l3: loop {
                            {
                                let mut storage = core::mem::MaybeUninit::<T92_Option>::uninit();
                                _7 = (&raw mut storage).cast::<u8>();
                                _8 = _6;
                                _9 = f145_next(_8);
                                _7.cast::<T92_Option>().write(_9);
                                _33 = <T92_Option as rt::Enum>::variant(_7, true);
                                match _33 as u32 {
                                    1 => {
                                        _10 = rt::non_null(_7.cast::<*mut u8>().read());
                                        _11 = rt::non_null(_7.wrapping_add(const { rt::pick(4, 8) }).cast::<*mut u8>().read());
                                        _14 = _11.cast::<u64>().read();
                                        _13 = f146_live(_1, _14);
                                        _12 = !_13;
                                        if _12 {
                                            _17 = f91_clone(_10);
                                            _16 = _2;
                                            _18 = f147_push(_16, _17);
                                        }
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
                    }
                    _30 = _6;
                    _34 = f88_drop(_30);
                }
                break 'b0;
            }
        }
        _20 = _2.cast::<T8_Vec>().read();
        _19 = f149_into_iter(_20);
        'b4: {
            'b5: {
                {
                    let mut storage = core::mem::MaybeUninit::<T67_IntoIter>::uninit();
                    _21 = (&raw mut storage).cast::<u8>();
                    _21.cast::<T67_IntoIter>().write(_19);
                    'b6: {
                        'l7: loop {
                            _23 = _21;
                            _22 = f150_next(_23);
                            _33 = rt::Enum::variant_of(&_22);
                            match _33 as u32 {
                                1 => {
                                    {
                                        let mut storage = core::mem::MaybeUninit::<T12_String>::uninit();
                                        _24 = (&raw mut storage).cast::<u8>();
                                        _25 = rt::field::<_, T12_String>(&_22, 1, 0);
                                        _24.cast::<T12_String>().write(_25);
                                        _29 = _24;
                                        _28 = _0.wrapping_add(const { rt::pick(36, 64) });
                                        _26 = f151_remove(_28, _29);
                                        _30 = _24;
                                        _34 = f49_drop(_30);
                                    }
                                }
                                0 => {
                                    break 'b6;
                                }
                                _ => {
                                    rt::unreachable();
                                }
                            }
                        }
                    }
                    _30 = _21;
                    _34 = f152_drop(_30);
                }
                break 'b4;
            }
        }
    }
    return ();
}

/// `std::collections::btree_map::impl-IntoIterator-for-BTreeMap-K-V::into_iter<std::string::String, boy_core::input::Change, impl std::string::impl-Ord-for-String, impl std::string::String::impl-Drop, impl boy_core::input::Change::impl-Drop>`
pub unsafe fn f79_into_iter(mut _0: T25_BTreeMap) -> T86_IntoIter {
    let mut _1: T86_IntoIter;
    let mut _2: T27_RawMap;
    _2 = f153_into_raw(_0);
    _1 = f154_into_iter(_2);
    return _1;
}

/// `std::collections::btree_map::impl-Iterator-for-IntoIter-K-V::next<std::string::String, boy_core::input::Change, impl std::string::String::impl-Drop, impl boy_core::input::Change::impl-Drop>`
#[inline(always)]
pub unsafe fn f80_next(mut _0: *mut u8) -> T17_Option {
    let mut _1: T17_Option;
    let mut _2: *mut u8;
    _2 = _0;
    _1 = f155_next(_2);
    return _1;
}

/// `boy_core::anarchy::impl-Crowd::apply`
pub unsafe fn f81_apply(mut _0: *mut u8, mut _1: T12_String, mut _2: T19_Change, mut _3: u64, mut _4: u128, mut _5: u128) -> () {
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: bool;
    let mut _10: T117_Option;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: T2_Option;
    let mut _16: *mut u8;
    let mut _17: *mut u8;
    let mut _18: T21_Buttons;
    let mut _19: bool;
    let mut _20: u8;
    let mut _21: u8;
    let mut _22: T117_Option;
    let mut _24: *mut u8;
    let mut _25: *mut u8;
    let mut _26: T2_Option;
    let mut _28: *mut u8;
    let mut _29: *mut u8;
    let mut _30: T117_Option;
    let mut _32: *mut u8;
    let mut _33: T12_String;
    let mut _34: *mut u8;
    let mut _35: T61_Player;
    let mut _36: bool;
    let mut _37: bool;
    let mut _38: bool;
    let mut _39: T2_Option;
    let mut _40: T30_Block;
    let mut _41: *mut u8;
    let mut _42: *mut u8;
    let mut _43: T71_Entry;
    let mut _44: *mut u8;
    let mut _45: T12_String;
    let mut _46: u64;
    let mut _47: bool;
    let mut _48: *mut u8;
    let mut _51: u32;
    let mut _52: ();
    {
        let mut storage = core::mem::MaybeUninit::<T12_String>::uninit();
        _6 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T19_Change>::uninit();
            _7 = (&raw mut storage).cast::<u8>();
            {
                let mut storage = core::mem::MaybeUninit::<u64>::uninit();
                _8 = (&raw mut storage).cast::<u8>();
                _47 = false;
                _6.cast::<T12_String>().write(_1);
                _47 = true;
                _7.cast::<T19_Change>().write(_2);
                _8.cast::<u64>().write(_3);
                _9 = _7.wrapping_add(const { rt::pick_layout(128, 144, 144) }).cast::<bool>().read();
                if _9 {
                    _13 = _6;
                    _12 = _0.wrapping_add(const { rt::pick(4, 8) });
                    _10 = f156_remove(_12, _13);
                    _17 = _6;
                    _16 = _0.wrapping_add(const { rt::pick(36, 64) });
                    _14 = f151_remove(_16, _17);
                }
                'b0: {
                    'b1: {
                        _51 = <T20_Option as rt::Enum>::variant(_7, true);
                        match _51 as u32 {
                            1 => {
                            }
                            _ => {
                                break 'b1;
                            }
                        }
                        _18 = _7.cast::<T21_Buttons>().read();
                        _20 = _18.f0;
                        _21 = _0.read();
                        _19 = _20 >= _21;
                        if _19 {
                            _25 = _6;
                            _24 = _0.wrapping_add(const { rt::pick(4, 8) });
                            _22 = f156_remove(_24, _25);
                            _29 = _6;
                            _28 = _0.wrapping_add(const { rt::pick(36, 64) });
                            _26 = f151_remove(_28, _29);
                            if _47 {
                                _48 = _6;
                                _52 = f49_drop(_48);
                            }
                            _47 = false;
                            return ();
                        }
                        _34 = _6;
                        _33 = f91_clone(_34);
                        _35 = T61_Player { f0: _18, a1: [], f1: _4, a2: [], f2: _5 };
                        _32 = _0.wrapping_add(const { rt::pick(4, 8) });
                        _30 = f157_insert(_32, _33, _35);
                        break 'b0;
                    }
                }
                'b2: {
                    'b3: {
                        _36 = _7.wrapping_add(const { rt::pick_layout(129, 145, 145) }).cast::<bool>().read();
                        if _36 {
                        } else {
                            break 'b3;
                        }
                        _39 = _0.wrapping_add(const { rt::pick_layout(68, 72, 120) }).cast::<T2_Option>().read();
                        _41 = _8;
                        _40 = T30_Block { f0: rt::non_null_field(_41) };
                        _38 = f158_is_some_and(_39, _40);
                        _37 = !_38;
                        if _37 {
                        } else {
                            break 'b3;
                        }
                        _44 = _0.wrapping_add(const { rt::pick(36, 64) });
                        _45 = _6.cast::<T12_String>().read();
                        _47 = false;
                        _43 = f159_entry(_44, _45);
                        _46 = _8.cast::<u64>().read();
                        _42 = f160_or_insert(_43, _46);
                        break 'b2;
                    }
                }
                if _47 {
                    _48 = _6;
                    _52 = f49_drop(_48);
                }
                _47 = false;
                return ();
            }
        }
    }
    rt::unreachable()
}

/// `core::option::Option::impl-Drop::drop<generated_5515cc7a453fbe40<std::string::String, boy_core::input::Change>, impl core::ops::impl-Drop-for-A-B<std::string::String, boy_core::input::Change, impl std::string::String::impl-Drop, impl boy_core::input::Change::impl-Drop>>`
#[inline]
pub unsafe fn f82_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _4: u32;
    let mut _5: ();
    _4 = <T17_Option as rt::Enum>::variant(_0, true);
    match _4 as u32 {
        0 => {
            return ();
        }
        1 => {
            _1 = _0;
            _5 = f161_drop(_1);
            return ();
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `std::collections::btree_map::IntoIter::impl-Drop::drop<std::string::String, boy_core::input::Change, impl std::string::String::impl-Drop, impl boy_core::input::Change::impl-Drop>`
#[inline]
pub unsafe fn f83_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f162_drop(_1);
    return ();
}

/// `boy_core::anarchy::impl-Crowd::tally`
pub unsafe fn f84_tally(mut _0: *mut u8) -> T39_Tally {
    let mut _1: T39_Tally;
    let mut _2: u64;
    let mut _3: u64;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: T91_Iter;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: T92_Option;
    let mut _12: *mut u8;
    let mut _13: bool;
    let mut _14: bool;
    let mut _15: *mut u8;
    let mut _16: u8;
    let mut _17: u64;
    let mut _18: usize;
    let mut _19: *mut u8;
    let mut _20: *mut u8;
    let mut _23: u32;
    let mut _24: ();
    _5 = _0.wrapping_add(const { rt::pick(36, 64) });
    _4 = f53_len(_5);
    _2 = _4 as u64;
    _3 = 0u64;
    _7 = _0.wrapping_add(const { rt::pick(36, 64) });
    _6 = f144_iter(_7);
    'b0: {
        'b1: {
            {
                let mut storage = core::mem::MaybeUninit::<T91_Iter>::uninit();
                _8 = (&raw mut storage).cast::<u8>();
                _8.cast::<T91_Iter>().write(_6);
                'b2: {
                    'l3: loop {
                        {
                            let mut storage = core::mem::MaybeUninit::<T92_Option>::uninit();
                            _9 = (&raw mut storage).cast::<u8>();
                            _10 = _8;
                            _11 = f145_next(_10);
                            _9.cast::<T92_Option>().write(_11);
                            _23 = <T92_Option as rt::Enum>::variant(_9, true);
                            match _23 as u32 {
                                1 => {
                                    _12 = rt::non_null(_9.cast::<*mut u8>().read());
                                    _15 = _0.wrapping_add(const { rt::pick(4, 8) });
                                    _14 = f164_contains_key(_15, _12);
                                    _13 = !_14;
                                    if _13 {
                                        _3 = rt::Int::add(_3, 1u64);
                                    }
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
                }
                _20 = _8;
                _24 = f88_drop(_20);
            }
            break 'b0;
        }
    }
    _16 = _0.read();
    _19 = _0.wrapping_add(const { rt::pick(4, 8) });
    _18 = f53_len(_19);
    _17 = _18 as u64;
    _1 = f165_tally(_16, _17, _3, _2);
    return _1;
}

/// `std::collections::btree_map::impl-BTreeMap-K-V::iter<std::string::String, boy_core::anarchy::Player, impl std::string::impl-Ord-for-String>`
#[inline]
pub unsafe fn f85_iter(mut _0: *mut u8) -> T91_Iter {
    let mut _1: T91_Iter;
    let mut _2: *mut u8;
    _2 = _0;
    _1 = f166_iter(_2);
    return _1;
}

/// `std::collections::btree_map::iter::impl-Iterator-for-Iter-a-K-V::next<std::string::String, boy_core::anarchy::Player>`
#[inline(always)]
pub unsafe fn f86_next(mut _0: *mut u8) -> T92_Option {
    let mut _1: T92_Option;
    let mut _2: T93_generated_5515cc7a453fbe40;
    let mut _3: T92_Option;
    let mut _4: *mut u8;
    let mut _5: T93_generated_5515cc7a453fbe40;
    let mut _6: T92_Option;
    let mut _7: usize;
    let mut _8: usize;
    let mut _12: u32;
    _4 = _0;
    _3 = f167_next(_4);
    _12 = rt::Enum::variant_of(&_3);
    match _12 as u32 {
        1 => {
            _5 = rt::field::<_, T93_generated_5515cc7a453fbe40>(&_3, 1, 0);
            _2 = _5;
        }
        0 => {
            _6 = T92_Option::v0();
            return _6;
        }
        _ => {
            rt::unreachable();
        }
    }
    _7 = _0.wrapping_add(const { rt::pick(64, 112) }).cast::<usize>().read();
    _8 = rt::Int::sub(_7, 1usize);
    _0.wrapping_add(const { rt::pick(64, 112) }).cast::<usize>().write(_8);
    _1 = T92_Option::v1(_2);
    return _1;
}

/// `core::option::impl-Option-T-3::is_none_or<u8, boy_core::anarchy::impl-Crowd::union::closure-1<non_null>, impl boy_core::anarchy::impl-Crowd::union::closure-1::FnOnce, impl core::ops::impl-Drop-for-T<boy_core::anarchy::impl-Crowd::union::closure-1<non_null>>>`
#[inline]
pub unsafe fn f87_is_none_or(mut _0: T57_Option, mut _1: T30_Block) -> bool {
    let mut _2: *mut u8;
    let mut _3: bool;
    let mut _4: u8;
    let mut _5: T30_Block;
    let mut _6: T122_generated_f8fa5e1c5000811a;
    let mut _7: bool;
    let mut _8: *mut u8;
    let mut _11: u32;
    let mut _12: ();
    {
        let mut storage = core::mem::MaybeUninit::<T30_Block>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _7 = false;
        _2.cast::<T30_Block>().write(_1);
        _7 = true;
        _11 = rt::Enum::variant_of(&_0);
        match _11 as u32 {
            1 => {
                _4 = rt::field::<_, u8>(&_0, 1, 1);
                _5 = _2.cast::<T30_Block>().read();
                _7 = false;
                _6 = T122_generated_f8fa5e1c5000811a { f0: _4 };
                _3 = f168_call_once(_5, _6);
            }
            0 => {
                _3 = true;
            }
            _ => {
                rt::unreachable();
            }
        }
        if _7 {
            _8 = _2;
            _12 = f88_drop(_8);
        }
        _7 = false;
        return _3;
    }
    rt::unreachable()
}

/// `std::collections::btree_map::iter::Iter::impl-Drop::drop<std::string::String, boy_core::anarchy::Player>`
/// `boy_core::input::Change::impl-Drop::drop`
/// `std::collections::btree_map::iter::Iter::impl-Drop::drop<std::string::String, u64>`
/// `core::ops::impl-Drop-for-T::drop<boy_core::anarchy::impl-Crowd::union::closure-1<non_null>>`
/// `core::time::floats::TryFromFloatSecsError::impl-Drop::drop`
/// `core::ops::impl-Drop-for-T::drop<alloc::alloc::Global>`
/// `core::ops::impl-Drop-for-T::drop<f64>`
/// `core::ops::impl-Drop-for-T::drop<u32>`
/// `std::collections::btree_map::lending::impl-Drop-for-EntriesMut-a-K-V::drop<std::string::String, boy_core::anarchy::Player>`
/// `core::ops::impl-Drop-for-T::drop<boy_core::anarchy::impl-Crowd::apply::closure-1<non_null>>`
/// `core::ops::impl-Drop-for-T::drop<u64>`
/// `core::ops::impl-Drop-for-T::drop<u8>`
/// `core::slot::impl-Drop-for-Slot-T::drop<generated_5515cc7a453fbe40<std::string::String, f64>>`
/// `core::ops::impl-Drop-for-T::drop<u128>`
/// `std::collections::focus::impl-Drop-for-Unshared-a-K::drop<std::string::String>`
/// `core::ops::impl-Drop-for-T::drop<core::num::TryFromIntError>`
/// `std::collections::btree_map::block::impl-Drop-for-Block-K-V::drop<std::string::String, boy_core::input::Change>`
/// `core::slot::impl-Drop-for-Slot-T::drop<std::string::String>`
/// `core::ops::impl-Drop-for-T::drop<std::collections::btree_map::position::Position>`
/// `core::ops::impl-Drop-for-T::drop<()>`
/// `boy_core::anarchy::Player::impl-Drop::drop`
/// `std::collections::btree_map::block::impl-Drop-for-Block-K-V::drop<std::string::String, boy_core::anarchy::Player>`
/// `std::collections::btree_map::block::impl-Drop-for-Block-K-V::drop<std::string::String, u64>`
/// `core::slot::impl-Drop-for-Slot-T::drop<boy_core::input::Change>`
/// `core::slot::impl-Drop-for-Slot-T::drop<u64>`
/// `core::slot::impl-Drop-for-Slot-T::drop<boy_core::anarchy::Player>`
#[inline]
pub unsafe fn f88_drop(mut _0: *mut u8) -> () {
    return ();
}

/// `alloc::vec::impl-Vec-T::with_capacity<generated_5515cc7a453fbe40<std::string::String, boy_core::anarchy::Player>>`
#[inline]
pub unsafe fn f90_with_capacity(mut _0: usize) -> T8_Vec {
    let mut _1: T8_Vec;
    let mut _2: T9_Header;
    let mut _3: *mut u8;
    let mut _4: T10_Global;
    _3 = f171_allocate(_0);
    _2 = T9_Header { f0: rt::non_null_field(_3), f1: _0, f2: 0usize };
    _4 = T10_Global {  };
    _1 = T8_Vec { f0: _2, f1: _4 };
    return _1;
}

/// `std::string::impl-Clone-for-String::clone`
#[inline]
pub unsafe fn f91_clone(mut _0: *mut u8) -> T12_String {
    let mut _1: T12_String;
    let mut _2: *mut u8;
    let mut _3: usize;
    let mut _4: T12_String;
    let mut _6: *mut u8;
    let mut _7: T3_RefStr;
    let mut _8: ();
    {
        let mut storage = core::mem::MaybeUninit::<T12_String>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _3 = f172_len(_0);
        _4 = f173_with_capacity(_3);
        _2.cast::<T12_String>().write(_4);
        _7 = f105_as_str(_0);
        _6 = _2;
        _8 = f174_push_str(_6, _7);
        _1 = _2.cast::<T12_String>().read();
    }
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::push<generated_5515cc7a453fbe40<std::string::String, boy_core::anarchy::Player>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f92_push(mut _0: *mut u8, mut _1: T60_generated_5515cc7a453fbe40) -> () {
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
        _8 = size_of::<T60_generated_5515cc7a453fbe40>();
        _7 = f130_doubled(_4, _8);
        _10 = _0.wrapping_add(const { rt::pick(12, 24) });
        _11 = rt::non_null(_2.cast::<*mut u8>().read());
        _9 = f175_grow_to(_10, _11, _4, _7);
        _2.cast::<*mut u8>().write(_9);
        _2.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().write(_7);
    }
    _13 = rt::non_null(_2.cast::<*mut u8>().read());
    _12 = f176_slot(_13, _4);
    _12.cast::<T60_generated_5515cc7a453fbe40>().write(_1);
    _14 = ();
    _15 = rt::Int::add(_4, 1usize);
    _2.wrapping_add(const { rt::pick(8, 16) }).cast::<usize>().write(_15);
    return ();
}

/// `std::collections::btree_map::impl-Drop-for-BTreeMap-K-V::drop<std::string::String, boy_core::input::Change, impl std::string::String::impl-Drop, impl boy_core::input::Change::impl-Drop, impl std::string::impl-Ord-for-String>`
#[inline]
pub unsafe fn f93_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f177_drop(_1);
    return ();
}

/// `std::collections::btree_map::impl-Drop-for-BTreeMap-K-V::drop<std::string::String, boy_core::anarchy::Player, impl std::string::String::impl-Drop, impl boy_core::anarchy::Player::impl-Drop, impl std::string::impl-Ord-for-String>`
#[inline]
pub unsafe fn f94_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f178_drop(_1);
    return ();
}

/// `std::collections::btree_map::impl-Drop-for-BTreeMap-K-V::drop<std::string::String, u64, impl std::string::String::impl-Drop, impl core::ops::impl-Drop-for-T<u64>, impl std::string::impl-Ord-for-String>`
#[inline]
pub unsafe fn f95_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f179_drop(_1);
    return ();
}

/// `core::num::unsigned::arithmetic::impl-u64::checked_add`
#[inline]
pub unsafe fn f96_checked_add(mut _0: u64, mut _1: u64) -> T2_Option {
    let mut _2: T2_Option;
    let mut _3: bool;
    let mut _4: u64;
    let mut _5: u64;
    _4 = !_0;
    _3 = _1 > _4;
    if _3 {
        _2 = T2_Option::v0();
    } else {
        _5 = rt::Int::add(_0, _1);
        _2 = T2_Option::v1(_5);
    }
    return _2;
}

/// `core::slice::impl-RefSlice-a-T-3::len<u8>`
/// `core::slice::impl-RefSlice-a-T-3::len<std::string::String>`
/// `core::slice::impl-RefSlice-a-T-3::len<std::collections::btree_map::node::Node<std::string::String, boy_core::input::Change>>`
/// `core::slice::impl-RefSlice-a-T-3::len<std::collections::btree_map::node::Node<std::string::String, boy_core::anarchy::Player>>`
/// `core::slice::impl-RefSlice-a-T-3::len<std::collections::btree_map::node::Node<std::string::String, u64>>`
/// `core::slice::impl-RefSlice-a-T-3::len<core::slot::Slot<std::string::String>>`
/// `core::slice::impl-RefSlice-a-T-3::len<core::slot::Slot<boy_core::input::Change>>`
/// `core::slice::impl-RefSlice-a-T-3::len<core::slot::Slot<u64>>`
/// `core::slice::impl-RefSlice-a-T-3::len<core::slot::Slot<boy_core::anarchy::Player>>`
#[inline]
pub unsafe fn f97_len(mut _0: T4_RefSlice) -> usize {
    let mut _1: usize;
    _1 = _0.f1;
    return _1;
}

/// `core::cmp::scalars::impl-PartialEq-for-u8::eq`
/// `core::cmp::scalars::impl-Scalar-for-u8::same`
#[inline]
pub unsafe fn f98_eq(mut _0: *mut u8, mut _1: *mut u8) -> bool {
    let mut _2: bool;
    let mut _3: u8;
    let mut _4: u8;
    _3 = _0.read();
    _4 = _1.read();
    _2 = _3 == _4;
    return _2;
}

/// `core::slice::impl-RefSlice-a-T::split_at<u8>`
#[inline]
pub unsafe fn f99_split_at(mut _0: T4_RefSlice, mut _1: usize) -> T96_generated_5515cc7a453fbe40 {
    let mut _2: T96_generated_5515cc7a453fbe40;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: T4_RefSlice;
    let mut _7: T4_RefSlice;
    let mut _8: T4_RefSlice;
    let mut _9: T4_RefSlice;
    let mut _10: *mut u8;
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _14: usize;
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = f180_element(_3, _1);
    _7 = T4_RefSlice { f0: rt::non_null_field(_3), f1: _1 };
    _14 = _7.f1;
    _12 = _7.f0;
    _6 = T4_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
    _10 = _5;
    _11 = rt::Int::sub(_4, _1);
    _9 = T4_RefSlice { f0: rt::non_null_field(_10), f1: _11 };
    _14 = _9.f1;
    _12 = _9.f0;
    _8 = T4_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
    _2 = T96_generated_5515cc7a453fbe40 { f0: _6, f1: _8 };
    return _2;
}

/// `core::cmp::blocks::contains<u8, impl core::cmp::scalars::impl-PartialEq-for-u8>`
#[inline(never)]
pub unsafe fn f100_contains(mut _0: T4_RefSlice, mut _1: *mut u8) -> bool {
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: T123_Option;
    let mut _6: T4_RefSlice;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: T95_generated_5515cc7a453fbe40;
    let mut _10: usize;
    let mut _11: bool;
    let mut _12: bool;
    let mut _13: *mut u8;
    let mut _14: usize;
    let mut _15: *mut u8;
    let mut _17: usize;
    let mut _18: u32;
    let mut _21: *mut u8;
    'b0: {
        'b1: {
            _17 = _0.f1;
            _15 = _0.f0;
            _6 = T4_RefSlice { f0: rt::non_null_field(_15), f1: _17 };
            _5 = f181_contains_in_bulk(_6, _1);
            _18 = rt::Enum::variant_of(&_5);
            match _18 as u32 {
                1 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _7 = rt::field::<_, bool>(&_5, 1, 0);
            _8 = _7;
            return _8;
        }
    }
    _10 = f97_len(_0);
    _9 = T95_generated_5515cc7a453fbe40 { f0: 0usize, f1: _10 };
    _3 = _9.f0;
    _4 = _9.f1;
    'b2: {
        'l3: loop {
            _11 = _3 < _4;
            if _11 {
                _14 = _3;
                _17 = _0.f1;
                _15 = _0.f0;
                _17 = rt::Int::sub(_17, _14);
                _17 = rt::Int::sub(_17, 1usize);
                _21 = _15.wrapping_add(_14);
                _13 = _21;
                _12 = f98_eq(_13, _1);
                if _12 {
                    return true;
                }
                _3 = rt::Int::add(_3, 1usize);
            } else {
                break 'b2;
            }
        }
    }
    _2 = false;
    return _2;
}

/// `alloc::vec::into_iter::impl-IntoIter-T-A::new<generated_5515cc7a453fbe40<std::string::String, f64>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f101_new(mut _0: T8_Vec) -> T67_IntoIter {
    let mut _1: T67_IntoIter;
    let mut _2: T8_Vec;
    _2 = f182_into_slots(_0);
    _1 = T67_IntoIter { f0: _2, f1: 0usize };
    return _1;
}

/// `alloc::vec::impl-Vec-T-A-2::len<core::slot::Slot<generated_5515cc7a453fbe40<std::string::String, f64>>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::impl-Vec-T-A-2::len<core::slot::Slot<std::string::String>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::impl-Vec-T-A-2::len<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::impl-Vec-T-A-2::len<std::collections::btree_map::node::Node<std::string::String, boy_core::input::Change>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::impl-Vec-T-A-2::len<std::collections::btree_map::node::Node<std::string::String, boy_core::anarchy::Player>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::impl-Vec-T-A-2::len<std::collections::btree_map::node::Node<std::string::String, u64>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f102_len(mut _0: *mut u8) -> usize {
    let mut _1: usize;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = _3;
    _1 = _2.wrapping_add(const { rt::pick(8, 16) }).cast::<usize>().read();
    return _1;
}

/// `alloc::vec::impl-DerefSliceMut-for-Vec-T-A::deref_mut<core::slot::Slot<generated_5515cc7a453fbe40<std::string::String, f64>>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f103_deref_mut(mut _0: *mut u8) -> T4_RefSlice {
    let mut _1: T4_RefSlice;
    let mut _2: T4_RefSlice;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T4_RefSlice;
    let mut _6: T4_RefSlice;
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
    _6 = f183_from_raw_parts_mut(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T4_RefSlice { f0: rt::non_null_field(_10), f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T4_RefSlice { f0: rt::non_null_field(_10), f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T4_RefSlice { f0: rt::non_null_field(_10), f1: _12 };
    return _1;
}

/// `core::slot::impl-Slot-T-2::take<generated_5515cc7a453fbe40<std::string::String, f64>>`
#[inline]
pub unsafe fn f104_take(mut _0: *mut u8) -> T11_generated_5515cc7a453fbe40 {
    let mut _1: T11_generated_5515cc7a453fbe40;
    let mut _2: *mut u8;
    _2 = _0;
    _1 = _2.cast::<T11_generated_5515cc7a453fbe40>().read();
    return _1;
}

/// `std::string::impl-String::as_str`
#[inline]
pub unsafe fn f105_as_str(mut _0: *mut u8) -> T3_RefStr {
    let mut _1: T3_RefStr;
    let mut _2: T4_RefSlice;
    let mut _3: T4_RefSlice;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _7: usize;
    _4 = _0;
    _3 = f184_as_slice(_4);
    _7 = _3.f1;
    _5 = _3.f0;
    _2 = T4_RefSlice { f0: rt::non_null_field(_5), f1: _7 };
    _1 = f185_from_utf8_unchecked(_2);
    return _1;
}

/// `boy_core::input::stages::string-0`
pub static S5_string_0: rt::Static<[u8; 8]> = rt::Static::new(unsafe { *b"received" });

/// `core::slice::comparing::are_equal`
#[inline]
pub unsafe fn f106_are_equal(mut _0: T4_RefSlice, mut _1: T4_RefSlice) -> bool {
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: i8;
    let mut _7: T4_RefSlice;
    let mut _8: T4_RefSlice;
    let mut _9: *mut u8;
    let mut _11: usize;
    _3 = f97_len(_0);
    _5 = f97_len(_1);
    _4 = _3 != _5;
    if _4 {
        return false;
    }
    _11 = _0.f1;
    _9 = _0.f0;
    _7 = T4_RefSlice { f0: rt::non_null_field(_9), f1: _11 };
    _11 = _1.f1;
    _9 = _1.f0;
    _8 = T4_RefSlice { f0: rt::non_null_field(_9), f1: _11 };
    _6 = f186_compare_starts(_7, _8, _3);
    _2 = _6 == 0i8;
    return _2;
}

/// `core::num::impl-MaybeNan-f64::new`
#[inline]
pub unsafe fn f107_new(mut _0: f64) -> f64 {
    let mut _1: f64;
    _1 = _0 as f64;
    return _1;
}

/// `core::num::impl-MaybeNan-f64::to_bits`
#[inline]
pub unsafe fn f108_to_bits(mut _0: f64) -> u64 {
    let mut _1: u64;
    let mut _2: f64;
    _2 = _0;
    _1 = _2.to_bits();
    return _1;
}

/// `core::num::impl-f64::from_bits`
#[inline]
pub unsafe fn f109_from_bits(mut _0: u64) -> f64 {
    let mut _1: f64;
    _1 = f64::from_bits(_0);
    return _1;
}

/// `core::time::floats::impl-Duration::try_from_secs_f64`
#[inline]
pub unsafe fn f110_try_from_secs_f64(mut _0: f64) -> T101_Result {
    let mut _1: T101_Result;
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: T99_Duration;
    let mut _5: T102_TryFromFloatSecsError;
    let mut _6: bool;
    'b0: {
        'b1: {
            _2 = f64::from_bits(0x0) <= _0;
            if _2 {
            } else {
                break 'b1;
            }
            _3 = _0 < f64::from_bits(0x43f0000000000000);
            if _3 {
            } else {
                break 'b1;
            }
            _4 = f187_nearest(_0);
            _1 = T101_Result::v0(_4);
            break 'b0;
        }
        _6 = _0 < f64::from_bits(0x0);
        _5 = T102_TryFromFloatSecsError { f0: _6 };
        _1 = T101_Result::v1(_5);
    }
    return _1;
}

/// `core::result::impl-Result-T-E::ok<core::time::Duration, core::time::floats::TryFromFloatSecsError, impl core::time::floats::TryFromFloatSecsError::impl-Drop>`
#[inline]
pub unsafe fn f111_ok(mut _0: T101_Result) -> T100_Option {
    let mut _1: *mut u8;
    let mut _2: T100_Option;
    let mut _3: T99_Duration;
    let mut _4: bool;
    let mut _5: *mut u8;
    let mut _8: u32;
    let mut _9: ();
    {
        let mut storage = core::mem::MaybeUninit::<T101_Result>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _4 = false;
        _1.cast::<T101_Result>().write(_0);
        _8 = <T101_Result as rt::Enum>::variant(_1, true);
        match _8 as u32 {
            0 => {
                _3 = _1.wrapping_add(const { rt::pick_layout(4, 8, 8) }).cast::<T99_Duration>().read();
                _2 = T100_Option::v1(_3);
            }
            1 => {
                _4 = true;
                _2 = T100_Option::v0();
            }
            _ => {
                rt::unreachable();
            }
        }
        if _4 {
            _5 = _1.wrapping_add(1);
            _9 = f88_drop(_5);
        }
        _4 = false;
        return _2;
    }
    rt::unreachable()
}

/// `core::time::impl-Duration::as_nanos`
#[inline]
pub unsafe fn f112_as_nanos(mut _0: *mut u8) -> u128 {
    let mut _1: u128;
    let mut _2: u128;
    let mut _3: u128;
    let mut _4: u128;
    let mut _5: u32;
    let mut _6: u64;
    _6 = _0.cast::<u64>().read();
    _3 = _6 as u128;
    _2 = rt::Int::mul(_3, 1000000000u128);
    _5 = f189_subsec_nanos(_0);
    _4 = _5 as u128;
    _1 = rt::Int::add(_2, _4);
    return _1;
}

/// `boy_core::input::stages::string-1`
pub static S6_string_1: rt::Static<[u8; 7]> = rt::Static::new(unsafe { *b"decoded" });

/// `boy_core::input::stages::string-2`
pub static S7_string_2: rt::Static<[u8; 8]> = rt::Static::new(unsafe { *b"rendered" });

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<u8, alloc::alloc::Global, impl core::ops::impl-Drop-for-T<u8>, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f113_drop(mut _0: *mut u8) -> () {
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
    _4 = f190_truncate(_3, 0usize);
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
        _10 = f191_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(const { rt::pick(12, 24) });
        _14 = _5.cast::<T10_Global>().read();
        _12.cast::<T10_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(const { rt::pick(12, 24) });
    _19 = f88_drop(_15);
    return ();
}

/// `core::ops::impl-Drop-for-A-B::drop<std::string::String, f64, impl std::string::String::impl-Drop, impl core::ops::impl-Drop-for-T<f64>>`
/// `core::ops::impl-Drop-for-A-B::drop<std::string::String, u64, impl std::string::String::impl-Drop, impl core::ops::impl-Drop-for-T<u64>>`
#[inline]
pub unsafe fn f114_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f49_drop(_1);
    _1 = _0.wrapping_add(const { rt::pick_layout(12, 16, 24) });
    _5 = f88_drop(_1);
    return ();
}

/// `alloc::vec::gap::drop_run<generated_5515cc7a453fbe40<std::string::String, f64>, impl core::ops::impl-Drop-for-A-B<std::string::String, f64, impl std::string::String::impl-Drop, impl core::ops::impl-Drop-for-T<f64>>>`
#[inline]
pub unsafe fn f115_drop_run(mut _0: T4_RefSlice, mut _1: usize, mut _2: usize) -> () {
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: bool;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: ();
    let mut _9: *mut u8;
    let mut _11: usize;
    let mut _15: *mut u8;
    _4 = f194_needs_drop();
    _3 = !_4;
    if _3 {
        return ();
    }
    'b0: {
        'l1: loop {
            _5 = _1 != _2;
            if _5 {
                _6 = _1;
                _11 = _0.f1;
                _9 = _0.f0;
                _11 = rt::Int::sub(_11, _6);
                _11 = rt::Int::sub(_11, 1usize);
                _15 = _9.cast::<T97_Slot>().wrapping_add(_6).cast::<u8>();
                _7 = _15;
                _8 = f195_clear(_7);
                _1 = rt::Int::add(_1, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::slots::impl-Vec-Slot-T-A-2::set_slot_count<generated_5515cc7a453fbe40<std::string::String, f64>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::slots::impl-Vec-Slot-T-A-2::set_slot_count<std::string::String, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f116_set_slot_count(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: bool;
    _3 = _0;
    _2 = _3;
    _4 = _2.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
    _6 = _1 < _4;
    if _6 {
        _5 = _1;
    } else {
        _5 = _4;
    }
    _2.wrapping_add(const { rt::pick(8, 16) }).cast::<usize>().write(_5);
    return ();
}

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<core::slot::Slot<generated_5515cc7a453fbe40<std::string::String, f64>>, alloc::alloc::Global, impl core::slot::impl-Drop-for-Slot-T<generated_5515cc7a453fbe40<std::string::String, f64>>, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f117_drop(mut _0: *mut u8) -> () {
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
    _4 = f196_truncate(_3, 0usize);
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
        _10 = f197_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(const { rt::pick(12, 24) });
        _14 = _5.cast::<T10_Global>().read();
        _12.cast::<T10_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(const { rt::pick(12, 24) });
    _19 = f88_drop(_15);
    return ();
}

/// `core::mem::drop<core::option::Option<u128>, impl core::option::Option::impl-Drop<u128, impl core::ops::impl-Drop-for-T<u128>>>`
#[inline]
pub unsafe fn f118_drop(mut _0: T16_Option) -> () {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _6: ();
    {
        let mut storage = core::mem::MaybeUninit::<T16_Option>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T16_Option>().write(_0);
        _2 = _1;
        _6 = f198_drop(_2);
        return ();
    }
    rt::unreachable()
}

/// `core::option::Option::impl-Drop::drop<core::option::Option<u128>, impl core::option::Option::impl-Drop<u128, impl core::ops::impl-Drop-for-T<u128>>>`
#[inline]
pub unsafe fn f119_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _4: u32;
    let mut _5: ();
    _4 = <T66_Option as rt::Enum>::variant(_0, true);
    match _4 as u32 {
        0 => {
            return ();
        }
        1 => {
            _1 = _0;
            _5 = f198_drop(_1);
            return ();
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `std::collections::btree_map::raw::impl-RawMap-K-V::len<std::string::String, boy_core::input::Change>`
/// `std::collections::btree_map::raw::impl-RawMap-K-V::len<std::string::String, boy_core::anarchy::Player>`
/// `std::collections::btree_map::raw::impl-RawMap-K-V::len<std::string::String, u64>`
pub unsafe fn f120_len(mut _0: *mut u8) -> usize {
    let mut _1: usize;
    _1 = _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().read();
    return _1;
}

/// `std::collections::btree_map::leaves::impl-RawMap-K-V-2::pop_first<std::string::String, boy_core::input::Change, impl std::string::String::impl-Drop, impl boy_core::input::Change::impl-Drop>`
#[inline]
pub unsafe fn f121_pop_first(mut _0: *mut u8) -> T17_Option {
    let mut _1: T17_Option;
    let mut _2: usize;
    let mut _3: *mut u8;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: T17_Option;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: bool;
    let mut _10: usize;
    let mut _11: *mut u8;
    let mut _12: T17_Option;
    let mut _13: *mut u8;
    let mut _14: usize;
    let mut _15: usize;
    let mut _16: *mut u8;
    _5 = _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().read();
    _4 = _5 == 0usize;
    if _4 {
        _6 = T17_Option::v0();
        return _6;
    }
    _7 = _0;
    _2 = f199_least_in_leaf(_7);
    _8 = _0;
    _3 = f200_end_leaf_mut(_8, true);
    _11 = _3;
    _10 = f201_len(_11);
    _9 = _10 <= _2;
    if _9 {
        _13 = _0;
        _12 = f202_pop_first_and_mend(_13);
        return _12;
    }
    _15 = _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().read();
    _14 = f203_one_fewer(_15);
    _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().write(_14);
    _16 = _3;
    _1 = f204_pop_first(_16);
    return _1;
}

/// `std::collections::btree_map::entry::impl-Sorted-K-V::entry<std::string::String, boy_core::input::Change, impl std::string::impl-Ord-for-String, impl std::string::String::impl-Drop>`
#[inline]
pub unsafe fn f123_entry(mut _0: *mut u8, mut _1: T12_String) -> T71_Entry {
    let mut _2: *mut u8;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T125_Result;
    let mut _8: T73_Position;
    let mut _9: T93_generated_5515cc7a453fbe40;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _13: *mut u8;
    let mut _14: T93_generated_5515cc7a453fbe40;
    let mut _15: T75_Focus;
    let mut _16: T71_Entry;
    let mut _17: T74_OccupiedEntry;
    let mut _18: T75_Focus;
    let mut _19: T76_Place;
    let mut _20: T73_Position;
    let mut _21: *mut u8;
    let mut _22: T71_Entry;
    let mut _23: T72_VacantEntry;
    let mut _24: *mut u8;
    let mut _25: T12_String;
    let mut _26: T73_Position;
    let mut _27: *mut u8;
    let mut _30: u32;
    let mut _31: ();
    {
        let mut storage = core::mem::MaybeUninit::<T12_String>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T12_String>().write(_1);
        {
            let mut storage = core::mem::MaybeUninit::<T73_Position>::uninit();
            _4 = (&raw mut storage).cast::<u8>();
            _8 = f206_first();
            _4.cast::<T73_Position>().write(_8);
            _10 = _2;
            _11 = _4;
            _9 = T93_generated_5515cc7a453fbe40 { f0: rt::non_null_field(_10), f1: rt::non_null_field(_11) };
            _5 = _9.f0;
            _6 = _9.f1;
            _14 = T93_generated_5515cc7a453fbe40 { f0: rt::non_null_field(_5), f1: rt::non_null_field(_6) };
            _13 = _0;
            _7 = f207_new(_13, _14);
            _30 = rt::Enum::variant_of(&_7);
            match _30 as u32 {
                0 => {
                    _15 = rt::field::<_, T75_Focus>(&_7, 0, 0);
                    _18 = _15;
                    _20 = _4.cast::<T73_Position>().read();
                    _19 = T76_Place::v1(_20);
                    _17 = T74_OccupiedEntry { f0: _18, f1: _19 };
                    _16 = T71_Entry::v1(_17);
                    _27 = _2;
                    _31 = f49_drop(_27);
                    return _16;
                }
                1 => {
                    _21 = rt::field::<_, *mut u8>(&_7, 1, const { rt::pick(4, 8) });
                    _24 = _21;
                    _25 = _2.cast::<T12_String>().read();
                    _26 = _4.cast::<T73_Position>().read();
                    _23 = T72_VacantEntry { f0: rt::non_null_field(_24), f1: _25, f2: _26 };
                    _22 = T71_Entry::v0(_23);
                    return _22;
                }
                _ => {
                    rt::unreachable();
                }
            }
        }
    }
    rt::unreachable()
}

/// `std::collections::btree_map::entry::impl-OccupiedEntry-a-K-V::into_mut<std::string::String, boy_core::input::Change, impl std::string::impl-Ord-for-String>`
/// `std::collections::btree_map::entry::impl-OccupiedEntry-a-K-V::into_mut<std::string::String, u64, impl std::string::impl-Ord-for-String>`
pub unsafe fn f124_into_mut(mut _0: T74_OccupiedEntry) -> *mut u8 {
    let mut _1: *mut u8;
    let mut _2: T75_Focus;
    _2 = _0.f0;
    _1 = f208_into_mut(_2);
    return _1;
}

/// `std::collections::btree_map::entry::impl-VacantEntry-a-K-V::insert<std::string::String, boy_core::input::Change, impl std::string::impl-Ord-for-String>`
pub unsafe fn f126_insert(mut _0: T72_VacantEntry, mut _1: T19_Change) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: T12_String;
    let mut _5: T73_Position;
    let mut _6: *mut u8;
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = _0.f2;
    _6 = _3;
    _2 = f209_insert_and_lend(_6, _5, _4, _1);
    return _2;
}

/// `alloc::alloc::allocate<boy_core::status::Component>`
pub unsafe fn f127_allocate(mut _0: usize) -> *mut u8 {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: usize;
    let mut _4: usize;
    _3 = f210_checked_size(_0);
    _4 = align_of::<T63_Component>();
    _2 = f211_allocate_bytes(_3, _4);
    _1 = _2;
    return _1;
}

/// `core::convert::fallible::impl-TryFrom-u128-for-u32::try_from`
#[inline]
pub unsafe fn f128_try_from(mut _0: u128) -> T103_Result {
    let mut _1: T103_Result;
    let mut _2: u32;
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: u128;
    let mut _6: T104_TryFromIntError;
    _2 = _0 as u32;
    _5 = _2 as u128;
    _4 = _5 == _0;
    _3 = _4 & true;
    if _3 {
        _1 = T103_Result::v0(_2);
    } else {
        _6 = f212_overflow(_0);
        _1 = T103_Result::v1(_6);
    }
    return _1;
}

/// `core::result::impl-Result-T-E::unwrap_or<u32, core::num::TryFromIntError, impl core::ops::impl-Drop-for-T<u32>, impl core::ops::impl-Drop-for-T<core::num::TryFromIntError>>`
#[inline]
pub unsafe fn f129_unwrap_or(mut _0: T103_Result, mut _1: u32) -> u32 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: u32;
    let mut _5: u32;
    let mut _6: bool;
    let mut _7: bool;
    let mut _8: *mut u8;
    let mut _11: u32;
    let mut _12: ();
    {
        let mut storage = core::mem::MaybeUninit::<T103_Result>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<u32>::uninit();
            _3 = (&raw mut storage).cast::<u8>();
            _6 = false;
            _7 = false;
            _2.cast::<T103_Result>().write(_0);
            _7 = true;
            _3.cast::<u32>().write(_1);
            _6 = true;
            _11 = <T103_Result as rt::Enum>::variant(_2, true);
            match _11 as u32 {
                0 => {
                    _7 = false;
                    _5 = _2.wrapping_add(4).cast::<u32>().read();
                    _4 = _5;
                }
                1 => {
                    _4 = _3.cast::<u32>().read();
                    _6 = false;
                }
                _ => {
                    rt::unreachable();
                }
            }
            if _6 {
                _8 = _3;
                _12 = f88_drop(_8);
            }
            _6 = false;
            if _7 {
                _8 = _2;
                _12 = f214_drop(_8);
            }
            _7 = false;
            return _4;
        }
    }
    rt::unreachable()
}

/// `alloc::vec::buffer::doubled`
#[inline]
pub unsafe fn f130_doubled(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize;
    let mut _3: usize;
    let mut _4: usize;
    _3 = rt::Int::mul(2usize, _0);
    _4 = f215_least_capacity(_1);
    _2 = f216_max(_3, _4);
    return _2;
}

/// `alloc::vec::buffer::grow_to<boy_core::status::Component, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f131_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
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
    _5 = size_of::<T63_Component>();
    _6 = align_of::<T63_Component>();
    {
        let mut storage = core::mem::MaybeUninit::<T10_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T10_Global>().read();
        _7.cast::<T10_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f217_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T10_Global>().read();
        _0.cast::<T10_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `alloc::vec::slot<boy_core::status::Component>`
#[inline]
pub unsafe fn f132_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T63_Component>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _2 = _3.with_addr(_4);
    return _2;
}

/// `core::cmp::impl-u128::min`
#[inline]
pub unsafe fn f133_min(mut _0: u128, mut _1: u128) -> u128 {
    let mut _2: u128;
    _2 = Ord::min(_0, _1);
    return _2;
}

/// `core::time::impl-Duration::from_nanos`
#[inline]
pub unsafe fn f134_from_nanos(mut _0: u64) -> T99_Duration {
    let mut _1: T99_Duration;
    let mut _2: u64;
    let mut _3: u32;
    let mut _4: u64;
    _2 = rt::Int::div(_0, 1000000000u64);
    _4 = rt::Int::rem(_0, 1000000000u64);
    _3 = rt::exact!(_4, u64, u32);
    _1 = T99_Duration { f0: _2, f1: _3 };
    return _1;
}

/// `core::time::floats::impl-Duration::as_secs_f64`
pub unsafe fn f135_as_secs_f64(mut _0: *mut u8) -> f64 {
    let mut _1: f64;
    let mut _2: f64;
    let mut _3: T99_Duration;
    _3 = _0.cast::<T99_Duration>().read();
    _2 = f218_seconds_f64(_3);
    _1 = _2;
    return _1;
}

/// `core::num::impl-MaybeNan-f64-2::round`
#[inline]
pub unsafe fn f136_round(mut _0: f64) -> f64 {
    let mut _1: f64;
    _1 = _0.round();
    return _1;
}

/// `core::num::maybe_nan::impl-FloatCast-u64-for-MaybeNan-f64::cast`
#[inline]
pub unsafe fn f137_cast(mut _0: f64) -> u64 {
    let mut _1: u64;
    _1 = _0 as u64;
    return _1;
}

/// `std::collections::btree_map::raw::impl-RawMap-K-V::new<std::string::String, boy_core::anarchy::Player>`
/// `std::collections::btree_map::raw::impl-RawMap-K-V::new<std::string::String, u64>`
/// `std::collections::btree_map::raw::impl-RawMap-K-V::new<std::string::String, boy_core::input::Change>`
pub unsafe fn f138_new() -> T27_RawMap {
    let mut _0: T27_RawMap;
    let mut _1: T28_Node;
    let mut _2: T33_Trend;
    let mut _3: T33_Trend;
    _1 = f219_new();
    _2 = f220_NO_TREND();
    _3 = f220_NO_TREND();
    _0 = T27_RawMap { f0: _1, f1: 0usize, f2: _2, f3: _3 };
    return _0;
}

/// `std::collections::btree_map::impl-BTreeMap-K-V::iter_mut<std::string::String, boy_core::anarchy::Player, impl std::string::impl-Ord-for-String>`
#[inline]
pub unsafe fn f140_iter_mut(mut _0: *mut u8) -> T78_IterMut {
    let mut _1: T78_IterMut;
    let mut _2: *mut u8;
    _2 = _0;
    _1 = f222_iter_mut(_2);
    return _1;
}

/// `std::collections::btree_map::iter::impl-Iterator-for-IterMut-a-K-V::next<std::string::String, boy_core::anarchy::Player>`
#[inline(always)]
pub unsafe fn f141_next(mut _0: *mut u8) -> T92_Option {
    let mut _1: T92_Option;
    let mut _2: T93_generated_5515cc7a453fbe40;
    let mut _3: T92_Option;
    let mut _4: *mut u8;
    let mut _5: T93_generated_5515cc7a453fbe40;
    let mut _6: T92_Option;
    let mut _7: usize;
    let mut _8: usize;
    let mut _12: u32;
    _4 = _0;
    _3 = f223_next(_4);
    _12 = rt::Enum::variant_of(&_3);
    match _12 as u32 {
        1 => {
            _5 = rt::field::<_, T93_generated_5515cc7a453fbe40>(&_3, 1, 0);
            _2 = _5;
        }
        0 => {
            _6 = T92_Option::v0();
            return _6;
        }
        _ => {
            rt::unreachable();
        }
    }
    _7 = _0.wrapping_add(const { rt::pick(64, 112) }).cast::<usize>().read();
    _8 = rt::Int::sub(_7, 1usize);
    _0.wrapping_add(const { rt::pick(64, 112) }).cast::<usize>().write(_8);
    _1 = T92_Option::v1(_2);
    return _1;
}

/// `std::collections::btree_map::iter::impl-Drop-for-IterMut-a-K-V::drop<std::string::String, boy_core::anarchy::Player>`
#[inline]
pub unsafe fn f142_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f88_drop(_1);
    return ();
}

/// `alloc::vec::impl-Vec-T::new<std::string::String>`
#[inline]
pub unsafe fn f143_new() -> T8_Vec {
    let mut _0: T8_Vec;
    let mut _1: usize;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T9_Header;
    let mut _6: T10_Global;
    _1 = f225_dangling_address();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _3 = _4.with_addr(_1);
    _2 = _3;
    _5 = T9_Header { f0: rt::non_null_field(_2), f1: 0usize, f2: 0usize };
    _6 = T10_Global {  };
    _0 = T8_Vec { f0: _5, f1: _6 };
    return _0;
}

/// `std::collections::btree_map::impl-BTreeMap-K-V::iter<std::string::String, u64, impl std::string::impl-Ord-for-String>`
#[inline]
pub unsafe fn f144_iter(mut _0: *mut u8) -> T91_Iter {
    let mut _1: T91_Iter;
    let mut _2: *mut u8;
    _2 = _0;
    _1 = f226_iter(_2);
    return _1;
}

/// `std::collections::btree_map::iter::impl-Iterator-for-Iter-a-K-V::next<std::string::String, u64>`
#[inline(always)]
pub unsafe fn f145_next(mut _0: *mut u8) -> T92_Option {
    let mut _1: T92_Option;
    let mut _2: T93_generated_5515cc7a453fbe40;
    let mut _3: T92_Option;
    let mut _4: *mut u8;
    let mut _5: T93_generated_5515cc7a453fbe40;
    let mut _6: T92_Option;
    let mut _7: usize;
    let mut _8: usize;
    let mut _12: u32;
    _4 = _0;
    _3 = f227_next(_4);
    _12 = rt::Enum::variant_of(&_3);
    match _12 as u32 {
        1 => {
            _5 = rt::field::<_, T93_generated_5515cc7a453fbe40>(&_3, 1, 0);
            _2 = _5;
        }
        0 => {
            _6 = T92_Option::v0();
            return _6;
        }
        _ => {
            rt::unreachable();
        }
    }
    _7 = _0.wrapping_add(const { rt::pick(64, 112) }).cast::<usize>().read();
    _8 = rt::Int::sub(_7, 1usize);
    _0.wrapping_add(const { rt::pick(64, 112) }).cast::<usize>().write(_8);
    _1 = T92_Option::v1(_2);
    return _1;
}

/// `boy_core::anarchy::live`
pub unsafe fn f146_live(mut _0: u64, mut _1: u64) -> bool {
    let mut _2: bool;
    let mut _3: u64;
    _3 = f68_saturating_sub(_0, _1);
    _2 = _3 < 30000000000u64;
    return _2;
}

/// `alloc::vec::impl-Vec-T-A::push<std::string::String, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f147_push(mut _0: *mut u8, mut _1: T12_String) -> () {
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
        _8 = size_of::<T12_String>();
        _7 = f130_doubled(_4, _8);
        _10 = _0.wrapping_add(const { rt::pick(12, 24) });
        _11 = rt::non_null(_2.cast::<*mut u8>().read());
        _9 = f228_grow_to(_10, _11, _4, _7);
        _2.cast::<*mut u8>().write(_9);
        _2.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().write(_7);
    }
    _13 = rt::non_null(_2.cast::<*mut u8>().read());
    _12 = f229_slot(_13, _4);
    _12.cast::<T12_String>().write(_1);
    _14 = ();
    _15 = rt::Int::add(_4, 1usize);
    _2.wrapping_add(const { rt::pick(8, 16) }).cast::<usize>().write(_15);
    return ();
}

/// `alloc::vec::impl-IntoIterator-for-Vec-T-A::into_iter<std::string::String, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f149_into_iter(mut _0: T8_Vec) -> T67_IntoIter {
    let mut _1: T67_IntoIter;
    _1 = f230_new(_0);
    return _1;
}

/// `alloc::vec::into_iter::impl-Iterator-for-IntoIter-T-A::next<std::string::String, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f150_next(mut _0: *mut u8) -> T115_Option {
    let mut _1: T115_Option;
    let mut _2: T12_String;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: T115_Option;
    let mut _8: T4_RefSlice;
    let mut _9: *mut u8;
    let mut _10: usize;
    let mut _11: *mut u8;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: *mut u8;
    let mut _16: usize;
    let mut _20: *mut u8;
    _4 = _0.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
    _6 = _0;
    _5 = f102_len(_6);
    _3 = _4 == _5;
    if _3 {
        _7 = T115_Option::v0();
        return _7;
    }
    _9 = _0;
    _8 = f232_deref_mut(_9);
    _10 = _0.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
    _16 = _8.f1;
    _14 = _8.f0;
    _16 = rt::Int::sub(_16, _10);
    _16 = rt::Int::sub(_16, 1usize);
    _20 = _14.cast::<T126_Slot>().wrapping_add(_10).cast::<u8>();
    _11 = _20;
    _2 = f233_take(_11);
    _12 = _0.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
    _13 = rt::Int::add(_12, 1usize);
    _0.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().write(_13);
    _1 = T115_Option::v1(_2);
    return _1;
}

/// `std::collections::btree_map::impl-BTreeMap-K-V-2::remove<std::string::String, u64, impl std::string::impl-Ord-for-String, impl std::string::String::impl-Drop, impl core::ops::impl-Drop-for-T<u64>, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<std::string::String, impl std::string::impl-Ord-for-String>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<std::string::String, impl std::string::impl-Ord-for-String>>`
#[inline]
pub unsafe fn f151_remove(mut _0: *mut u8, mut _1: *mut u8) -> T2_Option {
    let mut _2: T2_Option;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = f234_remove(_3, _1);
    return _2;
}

/// `alloc::vec::into_iter::impl-Drop-for-IntoIter-T-A::drop<std::string::String, alloc::alloc::Global, impl std::string::String::impl-Drop, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
#[inline]
pub unsafe fn f152_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: usize;
    let mut _3: *mut u8;
    let mut _4: T4_RefSlice;
    let mut _5: *mut u8;
    let mut _7: T4_RefSlice;
    let mut _8: usize;
    let mut _9: ();
    let mut _10: *mut u8;
    let mut _11: ();
    let mut _12: *mut u8;
    let mut _14: usize;
    let mut _16: ();
    _1 = _0;
    _3 = _1;
    _2 = f102_len(_3);
    _5 = _1;
    _4 = f232_deref_mut(_5);
    _8 = _1.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
    _14 = _4.f1;
    _12 = _4.f0;
    _7 = T4_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
    _9 = f235_drop_run(_7, _8, _2);
    _10 = _1;
    _11 = f116_set_slot_count(_10, 0usize);
    _1.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().write(0usize);
    _12 = _0;
    _16 = f237_drop(_12);
    return ();
}

/// `std::collections::btree_map::impl-BTreeMap-K-V::into_raw<std::string::String, boy_core::input::Change, impl std::string::impl-Ord-for-String>`
pub unsafe fn f153_into_raw(mut _0: T25_BTreeMap) -> T27_RawMap {
    let mut _1: *mut u8;
    let mut _2: T27_RawMap;
    let mut _3: T27_RawMap;
    {
        let mut storage = core::mem::MaybeUninit::<T25_BTreeMap>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T25_BTreeMap>().write(_0);
        _3 = _1.cast::<T27_RawMap>().read();
        _2 = _3;
        return _2;
    }
    rt::unreachable()
}

/// `std::collections::btree_map::iter::impl-RawMap-K-V::into_iter<std::string::String, boy_core::input::Change>`
pub unsafe fn f154_into_iter(mut _0: T27_RawMap) -> T86_IntoIter {
    let mut _1: T86_IntoIter;
    let mut _2: T87_IntoEntries;
    _2 = f238_into_entries(_0);
    _1 = T86_IntoIter { f0: _2 };
    return _1;
}

/// `std::collections::btree_map::walks::impl-IntoEntries-K-V-2::next<std::string::String, boy_core::input::Change, impl std::string::String::impl-Drop, impl boy_core::input::Change::impl-Drop>`
#[inline(always)]
pub unsafe fn f155_next(mut _0: *mut u8) -> T17_Option {
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: T17_Option;
    let mut _8: *mut u8;
    let mut _9: bool;
    let mut _10: usize;
    let mut _11: T17_Option;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: T88_Taking;
    let mut _15: *mut u8;
    let mut _16: *mut u8;
    let mut _18: *mut u8;
    let mut _19: T29_Row;
    let mut _20: *mut u8;
    let mut _21: bool;
    let mut _22: *mut u8;
    let mut _23: bool;
    let mut _24: *mut u8;
    let mut _25: T17_Option;
    let mut _26: *mut u8;
    let mut _27: *mut u8;
    let mut _28: ();
    let mut _29: *mut u8;
    let mut _32: u32;
    let mut _33: ();
    'b0: {
        'l1: loop {
            _4 = _0;
            _3 = f239_is_empty(_4);
            _2 = !_3;
            if _2 {
                _6 = _0.wrapping_add(const { rt::pick(36, 56) }).cast::<usize>().read();
                _5 = f240_wrapping_sub(_6, 1usize);
                _0.wrapping_add(const { rt::pick(36, 56) }).cast::<usize>().write(_5);
                _8 = _0;
                _7 = f241_take_first(_8);
                return _7;
            }
            _10 = _0.wrapping_add(const { rt::pick(36, 56) }).cast::<usize>().read();
            _9 = _10 == 0usize;
            if _9 {
                _11 = T17_Option::v0();
                return _11;
            }
            'b2: {
                'b3: {
                    _12 = _0.wrapping_add(const { rt::pick(16, 24) });
                    _32 = <T89_Option as rt::Enum>::variant(_12, true);
                    match _32 as u32 {
                        1 => {
                        }
                        _ => {
                            break 'b3;
                        }
                    }
                    _13 = _12;
                    _16 = _13;
                    _15 = f242_deref_mut(_16);
                    _20 = _0;
                    _19 = f243_take_all(_20);
                    _18 = _15;
                    _14 = f244_first_run(_18, _19);
                    _29 = _0;
                    _33 = f245_drop(_29);
                    _29.cast::<T88_Taking>().write(_14);
                    break 'b2;
                }
            }
            _22 = _0;
            _21 = f239_is_empty(_22);
            if _21 {
                _24 = _0.wrapping_add(const { rt::pick(20, 32) });
                _23 = f239_is_empty(_24);
                if _23 {
                    _25 = T17_Option::v0();
                    return _25;
                }
                _26 = _0;
                _27 = _0.wrapping_add(const { rt::pick(20, 32) });
                _28 = f246_swap(_26, _27);
            }
        }
    }
    rt::unreachable()
}

/// `std::collections::btree_map::impl-BTreeMap-K-V-2::remove<std::string::String, boy_core::anarchy::Player, impl std::string::impl-Ord-for-String, impl std::string::String::impl-Drop, impl boy_core::anarchy::Player::impl-Drop, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<std::string::String, impl std::string::impl-Ord-for-String>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<std::string::String, impl std::string::impl-Ord-for-String>>`
#[inline]
pub unsafe fn f156_remove(mut _0: *mut u8, mut _1: *mut u8) -> T117_Option {
    let mut _2: T117_Option;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = f247_remove(_3, _1);
    return _2;
}

/// `std::collections::btree_map::impl-BTreeMap-K-V-2::insert<std::string::String, boy_core::anarchy::Player, impl std::string::impl-Ord-for-String, impl std::string::String::impl-Drop, impl boy_core::anarchy::Player::impl-Drop>`
#[inline]
pub unsafe fn f157_insert(mut _0: *mut u8, mut _1: T12_String, mut _2: T61_Player) -> T117_Option {
    let mut _3: T117_Option;
    let mut _4: *mut u8;
    _4 = _0;
    _3 = f248_insert(_4, _1, _2);
    return _3;
}

/// `core::option::impl-Option-T-3::is_some_and<u64, boy_core::anarchy::impl-Crowd::apply::closure-1<non_null>, impl boy_core::anarchy::impl-Crowd::apply::closure-1::FnOnce, impl core::ops::impl-Drop-for-T<boy_core::anarchy::impl-Crowd::apply::closure-1<non_null>>>`
#[inline]
pub unsafe fn f158_is_some_and(mut _0: T2_Option, mut _1: T30_Block) -> bool {
    let mut _2: *mut u8;
    let mut _3: bool;
    let mut _4: u64;
    let mut _5: T30_Block;
    let mut _6: T73_Position;
    let mut _7: bool;
    let mut _8: *mut u8;
    let mut _11: u32;
    let mut _12: ();
    {
        let mut storage = core::mem::MaybeUninit::<T30_Block>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _7 = false;
        _2.cast::<T30_Block>().write(_1);
        _7 = true;
        _11 = rt::Enum::variant_of(&_0);
        match _11 as u32 {
            1 => {
                _4 = rt::field::<_, u64>(&_0, 1, const { rt::pick_layout(4, 8, 8) });
                _5 = _2.cast::<T30_Block>().read();
                _7 = false;
                _6 = T73_Position { f0: _4 };
                _3 = f249_call_once(_5, _6);
            }
            0 => {
                _3 = false;
            }
            _ => {
                rt::unreachable();
            }
        }
        if _7 {
            _8 = _2;
            _12 = f88_drop(_8);
        }
        _7 = false;
        return _3;
    }
    rt::unreachable()
}

/// `std::collections::btree_map::impl-BTreeMap-K-V-2::entry<std::string::String, u64, impl std::string::impl-Ord-for-String, impl std::string::String::impl-Drop, impl core::ops::impl-Drop-for-T<u64>>`
pub unsafe fn f159_entry(mut _0: *mut u8, mut _1: T12_String) -> T71_Entry {
    let mut _2: T71_Entry;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = f251_entry(_3, _1);
    return _2;
}

/// `std::collections::btree_map::entry::impl-Entry-a-K-V::or_insert<std::string::String, u64, impl std::string::impl-Ord-for-String, impl core::ops::impl-Drop-for-T<u64>>`
pub unsafe fn f160_or_insert(mut _0: T71_Entry, mut _1: u64) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: T74_OccupiedEntry;
    let mut _5: *mut u8;
    let mut _6: T72_VacantEntry;
    let mut _7: u64;
    let mut _8: *mut u8;
    let mut _11: u32;
    let mut _12: ();
    {
        let mut storage = core::mem::MaybeUninit::<u64>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<u64>().write(_1);
        _11 = rt::Enum::variant_of(&_0);
        match _11 as u32 {
            1 => {
                _4 = rt::field::<_, T74_OccupiedEntry>(&_0, 1, const { rt::pick_layout(4, 8, 8) });
                _5 = f124_into_mut(_4);
                _8 = _2;
                _12 = f88_drop(_8);
                return _5;
            }
            0 => {
                _6 = rt::field::<_, T72_VacantEntry>(&_0, 0, const { rt::pick_layout(4, 8, 8) });
                _7 = _2.cast::<u64>().read();
                _3 = f254_insert(_6, _7);
            }
            _ => {
                rt::unreachable();
            }
        }
        return _3;
    }
    rt::unreachable()
}

/// `core::ops::impl-Drop-for-A-B::drop<std::string::String, boy_core::input::Change, impl std::string::String::impl-Drop, impl boy_core::input::Change::impl-Drop>`
/// `core::ops::impl-Drop-for-A-B::drop<std::string::String, boy_core::anarchy::Player, impl std::string::String::impl-Drop, impl boy_core::anarchy::Player::impl-Drop>`
#[inline]
pub unsafe fn f161_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f49_drop(_1);
    _1 = _0.wrapping_add(const { rt::pick(16, 32) });
    _5 = f88_drop(_1);
    return ();
}

/// `std::collections::btree_map::walks::IntoEntries::impl-Drop::drop<std::string::String, boy_core::input::Change, impl std::string::String::impl-Drop, impl boy_core::input::Change::impl-Drop>`
#[inline]
pub unsafe fn f162_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f245_drop(_1);
    _1 = _0.wrapping_add(const { rt::pick(16, 24) });
    _5 = f255_drop(_1);
    _1 = _0.wrapping_add(const { rt::pick(20, 32) });
    _5 = f245_drop(_1);
    return ();
}

/// `std::collections::btree_map::impl-BTreeMap-K-V::contains_key<std::string::String, boy_core::anarchy::Player, impl std::string::impl-Ord-for-String, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<std::string::String, impl std::string::impl-Ord-for-String>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<std::string::String, impl std::string::impl-Ord-for-String>>`
#[inline]
pub unsafe fn f164_contains_key(mut _0: *mut u8, mut _1: *mut u8) -> bool {
    let mut _2: bool;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T85_Option;
    {
        let mut storage = core::mem::MaybeUninit::<T85_Option>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _5 = f257_get(_0, _1);
        _4.cast::<T85_Option>().write(_5);
        _3 = _4;
        _2 = f258_is_some(_3);
    }
    return _2;
}

/// `boy_core::anarchy::tally`
pub unsafe fn f165_tally(mut _0: u8, mut _1: u64, mut _2: u64, mut _3: u64) -> T39_Tally {
    let mut _4: T39_Tally;
    let mut _5: u64;
    let mut _6: bool;
    _6 = _0 == 1u8;
    if _6 {
        _5 = 1u64;
    } else {
        _5 = rt::Int::add(_1, _2);
    }
    _4 = T39_Tally { f0: _3, f1: _5 };
    return _4;
}

/// `std::collections::btree_map::iter::impl-RawMap-K-V::iter<std::string::String, boy_core::anarchy::Player>`
#[inline]
pub unsafe fn f166_iter(mut _0: *mut u8) -> T91_Iter {
    let mut _1: T91_Iter;
    let mut _2: T80_Entries;
    let mut _3: usize;
    _2 = f259_new(_0);
    _3 = _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().read();
    _1 = T91_Iter { f0: _2, f1: _3 };
    return _1;
}

/// `std::collections::btree_map::ranges::impl-Entries-a-K-V::next<std::string::String, boy_core::anarchy::Player>`
#[inline(always)]
pub unsafe fn f167_next(mut _0: *mut u8) -> T92_Option {
    let mut _2: T92_Option;
    let mut _3: *mut u8;
    let mut _4: T93_generated_5515cc7a453fbe40;
    let mut _5: T92_Option;
    let mut _6: bool;
    let mut _7: u64;
    let mut _8: u64;
    let mut _9: T81_Run;
    let mut _10: T73_Position;
    let mut _11: T130_generated_5515cc7a453fbe40;
    let mut _12: *mut u8;
    let mut _13: T73_Position;
    let mut _14: T73_Position;
    let mut _15: T81_Run;
    let mut _16: T73_Position;
    let mut _17: bool;
    let mut _18: T81_Run;
    let mut _19: T92_Option;
    let mut _20: T81_Run;
    let mut _21: T81_Run;
    let mut _22: T129_generated_5515cc7a453fbe40;
    let mut _23: T81_Run;
    let mut _24: T81_Run;
    let mut _25: T81_Run;
    let mut _26: T81_Run;
    let mut _30: u32;
    'b0: {
        'l1: loop {
            'b2: {
                'b3: {
                    _3 = _0;
                    _2 = f260_next(_3);
                    _30 = rt::Enum::variant_of(&_2);
                    match _30 as u32 {
                        1 => {
                        }
                        _ => {
                            break 'b3;
                        }
                    }
                    _4 = rt::field::<_, T93_generated_5515cc7a453fbe40>(&_2, 1, 0);
                    _5 = T92_Option::v1(_4);
                    return _5;
                }
            }
            _7 = _0.wrapping_add(const { rt::pick(24, 48) }).cast::<u64>().read();
            _8 = _0.wrapping_add(const { rt::pick(32, 56) }).cast::<u64>().read();
            _6 = _7 < _8;
            if _6 {
                _12 = rt::non_null(_0.wrapping_add(const { rt::pick(20, 40) }).cast::<*mut u8>().read());
                _13 = _0.wrapping_add(const { rt::pick(24, 48) }).cast::<T73_Position>().read();
                _14 = _0.wrapping_add(const { rt::pick(32, 56) }).cast::<T73_Position>().read();
                _11 = f261_first_run(_12, _13, _14);
                _9 = _11.f0;
                _10 = _11.f1;
                _15 = _9;
                _0.cast::<T81_Run>().write(_15);
                _16 = _10;
                _0.wrapping_add(const { rt::pick(24, 48) }).cast::<T73_Position>().write(_16);
            } else {
                _18 = _0.wrapping_add(const { rt::pick(40, 64) }).cast::<T81_Run>().read();
                _17 = f262_is_empty(_18);
                if _17 {
                    _19 = T92_Option::v0();
                    return _19;
                } else {
                    _23 = _0.wrapping_add(const { rt::pick(40, 64) }).cast::<T81_Run>().read();
                    _24 = f263_empty();
                    _22 = T129_generated_5515cc7a453fbe40 { f0: _23, f1: _24 };
                    _20 = _22.f0;
                    _21 = _22.f1;
                    _25 = _20;
                    _0.cast::<T81_Run>().write(_25);
                    _26 = _21;
                    _0.wrapping_add(const { rt::pick(40, 64) }).cast::<T81_Run>().write(_26);
                }
            }
        }
    }
    rt::unreachable()
}

/// `boy_core::anarchy::impl-Crowd::union::closure-1::FnOnce::call_once`
pub unsafe fn f168_call_once(mut _0: T30_Block, mut _1: T122_generated_f8fa5e1c5000811a) -> bool {
    let mut _2: u8;
    let mut _3: bool;
    let mut _4: u8;
    let mut _5: *mut u8;
    _2 = _1.f0;
    _5 = _0.f0;
    _4 = _5.read();
    _3 = _2 == _4;
    return _3;
}

/// `alloc::alloc::allocate<generated_5515cc7a453fbe40<std::string::String, boy_core::anarchy::Player>>`
pub unsafe fn f171_allocate(mut _0: usize) -> *mut u8 {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: usize;
    let mut _4: usize;
    _3 = f264_checked_size(_0);
    _4 = align_of::<T60_generated_5515cc7a453fbe40>();
    _2 = f211_allocate_bytes(_3, _4);
    _1 = _2;
    return _1;
}

/// `std::string::impl-String::len`
#[inline]
pub unsafe fn f172_len(mut _0: *mut u8) -> usize {
    let mut _1: usize;
    let mut _2: *mut u8;
    _2 = _0;
    _1 = f102_len(_2);
    return _1;
}

/// `std::string::impl-String::with_capacity`
#[inline]
pub unsafe fn f173_with_capacity(mut _0: usize) -> T12_String {
    let mut _1: T12_String;
    let mut _2: T8_Vec;
    _2 = f266_with_capacity(_0);
    _1 = T12_String { f0: _2 };
    return _1;
}

/// `std::string::impl-String::push_str`
#[inline]
pub unsafe fn f174_push_str(mut _0: *mut u8, mut _1: T3_RefStr) -> () {
    let mut _2: *mut u8;
    let mut _3: T4_RefSlice;
    let mut _4: T4_RefSlice;
    let mut _5: ();
    let mut _6: *mut u8;
    let mut _8: usize;
    _2 = _0;
    _4 = f41_as_bytes(_1);
    _8 = _4.f1;
    _6 = _4.f0;
    _3 = T4_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _5 = f267_extend_from_bytes(_2, _3);
    return ();
}

/// `alloc::vec::buffer::grow_to<generated_5515cc7a453fbe40<std::string::String, boy_core::anarchy::Player>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f175_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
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
    _5 = size_of::<T60_generated_5515cc7a453fbe40>();
    _6 = align_of::<T60_generated_5515cc7a453fbe40>();
    {
        let mut storage = core::mem::MaybeUninit::<T10_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T10_Global>().read();
        _7.cast::<T10_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f217_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T10_Global>().read();
        _0.cast::<T10_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `alloc::vec::slot<generated_5515cc7a453fbe40<std::string::String, boy_core::anarchy::Player>>`
#[inline]
pub unsafe fn f176_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T60_generated_5515cc7a453fbe40>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _2 = _3.with_addr(_4);
    return _2;
}

/// `std::collections::btree_map::sorted::impl-Drop-for-Sorted-K-V::drop<std::string::String, boy_core::input::Change, impl std::string::String::impl-Drop, impl boy_core::input::Change::impl-Drop, impl std::string::impl-Ord-for-String>`
#[inline]
pub unsafe fn f177_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f268_drop(_1);
    return ();
}

/// `std::collections::btree_map::sorted::impl-Drop-for-Sorted-K-V::drop<std::string::String, boy_core::anarchy::Player, impl std::string::String::impl-Drop, impl boy_core::anarchy::Player::impl-Drop, impl std::string::impl-Ord-for-String>`
#[inline]
pub unsafe fn f178_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f269_drop(_1);
    return ();
}

/// `std::collections::btree_map::sorted::impl-Drop-for-Sorted-K-V::drop<std::string::String, u64, impl std::string::String::impl-Drop, impl core::ops::impl-Drop-for-T<u64>, impl std::string::impl-Ord-for-String>`
#[inline]
pub unsafe fn f179_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f270_drop(_1);
    return ();
}

/// `core::slice::element<u8>`
#[inline]
pub unsafe fn f180_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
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

/// `core::cmp::scalars::impl-PartialEq-for-u8::contains_in_bulk`
#[inline]
pub unsafe fn f181_contains_in_bulk(mut _0: T4_RefSlice, mut _1: *mut u8) -> T123_Option {
    let mut _2: T123_Option;
    let mut _3: T4_RefSlice;
    let mut _4: *mut u8;
    let mut _6: usize;
    _6 = _0.f1;
    _4 = _0.f0;
    _3 = T4_RefSlice { f0: rt::non_null_field(_4), f1: _6 };
    _2 = f271_find_by_blocks(_3, _1);
    return _2;
}

/// `alloc::vec::slots::impl-Vec-T-A::into_slots<generated_5515cc7a453fbe40<std::string::String, f64>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f182_into_slots(mut _0: T8_Vec) -> T8_Vec {
    let mut _1: *mut u8;
    let mut _2: T8_Vec;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: T10_Global;
    let mut _7: T9_Header;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: ();
    let mut _11: T8_Vec;
    let mut _12: usize;
    let mut _13: T9_Header;
    let mut _14: *mut u8;
    {
        let mut storage = core::mem::MaybeUninit::<T8_Vec>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T8_Vec>().write(_0);
        _8 = _1;
        _7 = _8.cast::<T9_Header>().read();
        _3 = _7.f0;
        _4 = _7.f1;
        _5 = _7.f2;
        _9 = _1.wrapping_add(const { rt::pick(12, 24) });
        _6 = _9.cast::<T10_Global>().read();
        _11 = _1.cast::<T8_Vec>().read();
        _10 = ();
        _12 = size_of::<T97_Slot>();
        _14 = _3;
        _13 = T9_Header { f0: rt::non_null_field(_14), f1: _4, f2: _5 };
        _2 = T8_Vec { f0: _13, f1: _6 };
        return _2;
    }
    rt::unreachable()
}

/// `core::slice::from_raw_parts_mut<core::slot::Slot<generated_5515cc7a453fbe40<std::string::String, f64>>>`
#[inline]
pub unsafe fn f183_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T4_RefSlice {
    let mut _2: T4_RefSlice;
    let mut _3: T4_RefSlice;
    let mut _4: usize;
    let mut _5: T4_RefSlice;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _9: usize;
    _4 = size_of::<[T97_Slot; 0]>();
    _6 = _0;
    _5 = T4_RefSlice { f0: rt::non_null_field(_6), f1: _1 };
    _9 = _5.f1;
    _7 = _5.f0;
    _3 = T4_RefSlice { f0: rt::non_null_field(_7), f1: _9 };
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T4_RefSlice { f0: rt::non_null_field(_7), f1: _9 };
    return _2;
}

/// `alloc::vec::impl-Vec-T-A::as_slice<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f184_as_slice(mut _0: *mut u8) -> T4_RefSlice {
    let mut _1: T4_RefSlice;
    let mut _2: T4_RefSlice;
    let mut _3: T4_RefSlice;
    let mut _4: *mut u8;
    let mut _6: usize;
    _3 = f272_deref(_0);
    _6 = _3.f1;
    _4 = _3.f0;
    _2 = T4_RefSlice { f0: rt::non_null_field(_4), f1: _6 };
    _6 = _2.f1;
    _4 = _2.f0;
    _1 = T4_RefSlice { f0: rt::non_null_field(_4), f1: _6 };
    return _1;
}

/// `core::str::from_utf8_unchecked`
#[inline]
pub unsafe fn f185_from_utf8_unchecked(mut _0: T4_RefSlice) -> T3_RefStr {
    let mut _1: T3_RefStr;
    let mut _2: T4_RefSlice;
    let mut _3: *mut u8;
    let mut _5: usize;
    _5 = _0.f1;
    _3 = _0.f0;
    _2 = T4_RefSlice { f0: rt::non_null_field(_3), f1: _5 };
    _1 = T3_RefStr { f0: _2 };
    return _1;
}

/// `core::slice::comparing::compare_starts`
#[inline]
pub unsafe fn f186_compare_starts(mut _0: T4_RefSlice, mut _1: T4_RefSlice, mut _2: usize) -> i8 {
    let mut _3: i8;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    _4 = _0.f0;
    _5 = _1.f0;
    _6 = _4;
    _7 = _5;
    _3 = rt::compare_bytes(_6, _7, _2);
    return _3;
}

/// `core::time::seconds::nearest`
#[inline]
pub unsafe fn f187_nearest(mut _0: f64) -> T99_Duration {
    let mut _1: T99_Duration;
    let mut _2: u64;
    let mut _3: u64;
    let mut _4: u64;
    let mut _5: u64;
    let mut _6: bool;
    let mut _7: T99_Duration;
    let mut _8: u64;
    let mut _9: T39_Tally;
    let mut _10: u64;
    let mut _11: u64;
    let mut _12: u64;
    let mut _13: u64;
    let mut _14: u64;
    let mut _15: bool;
    let mut _16: T99_Duration;
    let mut _17: bool;
    let mut _18: T99_Duration;
    _2 = f273_to_bits(_0);
    _3 = rt::Int::shr(_2, 52i32 as u64);
    _6 = _3 >= 1075u64;
    if _6 {
        _8 = _0 as u64;
        _7 = f274_from_secs(_8);
        return _7;
    }
    _12 = rt::Int::shl(1u64, 52i32 as u64);
    _11 = rt::Int::rem(_2, _12);
    _13 = rt::Int::shl(1u64, 52i32 as u64);
    _10 = rt::Int::add(_11, _13);
    _14 = rt::Int::sub(1075u64, _3);
    _9 = T39_Tally { f0: _10, f1: _14 };
    _4 = _9.f0;
    _5 = _9.f1;
    _15 = _5 < 64u64;
    if _15 {
        _16 = f275_of_fraction(_4, _5);
        return _16;
    }
    _17 = _0 < f64::from_bits(0x3ddb7cdfd9d7bdbb);
    if _17 {
        _18 = f276_ZERO();
        return _18;
    }
    _1 = f277_of_small_fraction(_4, _5);
    return _1;
}

/// `core::time::impl-Duration::subsec_nanos`
#[inline]
pub unsafe fn f189_subsec_nanos(mut _0: *mut u8) -> u32 {
    let mut _1: u32;
    _1 = _0.wrapping_add(8).cast::<u32>().read();
    return _1;
}

/// `alloc::vec::impl-Vec-T-A-2::truncate<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<u8>>`
pub unsafe fn f190_truncate(mut _0: *mut u8, mut _1: usize) -> () {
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
    _3 = f278_drops_nothing();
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
                _12 = f279_slot(_5, _6);
                _14 = _12;
                _13 = f88_drop(_14);
                _6 = rt::Int::add(_6, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::buffer::deallocate_in<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f191_deallocate_in(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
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
    _5 = size_of::<u8>();
    _3 = rt::Int::mul(_2, _5);
    _6 = _1;
    _7 = align_of::<u8>();
    _8 = f281_deallocate(_0, _6, _3, _7);
    return ();
}

/// `core::mem::needs_drop<generated_5515cc7a453fbe40<std::string::String, f64>, impl core::ops::impl-Drop-for-A-B<std::string::String, f64, impl std::string::String::impl-Drop, impl core::ops::impl-Drop-for-T<f64>>>`
#[inline]
pub unsafe fn f194_needs_drop() -> bool {
    let mut _0: bool;
    let mut _1: bool;
    _1 = f282_drops_nothing();
    _0 = !_1;
    return _0;
}

/// `core::slot::impl-Slot-T-2::clear<generated_5515cc7a453fbe40<std::string::String, f64>, impl core::ops::impl-Drop-for-A-B<std::string::String, f64, impl std::string::String::impl-Drop, impl core::ops::impl-Drop-for-T<f64>>>`
#[inline]
pub unsafe fn f195_clear(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: ();
    let mut _3: *mut u8;
    _1 = _0;
    _3 = _1;
    _2 = f114_drop(_3);
    return ();
}

/// `alloc::vec::impl-Vec-T-A-2::truncate<core::slot::Slot<generated_5515cc7a453fbe40<std::string::String, f64>>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::slot::impl-Drop-for-Slot-T<generated_5515cc7a453fbe40<std::string::String, f64>>>`
pub unsafe fn f196_truncate(mut _0: *mut u8, mut _1: usize) -> () {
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
    _3 = f278_drops_nothing();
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
                _12 = f284_slot(_5, _6);
                _14 = _12;
                _13 = f88_drop(_14);
                _6 = rt::Int::add(_6, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::buffer::deallocate_in<core::slot::Slot<generated_5515cc7a453fbe40<std::string::String, f64>>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f197_deallocate_in(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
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
    _5 = size_of::<T97_Slot>();
    _3 = rt::Int::mul(_2, _5);
    _6 = _1;
    _7 = align_of::<T97_Slot>();
    _8 = f281_deallocate(_0, _6, _3, _7);
    return ();
}

/// `core::option::Option::impl-Drop::drop<u128, impl core::ops::impl-Drop-for-T<u128>>`
#[inline]
pub unsafe fn f198_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _4: u32;
    let mut _5: ();
    _4 = <T16_Option as rt::Enum>::variant(_0, true);
    match _4 as u32 {
        0 => {
            return ();
        }
        1 => {
            _1 = _0.wrapping_add(16);
            _5 = f88_drop(_1);
            return ();
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `std::collections::btree_map::leaves::impl-Node-K-V::least_in_leaf<std::string::String, boy_core::input::Change>`
/// `std::collections::btree_map::leaves::impl-Node-K-V::least_in_leaf<std::string::String, u64>`
/// `std::collections::btree_map::leaves::impl-Node-K-V::least_in_leaf<std::string::String, boy_core::anarchy::Player>`
#[inline(always)]
pub unsafe fn f199_least_in_leaf(mut _0: *mut u8) -> usize {
    let mut _1: usize;
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: *mut u8;
    _4 = _0.wrapping_add(const { rt::pick(12, 16) });
    _3 = f102_len(_4);
    _2 = _3 == 0usize;
    if _2 {
        _1 = 0usize;
    } else {
        _1 = 15usize;
    }
    return _1;
}

/// `std::collections::btree_map::leaves::end_leaf_mut<std::string::String, boy_core::input::Change>`
#[inline(always)]
pub unsafe fn f200_end_leaf_mut(mut _0: *mut u8, mut _1: bool) -> *mut u8 {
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
            _5 = f102_len(_6);
            _4 = _5 > 0usize;
            if _4 {
                _8 = _3;
                _7 = f288_end_index(_8, _1);
                _10 = _3.wrapping_add(const { rt::pick(12, 16) });
                _9 = f289_at_mut(_10, _7);
                _3 = _9;
            } else {
                break 'b0;
            }
        }
    }
    _2 = _3;
    return _2;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::len<std::string::String, boy_core::input::Change>`
/// `std::collections::btree_map::row::impl-Row-K-V-2::len<std::string::String, boy_core::anarchy::Player>`
/// `std::collections::btree_map::row::impl-Row-K-V-2::len<std::string::String, u64>`
#[inline(always)]
pub unsafe fn f201_len(mut _0: *mut u8) -> usize {
    let mut _1: usize;
    let mut _2: u16;
    _2 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
    _1 = _2 as usize;
    return _1;
}

/// `std::collections::btree_map::leaves::impl-RawMap-K-V-2::pop_first_and_mend<std::string::String, boy_core::input::Change, impl std::string::String::impl-Drop, impl boy_core::input::Change::impl-Drop>`
#[inline(never)]
pub unsafe fn f202_pop_first_and_mend(mut _0: *mut u8) -> T17_Option {
    let mut _1: T17_Option;
    let mut _2: T18_generated_5515cc7a453fbe40;
    let mut _3: T17_Option;
    let mut _4: *mut u8;
    let mut _5: T18_generated_5515cc7a453fbe40;
    let mut _6: T17_Option;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: ();
    let mut _13: u32;
    _4 = _0;
    _3 = f290_pop_first(_4);
    _13 = rt::Enum::variant_of(&_3);
    match _13 as u32 {
        1 => {
            _5 = rt::field::<_, T18_generated_5515cc7a453fbe40>(&_3, 1, 0);
            _2 = _5;
        }
        0 => {
            _6 = T17_Option::v0();
            return _6;
        }
        _ => {
            rt::unreachable();
        }
    }
    _7 = _0;
    _8 = _0.wrapping_add(const { rt::pick(24, 40) });
    _9 = f291_lose_one(_7, _8);
    _1 = T17_Option::v1(_2);
    return _1;
}

/// `std::collections::btree_map::raw::one_fewer`
#[inline]
pub unsafe fn f203_one_fewer(mut _0: usize) -> usize {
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

/// `std::collections::btree_map::row::impl-Row-K-V::pop_first<std::string::String, boy_core::input::Change>`
#[inline]
pub unsafe fn f204_pop_first(mut _0: *mut u8) -> T17_Option {
    let mut _1: T17_Option;
    let mut _2: usize;
    let mut _3: T4_RefSlice;
    let mut _4: T4_RefSlice;
    let mut _5: T18_generated_5515cc7a453fbe40;
    let mut _6: bool;
    let mut _7: u16;
    let mut _8: T17_Option;
    let mut _9: u16;
    let mut _10: T96_generated_5515cc7a453fbe40;
    let mut _12: *mut u8;
    let mut _13: usize;
    let mut _14: usize;
    let mut _15: u16;
    let mut _16: u16;
    let mut _17: T12_String;
    let mut _18: usize;
    let mut _19: *mut u8;
    let mut _20: T19_Change;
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
        _8 = T17_Option::v0();
        return _8;
    }
    _9 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _2 = _9 as usize;
    _15 = _0.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _13 = _15 as usize;
    _16 = _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _14 = _16 as usize;
    _12 = _0;
    _10 = f292_slots_mut_by(_12, _2, _13, _14);
    _3 = _10.f0;
    _4 = _10.f1;
    _18 = 0usize;
    _40 = _3.f1;
    _38 = _3.f0;
    _40 = rt::Int::sub(_40, _18);
    _40 = rt::Int::sub(_40, 1usize);
    _44 = _38.cast::<T126_Slot>().wrapping_add(_18).cast::<u8>();
    _19 = _44;
    _17 = f233_take(_19);
    _21 = 0usize;
    _40 = _4.f1;
    _38 = _4.f0;
    _40 = rt::Int::sub(_40, _21);
    _40 = rt::Int::sub(_40, 1usize);
    _44 = _38.cast::<T132_Slot>().wrapping_add(_21).cast::<u8>();
    _22 = _44;
    _20 = f293_take(_22);
    _5 = T18_generated_5515cc7a453fbe40 { f0: _17, f1: _20 };
    _25 = rt::Int::add(_2, 1usize);
    _24 = _0;
    _26 = f294_move_start(_24, _2, _25);
    _27 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _28 = rt::Int::add(_27, 1u16);
    _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().write(_28);
    _31 = _0;
    _34 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _32 = _34 as usize;
    _35 = _0.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _33 = _35 as usize;
    _30 = f295_shortcut(_31, _32, _33);
    _29 = rt::exact!(_30, usize, u16);
    _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().write(_29);
    _36 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
    _37 = rt::Int::sub(_36, 1u16);
    _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().write(_37);
    _1 = T17_Option::v1(_5);
    return _1;
}

/// `std::collections::btree_map::position::impl-Position::first`
#[inline]
pub unsafe fn f206_first() -> T73_Position {
    let mut _0: T73_Position;
    _0 = T73_Position { f0: 0u64 };
    return _0;
}

/// `std::collections::focus::impl-Focus-a-T-K-V::new<std::collections::btree_map::sorted::Sorted<std::string::String, boy_core::input::Change, impl std::string::impl-Ord-for-String>, std::string::String, boy_core::input::Change, std::collections::btree_map::entry::impl-Sorted-K-V::entry::closure-1<std::string::String, boy_core::input::Change, impl std::string::impl-Ord-for-String, impl std::string::String::impl-Drop, non_null, non_null>, impl std::collections::btree_map::entry::impl-Sorted-K-V::entry::closure-1::FnOnce<std::string::String, boy_core::input::Change, impl std::string::impl-Ord-for-String, impl std::string::String::impl-Drop>>`
#[inline(always)]
pub unsafe fn f207_new(mut _0: *mut u8, mut _1: T93_generated_5515cc7a453fbe40) -> T125_Result {
    let mut _2: T125_Result;
    let mut _3: *mut u8;
    let mut _4: T137_Result;
    let mut _5: *mut u8;
    let mut _6: T135_generated_5515cc7a453fbe40;
    let mut _7: T30_Block;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T75_Focus;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: ();
    let mut _15: *mut u8;
    let mut _19: u32;
    _3 = _0;
    _5 = _3;
    _4 = f297_find_in(_5, _1);
    _19 = rt::Enum::variant_of(&_4);
    match _19 as u32 {
        0 => {
            _6 = rt::field::<_, T135_generated_5515cc7a453fbe40>(&_4, 0, 0);
            _7 = _6.f0;
            _8 = _6.f1;
            _9 = _7.f0;
            _11 = _3;
            _12 = _9;
            _13 = _8;
            _10 = T75_Focus { f0: rt::non_null_field(_11), f1: rt::non_null_field(_12), f2: rt::non_null_field(_13) };
            _2 = T125_Result::v0(_10);
        }
        1 => {
            _14 = rt::field::<_, ()>(&_4, 1, 0);
            _15 = _3;
            _2 = T125_Result::v1(rt::non_null_field(_15));
        }
        _ => {
            rt::unreachable();
        }
    }
    return _2;
}

/// `std::collections::focus::impl-Focus-a-T-K-V::into_mut<std::collections::btree_map::sorted::Sorted<std::string::String, boy_core::input::Change, impl std::string::impl-Ord-for-String>, std::string::String, boy_core::input::Change>`
/// `std::collections::focus::impl-Focus-a-T-K-V::into_mut<std::collections::btree_map::sorted::Sorted<std::string::String, u64, impl std::string::impl-Ord-for-String>, std::string::String, u64>`
#[inline(always)]
pub unsafe fn f208_into_mut(mut _0: T75_Focus) -> *mut u8 {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    _2 = _0.f2;
    _1 = _2;
    return _1;
}

/// `std::collections::btree_map::leaves::impl-RawMap-K-V::insert_and_lend<std::string::String, boy_core::input::Change>`
pub unsafe fn f209_insert_and_lend(mut _0: *mut u8, mut _1: T73_Position, mut _2: T12_String, mut _3: T19_Change) -> *mut u8 {
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: usize;
    let mut _7: T4_RefSlice;
    let mut _8: *mut u8;
    let mut _9: bool;
    let mut _10: usize;
    let mut _11: *mut u8;
    let mut _12: T73_Position;
    let mut _14: *mut u8;
    let mut _15: T73_Position;
    let mut _16: T18_generated_5515cc7a453fbe40;
    let mut _17: *mut u8;
    let mut _18: *mut u8;
    let mut _19: T139_Option;
    let mut _20: *mut u8;
    let mut _21: T135_generated_5515cc7a453fbe40;
    let mut _22: usize;
    let mut _23: usize;
    let mut _24: *mut u8;
    let mut _25: ();
    let mut _26: T93_generated_5515cc7a453fbe40;
    let mut _27: *mut u8;
    let mut _28: *mut u8;
    let mut _32: ();
    _8 = _0;
    _7 = f298_leaf_at(_8, _1);
    _5 = _7.f0;
    _6 = _7.f1;
    _11 = _5;
    _10 = f201_len(_11);
    _9 = _10 >= 63usize;
    if _9 {
        _15 = _1;
        _16 = T18_generated_5515cc7a453fbe40 { f0: _2, f1: _3 };
        _14 = _0;
        _12 = f299_insert_at(_14, _15, _16);
        {
            let mut storage = core::mem::MaybeUninit::<T135_generated_5515cc7a453fbe40>::uninit();
            _18 = (&raw mut storage).cast::<u8>();
            _20 = _0;
            _19 = f300_hold_at(_20, _12);
            _21 = f301_unwrap_unchecked(_19);
            _18.cast::<T135_generated_5515cc7a453fbe40>().write(_21);
            _28 = rt::non_null(_18.wrapping_add(const { rt::pick(4, 8) }).cast::<*mut u8>().read());
            _17 = _28;
            _28 = _18;
            _32 = f88_drop(_28);
            return _17;
        }
    }
    _23 = _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().read();
    _22 = f303_one_more(_23);
    _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().write(_22);
    _24 = _5;
    _25 = f304_insert(_24, _6, _2, _3);
    _27 = _5;
    _26 = f305_at_mut(_27, _6);
    _28 = _26.f1;
    _4 = _28;
    return _4;
}

/// `alloc::alloc::checked_size<boy_core::status::Component>`
pub unsafe fn f210_checked_size(mut _0: usize) -> usize {
    let mut _1: usize;
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: T140_generated_7f443bcd057b90f4;
    let mut _5: usize;
    _3 = f306_max_count();
    _2 = _0 > _3;
    if _2 {
        _4 = f307_out_of_memory();
        rt::unreachable();
    }
    _5 = size_of::<T63_Component>();
    _1 = rt::Int::mul(_0, _5);
    return _1;
}

/// `alloc::alloc::allocate_bytes`
#[inline]
pub unsafe fn f211_allocate_bytes(mut _0: usize, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T141_Result;
    let mut _6: *mut u8;
    let mut _7: T140_generated_7f443bcd057b90f4;
    let mut _11: u32;
    _4 = S8_LEDGER.get();
    _3 = _4;
    _5 = f308_take(_0, _1);
    _11 = rt::Enum::variant_of(&_5);
    match _11 as u32 {
        0 => {
            _6 = rt::field::<_, *mut u8>(&_5, 0, const { rt::pick(4, 8) });
            _2 = _6;
        }
        1 => {
            _7 = f307_out_of_memory();
            rt::unreachable();
        }
        _ => {
            rt::unreachable();
        }
    }
    return _2;
}

/// `core::num::overflow::impl-Overflow-for-u128::overflow`
#[inline]
pub unsafe fn f212_overflow(mut _0: u128) -> T104_TryFromIntError {
    let mut _1: T104_TryFromIntError;
    let mut _2: T62_Label;
    _2 = T62_Label::v2();
    _1 = T104_TryFromIntError { f0: _2 };
    return _1;
}

/// `core::result::Result::impl-Drop::drop<u32, core::num::TryFromIntError, impl core::ops::impl-Drop-for-T<u32>, impl core::ops::impl-Drop-for-T<core::num::TryFromIntError>>`
#[inline]
pub unsafe fn f214_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _4: u32;
    let mut _5: ();
    _4 = <T103_Result as rt::Enum>::variant(_0, true);
    match _4 as u32 {
        0 => {
            _1 = _0.wrapping_add(4);
            _5 = f88_drop(_1);
            return ();
        }
        1 => {
            _1 = _0.wrapping_add(1);
            _5 = f88_drop(_1);
            return ();
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `alloc::vec::buffer::least_capacity`
#[inline]
pub unsafe fn f215_least_capacity(mut _0: usize) -> usize {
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
pub unsafe fn f216_max(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize;
    _2 = Ord::max(_0, _1);
    return _2;
}

/// `alloc::vec::buffer::resize_or_abort<alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline(never)]
pub unsafe fn f217_resize_or_abort(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize, mut _4: usize, mut _5: usize) -> *mut u8 {
    let mut _6: *mut u8;
    let mut _7: T141_Result;
    let mut _8: *mut u8;
    let mut _9: T140_generated_7f443bcd057b90f4;
    let mut _13: u32;
    _7 = f310_resize(_0, _1, _2, _3, _4, _5);
    _13 = rt::Enum::variant_of(&_7);
    match _13 as u32 {
        0 => {
            _8 = rt::field::<_, *mut u8>(&_7, 0, const { rt::pick(4, 8) });
            _6 = _8;
        }
        1 => {
            _9 = f307_out_of_memory();
            rt::unreachable();
        }
        _ => {
            rt::unreachable();
        }
    }
    return _6;
}

/// `core::time::floats::impl-Duration::seconds_f64`
#[inline]
pub unsafe fn f218_seconds_f64(mut _0: T99_Duration) -> f64 {
    let mut _1: *mut u8;
    let mut _2: f64;
    let mut _3: f64;
    let mut _4: u32;
    let mut _5: *mut u8;
    let mut _6: f64;
    let mut _7: f64;
    let mut _8: u64;
    {
        let mut storage = core::mem::MaybeUninit::<T99_Duration>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T99_Duration>().write(_0);
        _5 = _1;
        _4 = f189_subsec_nanos(_5);
        _3 = _4 as f64;
        _8 = _1.cast::<u64>().read();
        _6 = _8 as f64;
        _7 = _3 / f64::from_bits(0x41cdcd6500000000);
        _2 = _6 + _7;
        return _2;
    }
    rt::unreachable()
}

/// `std::collections::btree_map::node::impl-Node-K-V::new<std::string::String, boy_core::anarchy::Player>`
/// `std::collections::btree_map::node::impl-Node-K-V::new<std::string::String, u64>`
/// `std::collections::btree_map::node::impl-Node-K-V::new<std::string::String, boy_core::input::Change>`
pub unsafe fn f219_new() -> T28_Node {
    let mut _0: T28_Node;
    let mut _1: T29_Row;
    let mut _2: T8_Vec;
    _1 = f311_new();
    _2 = f312_new();
    _0 = T28_Node { f0: _1, f1: _2 };
    return _0;
}

/// `std::collections::btree_map::search::NO_TREND`
#[inline]
pub unsafe fn f220_NO_TREND() -> T33_Trend {
    let mut _0: T33_Trend;
    _0 = T33_Trend { f0: 0u16 };
    return _0;
}

/// `std::collections::btree_map::iter::impl-RawMap-K-V::iter_mut<std::string::String, boy_core::anarchy::Player>`
#[inline]
pub unsafe fn f222_iter_mut(mut _0: *mut u8) -> T78_IterMut {
    let mut _1: T78_IterMut;
    let mut _2: usize;
    let mut _3: T79_EntriesMut;
    let mut _4: *mut u8;
    _2 = _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().read();
    _4 = _0;
    _3 = f315_new(_4);
    _1 = T78_IterMut { f0: _3, f1: _2 };
    return _1;
}

/// `std::collections::btree_map::lending::impl-EntriesMut-a-K-V::next<std::string::String, boy_core::anarchy::Player>`
#[inline(always)]
pub unsafe fn f223_next(mut _0: *mut u8) -> T92_Option {
    let mut _1: T92_Option;
    let mut _2: T92_Option;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = f167_next(_3);
    _1 = _2;
    return _1;
}

/// `alloc::vec::buffer::dangling_address<std::string::String>`
#[inline]
pub unsafe fn f225_dangling_address() -> usize {
    let mut _0: usize;
    let mut _1: usize;
    let mut _2: bool;
    _1 = align_of::<T12_String>();
    _2 = _1 < 16usize;
    if _2 {
        _0 = 16usize;
    } else {
        _0 = _1;
    }
    return _0;
}

/// `std::collections::btree_map::iter::impl-RawMap-K-V::iter<std::string::String, u64>`
#[inline]
pub unsafe fn f226_iter(mut _0: *mut u8) -> T91_Iter {
    let mut _1: T91_Iter;
    let mut _2: T80_Entries;
    let mut _3: usize;
    _2 = f316_new(_0);
    _3 = _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().read();
    _1 = T91_Iter { f0: _2, f1: _3 };
    return _1;
}

/// `std::collections::btree_map::ranges::impl-Entries-a-K-V::next<std::string::String, u64>`
#[inline(always)]
pub unsafe fn f227_next(mut _0: *mut u8) -> T92_Option {
    let mut _2: T92_Option;
    let mut _3: *mut u8;
    let mut _4: T93_generated_5515cc7a453fbe40;
    let mut _5: T92_Option;
    let mut _6: bool;
    let mut _7: u64;
    let mut _8: u64;
    let mut _9: T81_Run;
    let mut _10: T73_Position;
    let mut _11: T130_generated_5515cc7a453fbe40;
    let mut _12: *mut u8;
    let mut _13: T73_Position;
    let mut _14: T73_Position;
    let mut _15: T81_Run;
    let mut _16: T73_Position;
    let mut _17: bool;
    let mut _18: T81_Run;
    let mut _19: T92_Option;
    let mut _20: T81_Run;
    let mut _21: T81_Run;
    let mut _22: T129_generated_5515cc7a453fbe40;
    let mut _23: T81_Run;
    let mut _24: T81_Run;
    let mut _25: T81_Run;
    let mut _26: T81_Run;
    let mut _30: u32;
    'b0: {
        'l1: loop {
            'b2: {
                'b3: {
                    _3 = _0;
                    _2 = f317_next(_3);
                    _30 = rt::Enum::variant_of(&_2);
                    match _30 as u32 {
                        1 => {
                        }
                        _ => {
                            break 'b3;
                        }
                    }
                    _4 = rt::field::<_, T93_generated_5515cc7a453fbe40>(&_2, 1, 0);
                    _5 = T92_Option::v1(_4);
                    return _5;
                }
            }
            _7 = _0.wrapping_add(const { rt::pick(24, 48) }).cast::<u64>().read();
            _8 = _0.wrapping_add(const { rt::pick(32, 56) }).cast::<u64>().read();
            _6 = _7 < _8;
            if _6 {
                _12 = rt::non_null(_0.wrapping_add(const { rt::pick(20, 40) }).cast::<*mut u8>().read());
                _13 = _0.wrapping_add(const { rt::pick(24, 48) }).cast::<T73_Position>().read();
                _14 = _0.wrapping_add(const { rt::pick(32, 56) }).cast::<T73_Position>().read();
                _11 = f318_first_run(_12, _13, _14);
                _9 = _11.f0;
                _10 = _11.f1;
                _15 = _9;
                _0.cast::<T81_Run>().write(_15);
                _16 = _10;
                _0.wrapping_add(const { rt::pick(24, 48) }).cast::<T73_Position>().write(_16);
            } else {
                _18 = _0.wrapping_add(const { rt::pick(40, 64) }).cast::<T81_Run>().read();
                _17 = f262_is_empty(_18);
                if _17 {
                    _19 = T92_Option::v0();
                    return _19;
                } else {
                    _23 = _0.wrapping_add(const { rt::pick(40, 64) }).cast::<T81_Run>().read();
                    _24 = f320_empty();
                    _22 = T129_generated_5515cc7a453fbe40 { f0: _23, f1: _24 };
                    _20 = _22.f0;
                    _21 = _22.f1;
                    _25 = _20;
                    _0.cast::<T81_Run>().write(_25);
                    _26 = _21;
                    _0.wrapping_add(const { rt::pick(40, 64) }).cast::<T81_Run>().write(_26);
                }
            }
        }
    }
    rt::unreachable()
}

/// `alloc::vec::buffer::grow_to<std::string::String, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f228_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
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
    _5 = size_of::<T12_String>();
    _6 = align_of::<T12_String>();
    {
        let mut storage = core::mem::MaybeUninit::<T10_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T10_Global>().read();
        _7.cast::<T10_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f217_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T10_Global>().read();
        _0.cast::<T10_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `alloc::vec::slot<std::string::String>`
#[inline]
pub unsafe fn f229_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T12_String>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _2 = _3.with_addr(_4);
    return _2;
}

/// `alloc::vec::into_iter::impl-IntoIter-T-A::new<std::string::String, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f230_new(mut _0: T8_Vec) -> T67_IntoIter {
    let mut _1: T67_IntoIter;
    let mut _2: T8_Vec;
    _2 = f321_into_slots(_0);
    _1 = T67_IntoIter { f0: _2, f1: 0usize };
    return _1;
}

/// `alloc::vec::impl-DerefSliceMut-for-Vec-T-A::deref_mut<core::slot::Slot<std::string::String>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f232_deref_mut(mut _0: *mut u8) -> T4_RefSlice {
    let mut _1: T4_RefSlice;
    let mut _2: T4_RefSlice;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T4_RefSlice;
    let mut _6: T4_RefSlice;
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
    _6 = f322_from_raw_parts_mut(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T4_RefSlice { f0: rt::non_null_field(_10), f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T4_RefSlice { f0: rt::non_null_field(_10), f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T4_RefSlice { f0: rt::non_null_field(_10), f1: _12 };
    return _1;
}

/// `core::slot::impl-Slot-T-2::take<std::string::String>`
#[inline]
pub unsafe fn f233_take(mut _0: *mut u8) -> T12_String {
    let mut _1: T12_String;
    let mut _2: *mut u8;
    _2 = _0;
    _1 = _2.cast::<T12_String>().read();
    return _1;
}

/// `std::collections::btree_map::raw::impl-RawMap-K-V-3::remove<std::string::String, u64, impl std::string::impl-Ord-for-String, impl std::string::String::impl-Drop, impl core::ops::impl-Drop-for-T<u64>, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<std::string::String, impl std::string::impl-Ord-for-String>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<std::string::String, impl std::string::impl-Ord-for-String>>`
pub unsafe fn f234_remove(mut _0: *mut u8, mut _1: *mut u8) -> T2_Option {
    let mut _2: T2_Option;
    let mut _3: u64;
    let mut _4: *mut u8;
    let mut _5: T146_Option;
    let mut _6: *mut u8;
    let mut _7: T145_generated_5515cc7a453fbe40;
    let mut _8: T2_Option;
    let mut _9: *mut u8;
    let mut _12: u32;
    let mut _13: ();
    {
        let mut storage = core::mem::MaybeUninit::<T145_generated_5515cc7a453fbe40>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _6 = _0;
        _5 = f323_remove_entry(_6, _1);
        _12 = rt::Enum::variant_of(&_5);
        match _12 as u32 {
            1 => {
                _7 = rt::field::<_, T145_generated_5515cc7a453fbe40>(&_5, 1, 0);
                _4.cast::<T145_generated_5515cc7a453fbe40>().write(_7);
            }
            0 => {
                _8 = T2_Option::v0();
                return _8;
            }
            _ => {
                rt::unreachable();
            }
        }
        _3 = _4.wrapping_add(const { rt::pick_layout(12, 16, 24) }).cast::<u64>().read();
        _9 = _4;
        _13 = f49_drop(_9);
    }
    _2 = T2_Option::v1(_3);
    return _2;
}

/// `alloc::vec::gap::drop_run<std::string::String, impl std::string::String::impl-Drop>`
#[inline]
pub unsafe fn f235_drop_run(mut _0: T4_RefSlice, mut _1: usize, mut _2: usize) -> () {
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: bool;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: ();
    let mut _9: *mut u8;
    let mut _11: usize;
    let mut _15: *mut u8;
    _4 = f324_needs_drop();
    _3 = !_4;
    if _3 {
        return ();
    }
    'b0: {
        'l1: loop {
            _5 = _1 != _2;
            if _5 {
                _6 = _1;
                _11 = _0.f1;
                _9 = _0.f0;
                _11 = rt::Int::sub(_11, _6);
                _11 = rt::Int::sub(_11, 1usize);
                _15 = _9.cast::<T126_Slot>().wrapping_add(_6).cast::<u8>();
                _7 = _15;
                _8 = f325_clear(_7);
                _1 = rt::Int::add(_1, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<core::slot::Slot<std::string::String>, alloc::alloc::Global, impl core::slot::impl-Drop-for-Slot-T<std::string::String>, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f237_drop(mut _0: *mut u8) -> () {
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
    _4 = f326_truncate(_3, 0usize);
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
        _10 = f327_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(const { rt::pick(12, 24) });
        _14 = _5.cast::<T10_Global>().read();
        _12.cast::<T10_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(const { rt::pick(12, 24) });
    _19 = f88_drop(_15);
    return ();
}

/// `std::collections::btree_map::raw::impl-RawMap-K-V::into_entries<std::string::String, boy_core::input::Change>`
#[inline]
pub unsafe fn f238_into_entries(mut _0: T27_RawMap) -> T87_IntoEntries {
    let mut _1: *mut u8;
    let mut _2: T87_IntoEntries;
    let mut _3: usize;
    let mut _4: *mut u8;
    let mut _5: T28_Node;
    let mut _6: T27_RawMap;
    {
        let mut storage = core::mem::MaybeUninit::<T27_RawMap>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T27_RawMap>().write(_0);
        _4 = _1;
        _3 = f120_len(_4);
        _6 = _1.cast::<T27_RawMap>().read();
        _5 = f328_into_root(_6);
        _2 = f329_new(_5, _3);
        return _2;
    }
    rt::unreachable()
}

/// `std::collections::btree_map::row::impl-Taking-K-V-2::is_empty<std::string::String, boy_core::input::Change>`
#[inline]
pub unsafe fn f239_is_empty(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _2: usize;
    let mut _3: usize;
    let mut _4: u32;
    _2 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
    _4 = _0.wrapping_add(const { rt::pick(8, 16) }).cast::<u32>().read();
    _3 = _4 as usize;
    _1 = _2 == _3;
    return _1;
}

/// `core::num::unsigned::arithmetic::impl-usize::wrapping_sub`
#[inline]
pub unsafe fn f240_wrapping_sub(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize;
    _2 = _0.wrapping_sub(_1);
    return _2;
}

/// `std::collections::btree_map::row::impl-Taking-K-V-2::take_first<std::string::String, boy_core::input::Change>`
#[inline]
pub unsafe fn f241_take_first(mut _0: *mut u8) -> T17_Option {
    let mut _1: T17_Option;
    let mut _2: usize;
    let mut _3: T4_RefSlice;
    let mut _4: T4_RefSlice;
    let mut _5: T96_generated_5515cc7a453fbe40;
    let mut _7: *mut u8;
    let mut _8: usize;
    let mut _9: u16;
    let mut _10: usize;
    let mut _11: T18_generated_5515cc7a453fbe40;
    let mut _12: T12_String;
    let mut _13: usize;
    let mut _14: *mut u8;
    let mut _15: T19_Change;
    let mut _16: usize;
    let mut _17: *mut u8;
    let mut _18: *mut u8;
    let mut _20: usize;
    let mut _24: *mut u8;
    _2 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
    _9 = _0.wrapping_add(const { rt::pick(12, 20) }).cast::<u16>().read();
    _8 = _9 as usize;
    _7 = _0;
    _5 = f330_slots_mut(_7, 0usize, _8);
    _3 = _5.f0;
    _4 = _5.f1;
    _10 = rt::Int::add(_2, 1usize);
    _0.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().write(_10);
    _13 = _2;
    _20 = _3.f1;
    _18 = _3.f0;
    _20 = rt::Int::sub(_20, _13);
    _20 = rt::Int::sub(_20, 1usize);
    _24 = _18.cast::<T126_Slot>().wrapping_add(_13).cast::<u8>();
    _14 = _24;
    _12 = f233_take(_14);
    _16 = _2;
    _20 = _4.f1;
    _18 = _4.f0;
    _20 = rt::Int::sub(_20, _16);
    _20 = rt::Int::sub(_20, 1usize);
    _24 = _18.cast::<T132_Slot>().wrapping_add(_16).cast::<u8>();
    _17 = _24;
    _15 = f293_take(_17);
    _11 = T18_generated_5515cc7a453fbe40 { f0: _12, f1: _15 };
    _1 = T17_Option::v1(_11);
    return _1;
}

/// `alloc::boxed::impl-DerefMut-for-Box-T-A::deref_mut<std::collections::btree_map::walks::Remains<std::string::String, boy_core::input::Change>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f242_deref_mut(mut _0: *mut u8) -> *mut u8 {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    _2 = _0;
    _1 = rt::non_null(_2.cast::<*mut u8>().read());
    return _1;
}

/// `std::collections::btree_map::row::impl-Taking-K-V::take_all<std::string::String, boy_core::input::Change>`
#[inline]
pub unsafe fn f243_take_all(mut _0: *mut u8) -> T29_Row {
    let mut _1: T29_Row;
    let mut _2: usize;
    let mut _3: u32;
    let mut _4: u16;
    let mut _5: *mut u8;
    let mut _6: T147_generated_2ddfb47c19085556;
    let mut _7: usize;
    let mut _8: u32;
    let mut _9: u16;
    let mut _10: *mut u8;
    let mut _11: T30_Block;
    let mut _12: T30_Block;
    let mut _13: usize;
    let mut _14: u32;
    let mut _15: u16;
    let mut _16: T147_generated_2ddfb47c19085556;
    let mut _17: *mut u8;
    let mut _18: ();
    let mut _19: u16;
    let mut _20: usize;
    let mut _21: *mut u8;
    let mut _22: usize;
    let mut _23: T30_Block;
    let mut _24: u16;
    let mut _25: u32;
    let mut _26: u32;
    let mut _27: u16;
    {
        let mut storage = core::mem::MaybeUninit::<T30_Block>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _7 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
        _8 = _0.wrapping_add(const { rt::pick(8, 16) }).cast::<u32>().read();
        _9 = _0.wrapping_add(const { rt::pick(12, 20) }).cast::<u16>().read();
        _6 = T147_generated_2ddfb47c19085556 { f0: _7, f1: _8, f2: _9 };
        _2 = _6.f0;
        _3 = _6.f1;
        _4 = _6.f2;
        _10 = _0;
        _11 = f331_empty();
        _12 = f332_replace(_10, _11);
        _5.cast::<T30_Block>().write(_12);
        _16 = T147_generated_2ddfb47c19085556 { f0: 0usize, f1: 0u32, f2: 0u16 };
        _13 = _16.f0;
        _14 = _16.f1;
        _15 = _16.f2;
        _0.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().write(_13);
        _0.wrapping_add(const { rt::pick(8, 16) }).cast::<u32>().write(_14);
        _0.wrapping_add(const { rt::pick(12, 20) }).cast::<u16>().write(_15);
        _17 = _5;
        _18 = f294_move_start(_17, 0usize, _2);
        _21 = _5;
        _22 = _4 as usize;
        _20 = f295_shortcut(_21, _2, _22);
        _19 = rt::exact!(_20, usize, u16);
        _23 = _5.cast::<T30_Block>().read();
        _26 = rt::exact!(_2, usize, u32);
        _25 = rt::Int::sub(_3, _26);
        _24 = rt::exact!(_25, u32, u16);
        _27 = rt::exact!(_2, usize, u16);
        _1 = T29_Row { f0: _23, f1: _24, f2: _27, f3: _4, f4: _19 };
    }
    return _1;
}

/// `std::collections::btree_map::walks::impl-Remains-K-V::first_run<std::string::String, boy_core::input::Change, impl std::string::String::impl-Drop, impl boy_core::input::Change::impl-Drop>`
#[inline(never)]
pub unsafe fn f244_first_run(mut _0: *mut u8, mut _1: T29_Row) -> T88_Taking {
    let mut _2: *mut u8;
    let mut _3: T88_Taking;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: ();
    let mut _7: T29_Row;
    {
        let mut storage = core::mem::MaybeUninit::<T29_Row>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T29_Row>().write(_1);
        _4 = _0;
        _5 = _2;
        _6 = f333_take_first(_4, _5);
        _7 = _2.cast::<T29_Row>().read();
        _3 = f334_new(_7);
        return _3;
    }
    rt::unreachable()
}

/// `std::collections::btree_map::row::impl-Drop-for-Taking-K-V::drop<std::string::String, boy_core::input::Change, impl std::string::String::impl-Drop, impl boy_core::input::Change::impl-Drop>`
#[inline]
pub unsafe fn f245_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: T29_Row;
    let mut _5: *mut u8;
    let mut _9: ();
    _1 = _0;
    {
        let mut storage = core::mem::MaybeUninit::<T29_Row>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _3 = _1;
        _4 = f243_take_all(_3);
        _2.cast::<T29_Row>().write(_4);
        _5 = _2;
        _9 = f335_drop(_5);
    }
    _5 = _0;
    _9 = f88_drop(_5);
    return ();
}

/// `core::mem::swap<std::collections::btree_map::row::Taking<std::string::String, boy_core::input::Change>>`
pub unsafe fn f246_swap(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: bool;
    let mut _6: ();
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: ();
    _2 = _0;
    _3 = _1;
    _4 = size_of::<T88_Taking>();
    _5 = _4 <= 128usize;
    if _5 {
        _6 = f337_swap_values(_2, _3);
    } else {
        _7 = _2;
        _8 = _3;
        _9 = f338_swap_bytes(_7, _8, _4);
    }
    return ();
}

/// `std::collections::btree_map::raw::impl-RawMap-K-V-3::remove<std::string::String, boy_core::anarchy::Player, impl std::string::impl-Ord-for-String, impl std::string::String::impl-Drop, impl boy_core::anarchy::Player::impl-Drop, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<std::string::String, impl std::string::impl-Ord-for-String>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<std::string::String, impl std::string::impl-Ord-for-String>>`
pub unsafe fn f247_remove(mut _0: *mut u8, mut _1: *mut u8) -> T117_Option {
    let mut _2: T117_Option;
    let mut _3: T61_Player;
    let mut _4: *mut u8;
    let mut _5: T148_Option;
    let mut _6: *mut u8;
    let mut _7: T60_generated_5515cc7a453fbe40;
    let mut _8: T117_Option;
    let mut _9: *mut u8;
    let mut _12: u32;
    let mut _13: ();
    {
        let mut storage = core::mem::MaybeUninit::<T60_generated_5515cc7a453fbe40>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _6 = _0;
        _5 = f339_remove_entry(_6, _1);
        _12 = rt::Enum::variant_of(&_5);
        match _12 as u32 {
            1 => {
                _7 = rt::field::<_, T60_generated_5515cc7a453fbe40>(&_5, 1, 0);
                _4.cast::<T60_generated_5515cc7a453fbe40>().write(_7);
            }
            0 => {
                _8 = T117_Option::v0();
                return _8;
            }
            _ => {
                rt::unreachable();
            }
        }
        _3 = _4.wrapping_add(const { rt::pick(16, 32) }).cast::<T61_Player>().read();
        _9 = _4;
        _13 = f49_drop(_9);
    }
    _2 = T117_Option::v1(_3);
    return _2;
}

/// `std::collections::btree_map::raw::impl-RawMap-K-V-3::insert<std::string::String, boy_core::anarchy::Player, impl std::string::impl-Ord-for-String, impl std::string::String::impl-Drop, impl boy_core::anarchy::Player::impl-Drop>`
pub unsafe fn f248_insert(mut _0: *mut u8, mut _1: T12_String, mut _2: T61_Player) -> T117_Option {
    let mut _3: T117_Option;
    let mut _5: *mut u8;
    let mut _6: T12_String;
    let mut _7: T61_Player;
    let mut _8: T10_Global;
    _6 = _1;
    _7 = _2;
    _8 = T10_Global {  };
    _5 = _0;
    _3 = f340_insert_by(_5, _6, _7, _8);
    return _3;
}

/// `boy_core::anarchy::impl-Crowd::apply::closure-1::FnOnce::call_once`
pub unsafe fn f249_call_once(mut _0: T30_Block, mut _1: T73_Position) -> bool {
    let mut _2: u64;
    let mut _3: bool;
    let mut _4: u64;
    let mut _5: *mut u8;
    _2 = _1.f0;
    _5 = _0.f0;
    _4 = _5.cast::<u64>().read();
    _3 = f146_live(_4, _2);
    return _3;
}

/// `std::collections::btree_map::entry::impl-Sorted-K-V::entry<std::string::String, u64, impl std::string::impl-Ord-for-String, impl std::string::String::impl-Drop>`
#[inline]
pub unsafe fn f251_entry(mut _0: *mut u8, mut _1: T12_String) -> T71_Entry {
    let mut _2: *mut u8;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T125_Result;
    let mut _8: T73_Position;
    let mut _9: T93_generated_5515cc7a453fbe40;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _13: *mut u8;
    let mut _14: T93_generated_5515cc7a453fbe40;
    let mut _15: T75_Focus;
    let mut _16: T71_Entry;
    let mut _17: T74_OccupiedEntry;
    let mut _18: T75_Focus;
    let mut _19: T76_Place;
    let mut _20: T73_Position;
    let mut _21: *mut u8;
    let mut _22: T71_Entry;
    let mut _23: T72_VacantEntry;
    let mut _24: *mut u8;
    let mut _25: T12_String;
    let mut _26: T73_Position;
    let mut _27: *mut u8;
    let mut _30: u32;
    let mut _31: ();
    {
        let mut storage = core::mem::MaybeUninit::<T12_String>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T12_String>().write(_1);
        {
            let mut storage = core::mem::MaybeUninit::<T73_Position>::uninit();
            _4 = (&raw mut storage).cast::<u8>();
            _8 = f206_first();
            _4.cast::<T73_Position>().write(_8);
            _10 = _2;
            _11 = _4;
            _9 = T93_generated_5515cc7a453fbe40 { f0: rt::non_null_field(_10), f1: rt::non_null_field(_11) };
            _5 = _9.f0;
            _6 = _9.f1;
            _14 = T93_generated_5515cc7a453fbe40 { f0: rt::non_null_field(_5), f1: rt::non_null_field(_6) };
            _13 = _0;
            _7 = f341_new(_13, _14);
            _30 = rt::Enum::variant_of(&_7);
            match _30 as u32 {
                0 => {
                    _15 = rt::field::<_, T75_Focus>(&_7, 0, 0);
                    _18 = _15;
                    _20 = _4.cast::<T73_Position>().read();
                    _19 = T76_Place::v1(_20);
                    _17 = T74_OccupiedEntry { f0: _18, f1: _19 };
                    _16 = T71_Entry::v1(_17);
                    _27 = _2;
                    _31 = f49_drop(_27);
                    return _16;
                }
                1 => {
                    _21 = rt::field::<_, *mut u8>(&_7, 1, const { rt::pick(4, 8) });
                    _24 = _21;
                    _25 = _2.cast::<T12_String>().read();
                    _26 = _4.cast::<T73_Position>().read();
                    _23 = T72_VacantEntry { f0: rt::non_null_field(_24), f1: _25, f2: _26 };
                    _22 = T71_Entry::v0(_23);
                    return _22;
                }
                _ => {
                    rt::unreachable();
                }
            }
        }
    }
    rt::unreachable()
}

/// `std::collections::btree_map::entry::impl-VacantEntry-a-K-V::insert<std::string::String, u64, impl std::string::impl-Ord-for-String>`
pub unsafe fn f254_insert(mut _0: T72_VacantEntry, mut _1: u64) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: T12_String;
    let mut _5: T73_Position;
    let mut _6: *mut u8;
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = _0.f2;
    _6 = _3;
    _2 = f343_insert_and_lend(_6, _5, _4, _1);
    return _2;
}

/// `core::option::Option::impl-Drop::drop<alloc::boxed::Box<std::collections::btree_map::walks::Remains<std::string::String, boy_core::input::Change>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>, impl alloc::boxed::impl-Drop-for-Box-T-A<std::collections::btree_map::walks::Remains<std::string::String, boy_core::input::Change>, alloc::alloc::Global, impl std::collections::btree_map::walks::impl-Drop-for-Remains-K-V<std::string::String, boy_core::input::Change, impl std::string::String::impl-Drop, impl boy_core::input::Change::impl-Drop>, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>>`
#[inline]
pub unsafe fn f255_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _4: u32;
    let mut _5: ();
    _4 = <T89_Option as rt::Enum>::variant(_0, true);
    match _4 as u32 {
        0 => {
            return ();
        }
        1 => {
            _1 = _0;
            _5 = f344_drop(_1);
            return ();
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `std::collections::btree_map::impl-BTreeMap-K-V::get<std::string::String, boy_core::anarchy::Player, impl std::string::impl-Ord-for-String, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<std::string::String, impl std::string::impl-Ord-for-String>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<std::string::String, impl std::string::impl-Ord-for-String>>`
#[inline]
pub unsafe fn f257_get(mut _0: *mut u8, mut _1: *mut u8) -> T85_Option {
    let mut _2: T85_Option;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = f345_get(_3, _1);
    return _2;
}

/// `core::option::impl-Option-T::is_some<non_null>`
#[inline]
pub unsafe fn f258_is_some(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _5: u32;
    _5 = <T85_Option as rt::Enum>::variant(_0, true);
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

/// `std::collections::btree_map::ranges::impl-Entries-a-K-V::new<std::string::String, boy_core::anarchy::Player>`
#[inline(always)]
pub unsafe fn f259_new(mut _0: *mut u8) -> T80_Entries {
    let mut _1: T80_Entries;
    let mut _2: T81_Run;
    let mut _3: T73_Position;
    let mut _4: T130_generated_5515cc7a453fbe40;
    let mut _5: T81_Run;
    let mut _6: T73_Position;
    let mut _7: T73_Position;
    let mut _8: T81_Run;
    _4 = f346_end_run(_0, true);
    _2 = _4.f0;
    _3 = _4.f1;
    _5 = _2;
    _6 = _3;
    _7 = f347_last();
    _8 = f263_empty();
    _1 = f348_of_parts(_5, _0, _6, _7, _8);
    return _1;
}

/// `std::collections::btree_map::runs::impl-Run-a-K-V::next<std::string::String, boy_core::anarchy::Player>`
#[inline(always)]
pub unsafe fn f260_next(mut _0: *mut u8) -> T92_Option {
    let mut _1: T92_Option;
    let mut _2: usize;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: T4_RefSlice;
    let mut _6: T92_Option;
    let mut _7: usize;
    let mut _8: T93_generated_5515cc7a453fbe40;
    let mut _9: *mut u8;
    let mut _10: usize;
    let mut _11: *mut u8;
    let mut _12: usize;
    let mut _13: *mut u8;
    let mut _15: usize;
    let mut _19: *mut u8;
    _2 = _0.wrapping_add(const { rt::pick(16, 32) }).cast::<usize>().read();
    _5 = _0.cast::<T4_RefSlice>().read();
    _4 = f97_len(_5);
    _3 = _2 >= _4;
    if _3 {
        _6 = T92_Option::v0();
        return _6;
    }
    _7 = rt::Int::add(_2, 1usize);
    _0.wrapping_add(const { rt::pick(16, 32) }).cast::<usize>().write(_7);
    _10 = _2;
    _15 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
    _13 = rt::non_null(_0.cast::<*mut u8>().read());
    _15 = rt::Int::sub(_15, _10);
    _15 = rt::Int::sub(_15, 1usize);
    _19 = _13.cast::<T12_String>().wrapping_add(_10).cast::<u8>();
    _9 = _19;
    _12 = _2;
    _15 = _0.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
    _13 = rt::non_null(_0.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
    _15 = rt::Int::sub(_15, _12);
    _15 = rt::Int::sub(_15, 1usize);
    _19 = _13.cast::<T61_Player>().wrapping_add(_12).cast::<u8>();
    _11 = _19;
    _8 = T93_generated_5515cc7a453fbe40 { f0: rt::non_null_field(_9), f1: rt::non_null_field(_11) };
    _1 = T92_Option::v1(_8);
    return _1;
}

/// `std::collections::btree_map::ranges::impl-RawMap-K-V::first_run<std::string::String, boy_core::anarchy::Player>`
#[inline(never)]
pub unsafe fn f261_first_run(mut _0: *mut u8, mut _1: T73_Position, mut _2: T73_Position) -> T130_generated_5515cc7a453fbe40 {
    let mut _4: *mut u8;
    let mut _5: T99_Duration;
    let mut _6: T73_Position;
    let mut _7: T152_generated_2ddfb47c19085556;
    let mut _8: *mut u8;
    let mut _9: T99_Duration;
    let mut _10: usize;
    let mut _11: u64;
    let mut _12: usize;
    let mut _13: *mut u8;
    let mut _14: bool;
    let mut _15: u64;
    let mut _16: usize;
    let mut _17: *mut u8;
    let mut _18: usize;
    let mut _19: usize;
    let mut _20: u64;
    let mut _21: u64;
    let mut _22: T130_generated_5515cc7a453fbe40;
    let mut _23: T81_Run;
    let mut _24: *mut u8;
    let mut _25: T99_Duration;
    let mut _26: T73_Position;
    let mut _27: bool;
    let mut _28: T73_Position;
    let mut _29: bool;
    let mut _30: u64;
    let mut _31: u64;
    let mut _32: T130_generated_5515cc7a453fbe40;
    let mut _33: T81_Run;
    let mut _34: *mut u8;
    let mut _35: usize;
    let mut _36: T73_Position;
    let mut _37: *mut u8;
    let mut _38: *mut u8;
    _8 = _0;
    _9 = f350_root();
    _7 = T152_generated_2ddfb47c19085556 { f0: rt::non_null_field(_8), f1: _9, f2: _2 };
    _4 = _7.f0;
    _5 = _7.f1;
    _6 = _7.f2;
    'b0: {
        'l1: loop {
            _13 = _4;
            _10 = f201_len(_13);
            _11 = f352_digit_of(_5, _1);
            _17 = _4.wrapping_add(const { rt::pick(12, 16) });
            _16 = f102_len(_17);
            _15 = _16 as u64;
            _14 = _15 <= _11;
            if _14 {
                _21 = _10 as u64;
                _20 = f354_min(_11, _21);
                _18 = rt::exact!(_20, u64, usize);
                _19 = f355_index_of(_5, _2, _10);
                _24 = _4;
                _23 = f356_new(_24, _18, _19);
                _22 = T130_generated_5515cc7a453fbe40 { f0: _23, f1: _6 };
                return _22;
            }
            _12 = rt::exact!(_11, u64, usize);
            _25 = f357_to_child(_5, _12);
            _5 = _25;
            _27 = _12 < _10;
            _28 = f358_last(_5);
            _26 = f359_select_unpredictable(_27, _28, _6);
            _6 = _26;
            _30 = _6.f0;
            _31 = _1.f0;
            _29 = _30 == _31;
            if _29 {
                _34 = _4;
                _35 = rt::Int::add(_12, 1usize);
                _33 = f356_new(_34, _12, _35);
                _36 = f360_after(_1);
                _32 = T130_generated_5515cc7a453fbe40 { f0: _33, f1: _36 };
                return _32;
            }
            _38 = _4.wrapping_add(const { rt::pick(12, 16) });
            _37 = f289_at_mut(_38, _12);
            _4 = _37;
        }
    }
    rt::unreachable()
}

/// `std::collections::btree_map::runs::impl-Run-a-K-V::is_empty<std::string::String, boy_core::anarchy::Player>`
/// `std::collections::btree_map::runs::impl-Run-a-K-V::is_empty<std::string::String, u64>`
#[inline(always)]
pub unsafe fn f262_is_empty(mut _0: T81_Run) -> bool {
    let mut _1: bool;
    let mut _2: usize;
    let mut _3: usize;
    let mut _4: T4_RefSlice;
    _2 = _0.f2;
    _4 = _0.f0;
    _3 = f97_len(_4);
    _1 = _2 >= _3;
    return _1;
}

/// `std::collections::btree_map::runs::impl-Run-a-K-V::empty<std::string::String, boy_core::anarchy::Player>`
#[inline(always)]
pub unsafe fn f263_empty() -> T81_Run {
    let mut _0: T81_Run;
    let mut _1: T4_RefSlice;
    let mut _2: T4_RefSlice;
    let mut _3: T4_RefSlice;
    let mut _4: T4_RefSlice;
    let mut _5: *mut u8;
    let mut _7: usize;
    _2 = f362_empty();
    _7 = _2.f1;
    _5 = _2.f0;
    _1 = T4_RefSlice { f0: rt::non_null_field(_5), f1: _7 };
    _4 = f363_empty();
    _7 = _4.f1;
    _5 = _4.f0;
    _3 = T4_RefSlice { f0: rt::non_null_field(_5), f1: _7 };
    _0 = T81_Run { f0: _1, f1: _3, f2: 0usize };
    return _0;
}

/// `alloc::alloc::checked_size<generated_5515cc7a453fbe40<std::string::String, boy_core::anarchy::Player>>`
pub unsafe fn f264_checked_size(mut _0: usize) -> usize {
    let mut _1: usize;
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: T140_generated_7f443bcd057b90f4;
    let mut _5: usize;
    _3 = f364_max_count();
    _2 = _0 > _3;
    if _2 {
        _4 = f307_out_of_memory();
        rt::unreachable();
    }
    _5 = size_of::<T60_generated_5515cc7a453fbe40>();
    _1 = rt::Int::mul(_0, _5);
    return _1;
}

/// `alloc::vec::impl-Vec-T::with_capacity<u8>`
#[inline]
pub unsafe fn f266_with_capacity(mut _0: usize) -> T8_Vec {
    let mut _1: T8_Vec;
    let mut _2: T9_Header;
    let mut _3: *mut u8;
    let mut _4: T10_Global;
    _3 = f365_allocate(_0);
    _2 = T9_Header { f0: rt::non_null_field(_3), f1: _0, f2: 0usize };
    _4 = T10_Global {  };
    _1 = T8_Vec { f0: _2, f1: _4 };
    return _1;
}

/// `alloc::vec::copying::impl-Vec-u8::extend_from_bytes`
#[inline]
pub unsafe fn f267_extend_from_bytes(mut _0: *mut u8, mut _1: T4_RefSlice) -> () {
    let mut _3: *mut u8;
    let mut _4: T4_RefSlice;
    let mut _5: usize;
    let mut _6: ();
    let mut _7: *mut u8;
    let mut _9: usize;
    _9 = _1.f1;
    _7 = _1.f0;
    _4 = T4_RefSlice { f0: rt::non_null_field(_7), f1: _9 };
    _5 = f97_len(_1);
    _3 = _0;
    _6 = f366_copy_in(_3, _4, _5);
    return ();
}

/// `std::collections::btree_map::raw::impl-Drop-for-RawMap-K-V::drop<std::string::String, boy_core::input::Change, impl std::string::String::impl-Drop, impl boy_core::input::Change::impl-Drop>`
#[inline]
pub unsafe fn f268_drop(mut _0: *mut u8) -> () {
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
                    _3 = f324_needs_drop();
                    if _3 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _4 = f324_needs_drop();
                if _4 {
                } else {
                    break 'b1;
                }
            }
            _7 = _1;
            _8 = f368_clear(_7);
            _1.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().write(0usize);
            break 'b0;
        }
    }
    _9 = _0;
    _13 = f369_drop(_9);
    return ();
}

/// `std::collections::btree_map::raw::impl-Drop-for-RawMap-K-V::drop<std::string::String, boy_core::anarchy::Player, impl std::string::String::impl-Drop, impl boy_core::anarchy::Player::impl-Drop>`
#[inline]
pub unsafe fn f269_drop(mut _0: *mut u8) -> () {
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
                    _3 = f324_needs_drop();
                    if _3 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _4 = f324_needs_drop();
                if _4 {
                } else {
                    break 'b1;
                }
            }
            _7 = _1;
            _8 = f371_clear(_7);
            _1.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().write(0usize);
            break 'b0;
        }
    }
    _9 = _0;
    _13 = f372_drop(_9);
    return ();
}

/// `std::collections::btree_map::raw::impl-Drop-for-RawMap-K-V::drop<std::string::String, u64, impl std::string::String::impl-Drop, impl core::ops::impl-Drop-for-T<u64>>`
#[inline]
pub unsafe fn f270_drop(mut _0: *mut u8) -> () {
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
                    _3 = f324_needs_drop();
                    if _3 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _4 = f373_needs_drop();
                if _4 {
                } else {
                    break 'b1;
                }
            }
            _7 = _1;
            _8 = f374_clear(_7);
            _1.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().write(0usize);
            break 'b0;
        }
    }
    _9 = _0;
    _13 = f375_drop(_9);
    return ();
}

/// `core::cmp::scalars::find_by_blocks<u8, impl core::cmp::scalars::impl-Searched-for-u8>`
#[inline]
pub unsafe fn f271_find_by_blocks(mut _0: T4_RefSlice, mut _1: *mut u8) -> T123_Option {
    let mut _2: T123_Option;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: T123_Option;
    let mut _6: bool;
    let mut _7: T4_RefSlice;
    let mut _8: *mut u8;
    let mut _10: usize;
    _4 = f97_len(_0);
    _3 = _4 < 16usize;
    if _3 {
        _5 = T123_Option::v0();
        return _5;
    }
    _10 = _0.f1;
    _8 = _0.f0;
    _7 = T4_RefSlice { f0: rt::non_null_field(_8), f1: _10 };
    _6 = f376_has(_7, _1);
    _2 = T123_Option::v1(_6);
    return _2;
}

/// `alloc::vec::impl-DerefSlice-for-Vec-T-A::deref<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f272_deref(mut _0: *mut u8) -> T4_RefSlice {
    let mut _1: T4_RefSlice;
    let mut _2: T4_RefSlice;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T4_RefSlice;
    let mut _6: T4_RefSlice;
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
    _6 = f377_from_raw_parts(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T4_RefSlice { f0: rt::non_null_field(_10), f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T4_RefSlice { f0: rt::non_null_field(_10), f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T4_RefSlice { f0: rt::non_null_field(_10), f1: _12 };
    return _1;
}

/// `core::num::impl-f64::to_bits`
#[inline]
pub unsafe fn f273_to_bits(mut _0: f64) -> u64 {
    let mut _1: u64;
    _1 = _0.to_bits();
    return _1;
}

/// `core::time::impl-Duration::from_secs`
#[inline]
pub unsafe fn f274_from_secs(mut _0: u64) -> T99_Duration {
    let mut _1: T99_Duration;
    _1 = T99_Duration { f0: _0, f1: 0u32 };
    return _1;
}

/// `core::time::seconds::of_fraction`
#[inline]
pub unsafe fn f275_of_fraction(mut _0: u64, mut _1: u64) -> T99_Duration {
    let mut _2: T99_Duration;
    let mut _3: u128;
    let mut _4: u64;
    let mut _5: u64;
    let mut _6: u32;
    let mut _7: u64;
    let mut _8: u128;
    let mut _9: u64;
    let mut _10: u64;
    let mut _11: T39_Tally;
    let mut _12: u64;
    let mut _13: u128;
    let mut _14: u64;
    let mut _15: u64;
    let mut _16: u64;
    let mut _17: bool;
    let mut _18: u64;
    let mut _19: u64;
    let mut _20: u64;
    let mut _21: bool;
    let mut _22: u64;
    _10 = rt::Int::sub(64u64, _1);
    _9 = rt::Int::shl(_0, _10 as u64);
    _8 = _9 as u128;
    _3 = rt::Int::mul(_8, 1000000000u128);
    _13 = rt::Int::shr(_3, 64i32 as u64);
    _12 = _13 as u64;
    _14 = _3 as u64;
    _11 = T39_Tally { f0: _12, f1: _14 };
    _4 = _11.f0;
    _5 = _11.f1;
    _19 = rt::Int::shl(1u64, 63i32 as u64);
    _20 = rt::Int::rem(_4, 2u64);
    _18 = rt::Int::sub(_19, _20);
    _17 = _5 > _18;
    _16 = _17 as u64;
    _15 = rt::Int::add(_4, _16);
    _6 = _15 as u32;
    _7 = rt::Int::shr(_0, _1 as u64);
    _21 = _6 < 1000000000u32;
    if _21 {
        _2 = T99_Duration { f0: _7, f1: _6 };
    } else {
        _22 = rt::Int::add(_7, 1u64);
        _2 = T99_Duration { f0: _22, f1: 0u32 };
    }
    return _2;
}

/// `core::time::impl-Duration::ZERO`
#[inline]
pub unsafe fn f276_ZERO() -> T99_Duration {
    let mut _0: T99_Duration;
    _0 = T99_Duration { f0: 0u64, f1: 0u32 };
    return _0;
}

/// `core::time::seconds::of_small_fraction`
pub unsafe fn f277_of_small_fraction(mut _0: u64, mut _1: u64) -> T99_Duration {
    let mut _2: T99_Duration;
    let mut _3: u128;
    let mut _4: u128;
    let mut _5: u128;
    let mut _6: u128;
    let mut _7: u128;
    let mut _8: u128;
    let mut _9: u128;
    let mut _10: bool;
    let mut _11: u128;
    let mut _12: u128;
    let mut _13: u128;
    let mut _14: u64;
    let mut _15: u32;
    _7 = _0 as u128;
    _3 = rt::Int::mul(_7, 1000000000u128);
    _4 = rt::Int::shr(_3, _1 as u64);
    _8 = rt::Int::shl(_4, _1 as u64);
    _5 = rt::Int::sub(_3, _8);
    _12 = rt::Int::rem(_4, 2u128);
    _11 = rt::Int::add(_5, _12);
    _14 = rt::Int::sub(_1, 1u64);
    _13 = rt::Int::shl(1u128, _14 as u64);
    _10 = _11 > _13;
    _9 = _10 as u128;
    _6 = rt::Int::add(_4, _9);
    _15 = _6 as u32;
    _2 = T99_Duration { f0: 0u64, f1: _15 };
    return _2;
}

/// `core::ops::impl-Drop-for-T::drops_nothing<u8>`
/// `core::slot::impl-Drop-for-Slot-T::drops_nothing<generated_5515cc7a453fbe40<std::string::String, f64>>`
/// `core::ops::impl-Drop-for-T::drops_nothing<f64>`
/// `core::slot::impl-Drop-for-Slot-T::drops_nothing<std::string::String>`
/// `core::ops::impl-Drop-for-T::drops_nothing<u64>`
/// `core::slot::impl-Drop-for-Slot-T::drops_nothing<boy_core::input::Change>`
/// `core::slot::impl-Drop-for-Slot-T::drops_nothing<u64>`
/// `core::slot::impl-Drop-for-Slot-T::drops_nothing<boy_core::anarchy::Player>`
#[inline]
pub unsafe fn f278_drops_nothing() -> bool {
    let mut _0: bool;
    _0 = true;
    return _0;
}

/// `alloc::vec::slot<u8>`
#[inline]
pub unsafe fn f279_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<u8>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _2 = _3.with_addr(_4);
    return _2;
}

/// `alloc::alloc::impl-Allocator-for-Global::deallocate`
#[inline]
pub unsafe fn f281_deallocate(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> () {
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: ();
    _5 = S8_LEDGER.get();
    _4 = _5;
    _6 = f378_give_back(_1, _2, _3);
    return ();
}

/// `core::ops::impl-Drop-for-A-B::drops_nothing<std::string::String, f64, impl std::string::String::impl-Drop, impl core::ops::impl-Drop-for-T<f64>>`
#[inline]
pub unsafe fn f282_drops_nothing() -> bool {
    let mut _0: bool;
    let mut _1: bool;
    let mut _2: bool;
    'b0: {
        'b1: {
            _1 = f379_drops_nothing();
            if _1 {
            } else {
                break 'b1;
            }
            _2 = f278_drops_nothing();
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

/// `alloc::vec::slot<core::slot::Slot<generated_5515cc7a453fbe40<std::string::String, f64>>>`
#[inline]
pub unsafe fn f284_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T97_Slot>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _2 = _3.with_addr(_4);
    return _2;
}

/// `std::collections::btree_map::leaves::end_index<std::string::String, boy_core::input::Change>`
/// `std::collections::btree_map::leaves::end_index<std::string::String, boy_core::anarchy::Player>`
/// `std::collections::btree_map::leaves::end_index<std::string::String, u64>`
#[inline(always)]
pub unsafe fn f288_end_index(mut _0: *mut u8, mut _1: bool) -> usize {
    let mut _2: usize;
    if _1 {
        _2 = 0usize;
    } else {
        _2 = f201_len(_0);
    }
    return _2;
}

/// `alloc::vec::at_mut<std::collections::btree_map::node::Node<std::string::String, boy_core::input::Change>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::at<std::collections::btree_map::node::Node<std::string::String, boy_core::anarchy::Player>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::at<std::collections::btree_map::node::Node<std::string::String, u64>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::at_mut<std::collections::btree_map::node::Node<std::string::String, boy_core::anarchy::Player>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::at_mut<std::collections::btree_map::node::Node<std::string::String, u64>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::at<std::collections::btree_map::node::Node<std::string::String, boy_core::input::Change>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f289_at_mut(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    _4 = _0;
    _3 = _4;
    _6 = rt::non_null(_3.cast::<*mut u8>().read());
    _5 = f381_slot(_6, _1);
    _2 = _5;
    return _2;
}

/// `std::collections::btree_map::editing::impl-Node-K-V-3::pop_first<std::string::String, boy_core::input::Change, impl std::string::String::impl-Drop, impl boy_core::input::Change::impl-Drop>`
pub unsafe fn f290_pop_first(mut _0: *mut u8) -> T17_Option {
    let mut _1: T17_Option;
    let mut _2: T17_Option;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: T17_Option;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: ();
    _5 = _0.wrapping_add(const { rt::pick(12, 16) });
    _4 = f102_len(_5);
    _3 = _4 == 0usize;
    if _3 {
        _7 = _0;
        _6 = f204_pop_first(_7);
        return _6;
    }
    _9 = _0.wrapping_add(const { rt::pick(12, 16) });
    _8 = f289_at_mut(_9, 0usize);
    _10 = _8;
    _2 = f290_pop_first(_10);
    _11 = _0;
    _12 = f382_mend(_11, 0usize);
    _1 = _2;
    return _1;
}

/// `std::collections::btree_map::raw::lose_one<std::string::String, boy_core::input::Change, impl std::string::String::impl-Drop, impl boy_core::input::Change::impl-Drop>`
#[inline]
pub unsafe fn f291_lose_one(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _2: bool;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    _3 = _0;
    _2 = f383_shrink(_3);
    _5 = _1.cast::<usize>().read();
    _4 = f203_one_fewer(_5);
    _1.cast::<usize>().write(_4);
    return ();
}

/// `std::collections::btree_map::block::impl-Block-K-V::slots_mut_by<std::string::String, boy_core::input::Change>`
#[inline(always)]
pub unsafe fn f292_slots_mut_by(mut _0: *mut u8, mut _1: usize, mut _2: usize, mut _3: usize) -> T96_generated_5515cc7a453fbe40 {
    let mut _4: T96_generated_5515cc7a453fbe40;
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
    let mut _25: T4_RefSlice;
    let mut _26: T4_RefSlice;
    let mut _27: *mut u8;
    let mut _28: T4_RefSlice;
    let mut _29: T4_RefSlice;
    let mut _30: *mut u8;
    let mut _31: *mut u8;
    let mut _33: usize;
    _11 = size_of::<[T126_Slot; 0]>();
    _12 = size_of::<[T132_Slot; 0]>();
    _13 = rt::non_null(_0.cast::<*mut u8>().read());
    _5 = _13;
    _14 = align_of::<T12_String>();
    _15 = align_of::<T19_Change>();
    _6 = f384_alignment(_14, _15);
    _17 = _5.addr();
    _16 = f385_usable(_17, _2, _6);
    _7 = _5.with_addr(_16);
    _18 = size_of::<T12_String>();
    _19 = size_of::<T19_Change>();
    _20 = align_of::<T19_Change>();
    _8 = f386_distance_by(_3, _1, _2, _18, _19, _20);
    _21 = _7;
    _24 = _7;
    _23 = _24.addr();
    _22 = rt::Int::add(_23, _8);
    _9 = _21.with_addr(_22);
    _10 = rt::Int::sub(_2, _1);
    _27 = _7;
    _26 = f322_from_raw_parts_mut(_27, _10);
    _33 = _26.f1;
    _31 = _26.f0;
    _25 = T4_RefSlice { f0: rt::non_null_field(_31), f1: _33 };
    _30 = _9;
    _29 = f387_from_raw_parts_mut(_30, _10);
    _33 = _29.f1;
    _31 = _29.f0;
    _28 = T4_RefSlice { f0: rt::non_null_field(_31), f1: _33 };
    _4 = T96_generated_5515cc7a453fbe40 { f0: _25, f1: _28 };
    return _4;
}

/// `core::slot::impl-Slot-T-2::take<boy_core::input::Change>`
#[inline]
pub unsafe fn f293_take(mut _0: *mut u8) -> T19_Change {
    let mut _1: T19_Change;
    let mut _2: *mut u8;
    _2 = _0;
    _1 = _2.cast::<T19_Change>().read();
    return _1;
}

/// `std::collections::btree_map::block::impl-Block-K-V::move_start<std::string::String, boy_core::input::Change>`
/// `std::collections::btree_map::block::impl-Block-K-V::move_start<std::string::String, boy_core::anarchy::Player>`
/// `std::collections::btree_map::block::impl-Block-K-V::move_start<std::string::String, u64>`
#[inline(always)]
pub unsafe fn f294_move_start(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> () {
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
    _4 = size_of::<T12_String>();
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

/// `std::collections::btree_map::block::impl-Block-K-V::shortcut<std::string::String, boy_core::input::Change>`
#[inline(always)]
pub unsafe fn f295_shortcut(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> usize {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    _4 = size_of::<T12_String>();
    _5 = size_of::<T19_Change>();
    _6 = align_of::<T19_Change>();
    _3 = f388_shortcut(_1, _2, _4, _5, _6);
    return _3;
}

/// `std::collections::focus::find_in<std::collections::btree_map::sorted::Sorted<std::string::String, boy_core::input::Change, impl std::string::impl-Ord-for-String>, std::string::String, boy_core::input::Change, std::collections::btree_map::entry::impl-Sorted-K-V::entry::closure-1<std::string::String, boy_core::input::Change, impl std::string::impl-Ord-for-String, impl std::string::String::impl-Drop, non_null, non_null>, impl std::collections::btree_map::entry::impl-Sorted-K-V::entry::closure-1::FnOnce<std::string::String, boy_core::input::Change, impl std::string::impl-Ord-for-String, impl std::string::String::impl-Drop>>`
#[inline(always)]
pub unsafe fn f297_find_in(mut _0: *mut u8, mut _1: T93_generated_5515cc7a453fbe40) -> T137_Result {
    let mut _2: T137_Result;
    let mut _3: T139_Option;
    let mut _4: T93_generated_5515cc7a453fbe40;
    let mut _5: *mut u8;
    let mut _6: T30_Block;
    _4 = _1;
    _5 = _0;
    _6 = T30_Block { f0: rt::non_null_field(_5) };
    _3 = f391_call_once(_4, _6);
    _2 = f392_ok_or(_3, ());
    return _2;
}

/// `std::collections::btree_map::leaves::leaf_at<std::string::String, boy_core::input::Change>`
/// `std::collections::btree_map::leaves::leaf_at<std::string::String, u64>`
#[inline(always)]
pub unsafe fn f298_leaf_at(mut _0: *mut u8, mut _1: T73_Position) -> T4_RefSlice {
    let mut _3: *mut u8;
    let mut _4: T73_Position;
    let mut _5: usize;
    let mut _6: T73_Position;
    let mut _7: usize;
    let mut _8: T155_generated_5515cc7a453fbe40;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _11: bool;
    let mut _12: usize;
    let mut _13: *mut u8;
    let mut _14: T4_RefSlice;
    let mut _15: *mut u8;
    let mut _16: *mut u8;
    let mut _17: *mut u8;
    let mut _18: T73_Position;
    _3 = _0;
    _4 = _1;
    'b0: {
        'l1: loop {
            _8 = f393_split(_4);
            _5 = _8.f0;
            _6 = _8.f1;
            _10 = _3;
            _9 = f201_len(_10);
            _7 = f394_min(_5, _9);
            _13 = _3.wrapping_add(const { rt::pick(12, 16) });
            _12 = f102_len(_13);
            _11 = _12 == 0usize;
            if _11 {
                _15 = _3;
                _14 = T4_RefSlice { f0: rt::non_null_field(_15), f1: _7 };
                return _14;
            }
            _17 = _3.wrapping_add(const { rt::pick(12, 16) });
            _16 = f289_at_mut(_17, _7);
            _3 = _16;
            _18 = _6;
            _4 = _18;
        }
    }
    rt::unreachable()
}

/// `std::collections::btree_map::by_position::impl-RawMap-K-V::insert_at<std::string::String, boy_core::input::Change>`
#[inline(never)]
pub unsafe fn f299_insert_at(mut _0: *mut u8, mut _1: T73_Position, mut _2: T18_generated_5515cc7a453fbe40) -> T73_Position {
    let mut _3: T73_Position;
    let mut _4: T73_Position;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _9: bool;
    let mut _10: bool;
    let mut _11: *mut u8;
    let mut _12: T73_Position;
    let mut _13: *mut u8;
    let mut _14: ();
    _7 = _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().read();
    _6 = f303_one_more(_7);
    _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().write(_6);
    _8 = _0;
    _4 = f395_insert_at(_8, _1, _2);
    _11 = _0;
    _10 = f396_is_too_full(_11);
    _9 = !_10;
    if _9 {
        _12 = _4;
        return _12;
    }
    _5 = f397_cut_for(_4);
    _13 = _0;
    _14 = f398_grow(_13, _5);
    _3 = f399_after_split(0usize, _5, _4);
    return _3;
}

/// `std::collections::btree_map::by_position::impl-RawMap-K-V::hold_at<std::string::String, boy_core::input::Change>`
#[inline]
pub unsafe fn f300_hold_at(mut _0: *mut u8, mut _1: T73_Position) -> T139_Option {
    let mut _2: T139_Option;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = f400_hold_at(_3, _1);
    return _2;
}

/// `core::option::unchecked::impl-Option-T::unwrap_unchecked<generated_5515cc7a453fbe40<std::collections::focus::Unshared<std::string::String>, non_null>>`
#[inline]
pub unsafe fn f301_unwrap_unchecked(mut _0: T139_Option) -> T135_generated_5515cc7a453fbe40 {
    let mut _1: T135_generated_5515cc7a453fbe40;
    let mut _2: T135_generated_5515cc7a453fbe40;
    let mut _3: T140_generated_7f443bcd057b90f4;
    let mut _7: u32;
    _7 = rt::Enum::variant_of(&_0);
    match _7 as u32 {
        1 => {
            _2 = rt::field::<_, T135_generated_5515cc7a453fbe40>(&_0, 1, 0);
            _1 = _2;
        }
        0 => {
            _3 = f401_unreachable_unchecked();
            rt::unreachable();
        }
        _ => {
            rt::unreachable();
        }
    }
    return _1;
}

/// `std::collections::btree_map::raw::one_more`
#[inline]
pub unsafe fn f303_one_more(mut _0: usize) -> usize {
    let mut _1: usize;
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: T140_generated_7f443bcd057b90f4;
    _3 = !0usize;
    _2 = _0 == _3;
    if _2 {
        _4 = f307_out_of_memory();
        rt::unreachable();
    }
    _1 = rt::Int::add(_0, 1usize);
    return _1;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::insert<std::string::String, boy_core::input::Change>`
#[inline(always)]
pub unsafe fn f304_insert(mut _0: *mut u8, mut _1: usize, mut _2: T12_String, mut _3: T19_Change) -> () {
    let mut _4: usize;
    let mut _5: T4_RefSlice;
    let mut _6: T4_RefSlice;
    let mut _7: u16;
    let mut _8: bool;
    let mut _9: bool;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: T140_generated_7f443bcd057b90f4;
    let mut _15: T96_generated_5515cc7a453fbe40;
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
    _9 = f402_try_open(_10, _11, _12, _13, _4, _1);
    _8 = !_9;
    if _8 {
        _14 = f307_out_of_memory();
        rt::unreachable();
    }
    _21 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _18 = _21 as usize;
    _22 = _0.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _19 = _22 as usize;
    _23 = _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _20 = _23 as usize;
    _17 = _0;
    _15 = f292_slots_mut_by(_17, _18, _19, _20);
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
    _38 = _32.cast::<T126_Slot>().wrapping_add(_26).cast::<u8>();
    _27 = _38;
    _28 = f403_put(_27, _2);
    _29 = _1;
    _34 = _6.f1;
    _32 = _6.f0;
    _34 = rt::Int::sub(_34, _29);
    _34 = rt::Int::sub(_34, 1usize);
    _38 = _32.cast::<T132_Slot>().wrapping_add(_29).cast::<u8>();
    _30 = _38;
    _31 = f404_put(_30, _3);
    return ();
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::at_mut<std::string::String, boy_core::input::Change>`
#[inline(always)]
pub unsafe fn f305_at_mut(mut _0: *mut u8, mut _1: usize) -> T93_generated_5515cc7a453fbe40 {
    let mut _2: T93_generated_5515cc7a453fbe40;
    let mut _3: T4_RefSlice;
    let mut _4: T4_RefSlice;
    let mut _5: T4_RefSlice;
    let mut _6: T96_generated_5515cc7a453fbe40;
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
    _6 = f292_slots_mut_by(_8, _9, _10, _11);
    _3 = _6.f0;
    _4 = _6.f1;
    _23 = _3.f1;
    _21 = _3.f0;
    _5 = T4_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
    _17 = _1;
    _23 = _5.f1;
    _21 = _5.f0;
    _23 = rt::Int::sub(_23, _17);
    _23 = rt::Int::sub(_23, 1usize);
    _27 = _21.cast::<T126_Slot>().wrapping_add(_17).cast::<u8>();
    _16 = _27;
    _15 = f405_get(_16);
    _19 = _1;
    _23 = _4.f1;
    _21 = _4.f0;
    _23 = rt::Int::sub(_23, _19);
    _23 = rt::Int::sub(_23, 1usize);
    _27 = _21.cast::<T132_Slot>().wrapping_add(_19).cast::<u8>();
    _20 = _27;
    _18 = f405_get(_20);
    _2 = T93_generated_5515cc7a453fbe40 { f0: rt::non_null_field(_15), f1: rt::non_null_field(_18) };
    return _2;
}

/// `alloc::alloc::max_count<boy_core::status::Component>`
#[inline]
pub unsafe fn f306_max_count() -> usize {
    let mut _0: usize;
    let mut _1: usize;
    let mut _2: usize;
    let mut _3: usize;
    let mut _4: bool;
    _3 = !0usize;
    _1 = rt::Int::shr(_3, 1i32 as u64);
    _2 = size_of::<T63_Component>();
    _4 = _2 == 0usize;
    if _4 {
        _0 = _1;
    } else {
        _0 = rt::Int::div(_1, _2);
    }
    return _0;
}

/// `alloc::alloc::out_of_memory`
#[inline(never)]
pub unsafe fn f307_out_of_memory() -> T140_generated_7f443bcd057b90f4 {
    rt::abort();
}

/// `alloc::alloc::LEDGER`
pub static S8_LEDGER: rt::Static<T122_generated_f8fa5e1c5000811a> = rt::Static::new(unsafe { T122_generated_f8fa5e1c5000811a { f0: 0u8 } });

/// `alloc::alloc::take`
#[inline]
pub unsafe fn f308_take(mut _0: usize, mut _1: usize) -> T141_Result {
    let mut _2: T141_Result;
    let mut _3: bool;
    let mut _4: T141_Result;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    _3 = _0 == 0usize;
    if _3 {
        _6 = core::ptr::without_provenance_mut::<u8>(0usize);
        _5 = _6.with_addr(_1);
        _4 = T141_Result::v0(_5);
        return _4;
    }
    _2 = f407_extern_allocate(_0, _1);
    return _2;
}

/// `alloc::vec::buffer::resize<alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline(never)]
pub unsafe fn f310_resize(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize, mut _4: usize, mut _5: usize) -> T141_Result {
    let mut _6: T141_Result;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: bool;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: bool;
    let mut _13: T141_Result;
    let mut _14: T10_Global;
    let mut _15: bool;
    let mut _16: bool;
    let mut _17: usize;
    let mut _18: T141_Result;
    let mut _19: T10_Global;
    let mut _20: bool;
    let mut _21: T141_Result;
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
            _13 = T141_Result::v1(_14);
            return _13;
        }
        _15 = _4 != 0usize;
        if _15 {
            _17 = rt::Int::div(_10, _4);
            _16 = _3 > _17;
            if _16 {
                _19 = T10_Global {  };
                _18 = T141_Result::v1(_19);
                return _18;
            }
        }
    }
    _20 = _2 == 0usize;
    if _20 {
        _22 = rt::Int::mul(_3, _4);
        _21 = f408_allocate(_0, _22, _5);
        return _21;
    }
    _23 = rt::Int::mul(_2, _4);
    _24 = rt::Int::mul(_3, _4);
    _6 = f409_reallocate(_0, _1, _23, _24, _5);
    return _6;
}

/// `std::collections::btree_map::row::impl-Row-K-V::new<std::string::String, boy_core::anarchy::Player>`
/// `std::collections::btree_map::row::impl-Row-K-V::new<std::string::String, u64>`
/// `std::collections::btree_map::row::impl-Row-K-V::new<std::string::String, boy_core::input::Change>`
#[inline]
pub unsafe fn f311_new() -> T29_Row {
    let mut _0: T29_Row;
    let mut _1: T30_Block;
    _1 = f331_empty();
    _0 = T29_Row { f0: _1, f1: 0u16, f2: 0u16, f3: 0u16, f4: 0u16 };
    return _0;
}

#[cfg(target_pointer_width = "32")]
pub use self::f143_new as f312_new;
#[cfg(target_pointer_width = "64")]
/// `alloc::vec::impl-Vec-T::new<std::collections::btree_map::node::Node<std::string::String, boy_core::anarchy::Player>>`
/// `alloc::vec::impl-Vec-T::new<std::collections::btree_map::node::Node<std::string::String, u64>>`
/// `alloc::vec::impl-Vec-T::new<std::collections::btree_map::node::Node<std::string::String, boy_core::input::Change>>`
#[inline]
pub unsafe fn f312_new() -> T8_Vec {
    let mut _0: T8_Vec;
    let mut _1: usize;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T9_Header;
    let mut _6: T10_Global;
    _1 = f411_dangling_address();
    _4 = core::ptr::without_provenance_mut::<u8>(0usize);
    _3 = _4.with_addr(_1);
    _2 = _3;
    _5 = T9_Header { f0: rt::non_null_field(_2), f1: 0usize, f2: 0usize };
    _6 = T10_Global {  };
    _0 = T8_Vec { f0: _5, f1: _6 };
    return _0;
}

/// `std::collections::btree_map::lending::impl-EntriesMut-a-K-V::new<std::string::String, boy_core::anarchy::Player>`
#[inline(always)]
pub unsafe fn f315_new(mut _0: *mut u8) -> T79_EntriesMut {
    let mut _1: T79_EntriesMut;
    let mut _2: T80_Entries;
    let mut _3: *mut u8;
    let mut _4: T10_Global;
    _3 = _0;
    _2 = f259_new(_3);
    _4 = T10_Global {  };
    _1 = T79_EntriesMut { f0: _2, f1: _4 };
    return _1;
}

/// `std::collections::btree_map::ranges::impl-Entries-a-K-V::new<std::string::String, u64>`
#[inline(always)]
pub unsafe fn f316_new(mut _0: *mut u8) -> T80_Entries {
    let mut _1: T80_Entries;
    let mut _2: T81_Run;
    let mut _3: T73_Position;
    let mut _4: T130_generated_5515cc7a453fbe40;
    let mut _5: T81_Run;
    let mut _6: T73_Position;
    let mut _7: T73_Position;
    let mut _8: T81_Run;
    _4 = f414_end_run(_0, true);
    _2 = _4.f0;
    _3 = _4.f1;
    _5 = _2;
    _6 = _3;
    _7 = f347_last();
    _8 = f320_empty();
    _1 = f348_of_parts(_5, _0, _6, _7, _8);
    return _1;
}

/// `std::collections::btree_map::runs::impl-Run-a-K-V::next<std::string::String, u64>`
#[inline(always)]
pub unsafe fn f317_next(mut _0: *mut u8) -> T92_Option {
    let mut _1: T92_Option;
    let mut _2: usize;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: T4_RefSlice;
    let mut _6: T92_Option;
    let mut _7: usize;
    let mut _8: T93_generated_5515cc7a453fbe40;
    let mut _9: *mut u8;
    let mut _10: usize;
    let mut _11: *mut u8;
    let mut _12: usize;
    let mut _13: *mut u8;
    let mut _15: usize;
    let mut _19: *mut u8;
    _2 = _0.wrapping_add(const { rt::pick(16, 32) }).cast::<usize>().read();
    _5 = _0.cast::<T4_RefSlice>().read();
    _4 = f97_len(_5);
    _3 = _2 >= _4;
    if _3 {
        _6 = T92_Option::v0();
        return _6;
    }
    _7 = rt::Int::add(_2, 1usize);
    _0.wrapping_add(const { rt::pick(16, 32) }).cast::<usize>().write(_7);
    _10 = _2;
    _15 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
    _13 = rt::non_null(_0.cast::<*mut u8>().read());
    _15 = rt::Int::sub(_15, _10);
    _15 = rt::Int::sub(_15, 1usize);
    _19 = _13.cast::<T12_String>().wrapping_add(_10).cast::<u8>();
    _9 = _19;
    _12 = _2;
    _15 = _0.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
    _13 = rt::non_null(_0.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
    _15 = rt::Int::sub(_15, _12);
    _15 = rt::Int::sub(_15, 1usize);
    _19 = _13.cast::<u64>().wrapping_add(_12).cast::<u8>();
    _11 = _19;
    _8 = T93_generated_5515cc7a453fbe40 { f0: rt::non_null_field(_9), f1: rt::non_null_field(_11) };
    _1 = T92_Option::v1(_8);
    return _1;
}

/// `std::collections::btree_map::ranges::impl-RawMap-K-V::first_run<std::string::String, u64>`
#[inline(never)]
pub unsafe fn f318_first_run(mut _0: *mut u8, mut _1: T73_Position, mut _2: T73_Position) -> T130_generated_5515cc7a453fbe40 {
    let mut _4: *mut u8;
    let mut _5: T99_Duration;
    let mut _6: T73_Position;
    let mut _7: T152_generated_2ddfb47c19085556;
    let mut _8: *mut u8;
    let mut _9: T99_Duration;
    let mut _10: usize;
    let mut _11: u64;
    let mut _12: usize;
    let mut _13: *mut u8;
    let mut _14: bool;
    let mut _15: u64;
    let mut _16: usize;
    let mut _17: *mut u8;
    let mut _18: usize;
    let mut _19: usize;
    let mut _20: u64;
    let mut _21: u64;
    let mut _22: T130_generated_5515cc7a453fbe40;
    let mut _23: T81_Run;
    let mut _24: *mut u8;
    let mut _25: T99_Duration;
    let mut _26: T73_Position;
    let mut _27: bool;
    let mut _28: T73_Position;
    let mut _29: bool;
    let mut _30: u64;
    let mut _31: u64;
    let mut _32: T130_generated_5515cc7a453fbe40;
    let mut _33: T81_Run;
    let mut _34: *mut u8;
    let mut _35: usize;
    let mut _36: T73_Position;
    let mut _37: *mut u8;
    let mut _38: *mut u8;
    _8 = _0;
    _9 = f350_root();
    _7 = T152_generated_2ddfb47c19085556 { f0: rt::non_null_field(_8), f1: _9, f2: _2 };
    _4 = _7.f0;
    _5 = _7.f1;
    _6 = _7.f2;
    'b0: {
        'l1: loop {
            _13 = _4;
            _10 = f201_len(_13);
            _11 = f352_digit_of(_5, _1);
            _17 = _4.wrapping_add(const { rt::pick(12, 16) });
            _16 = f102_len(_17);
            _15 = _16 as u64;
            _14 = _15 <= _11;
            if _14 {
                _21 = _10 as u64;
                _20 = f354_min(_11, _21);
                _18 = rt::exact!(_20, u64, usize);
                _19 = f355_index_of(_5, _2, _10);
                _24 = _4;
                _23 = f418_new(_24, _18, _19);
                _22 = T130_generated_5515cc7a453fbe40 { f0: _23, f1: _6 };
                return _22;
            }
            _12 = rt::exact!(_11, u64, usize);
            _25 = f357_to_child(_5, _12);
            _5 = _25;
            _27 = _12 < _10;
            _28 = f358_last(_5);
            _26 = f359_select_unpredictable(_27, _28, _6);
            _6 = _26;
            _30 = _6.f0;
            _31 = _1.f0;
            _29 = _30 == _31;
            if _29 {
                _34 = _4;
                _35 = rt::Int::add(_12, 1usize);
                _33 = f418_new(_34, _12, _35);
                _36 = f360_after(_1);
                _32 = T130_generated_5515cc7a453fbe40 { f0: _33, f1: _36 };
                return _32;
            }
            _38 = _4.wrapping_add(const { rt::pick(12, 16) });
            _37 = f289_at_mut(_38, _12);
            _4 = _37;
        }
    }
    rt::unreachable()
}

/// `std::collections::btree_map::runs::impl-Run-a-K-V::empty<std::string::String, u64>`
#[inline(always)]
pub unsafe fn f320_empty() -> T81_Run {
    let mut _0: T81_Run;
    let mut _1: T4_RefSlice;
    let mut _2: T4_RefSlice;
    let mut _3: T4_RefSlice;
    let mut _4: T4_RefSlice;
    let mut _5: *mut u8;
    let mut _7: usize;
    _2 = f362_empty();
    _7 = _2.f1;
    _5 = _2.f0;
    _1 = T4_RefSlice { f0: rt::non_null_field(_5), f1: _7 };
    _4 = f420_empty();
    _7 = _4.f1;
    _5 = _4.f0;
    _3 = T4_RefSlice { f0: rt::non_null_field(_5), f1: _7 };
    _0 = T81_Run { f0: _1, f1: _3, f2: 0usize };
    return _0;
}

/// `alloc::vec::slots::impl-Vec-T-A::into_slots<std::string::String, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f321_into_slots(mut _0: T8_Vec) -> T8_Vec {
    let mut _1: *mut u8;
    let mut _2: T8_Vec;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: T10_Global;
    let mut _7: T9_Header;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: ();
    let mut _11: T8_Vec;
    let mut _12: usize;
    let mut _13: T9_Header;
    let mut _14: *mut u8;
    {
        let mut storage = core::mem::MaybeUninit::<T8_Vec>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T8_Vec>().write(_0);
        _8 = _1;
        _7 = _8.cast::<T9_Header>().read();
        _3 = _7.f0;
        _4 = _7.f1;
        _5 = _7.f2;
        _9 = _1.wrapping_add(const { rt::pick(12, 24) });
        _6 = _9.cast::<T10_Global>().read();
        _11 = _1.cast::<T8_Vec>().read();
        _10 = ();
        _12 = size_of::<T126_Slot>();
        _14 = _3;
        _13 = T9_Header { f0: rt::non_null_field(_14), f1: _4, f2: _5 };
        _2 = T8_Vec { f0: _13, f1: _6 };
        return _2;
    }
    rt::unreachable()
}

/// `core::slice::from_raw_parts_mut<core::slot::Slot<std::string::String>>`
#[inline]
pub unsafe fn f322_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T4_RefSlice {
    let mut _2: T4_RefSlice;
    let mut _3: T4_RefSlice;
    let mut _4: usize;
    let mut _5: T4_RefSlice;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _9: usize;
    _4 = size_of::<[T126_Slot; 0]>();
    _6 = _0;
    _5 = T4_RefSlice { f0: rt::non_null_field(_6), f1: _1 };
    _9 = _5.f1;
    _7 = _5.f0;
    _3 = T4_RefSlice { f0: rt::non_null_field(_7), f1: _9 };
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T4_RefSlice { f0: rt::non_null_field(_7), f1: _9 };
    return _2;
}

/// `std::collections::btree_map::methods::impl-RawMap-K-V-3::remove_entry<std::string::String, u64, impl std::string::impl-Ord-for-String, impl std::string::String::impl-Drop, impl core::ops::impl-Drop-for-T<u64>, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<std::string::String, impl std::string::impl-Ord-for-String>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<std::string::String, impl std::string::impl-Ord-for-String>>`
pub unsafe fn f323_remove_entry(mut _0: *mut u8, mut _1: *mut u8) -> T146_Option {
    let mut _2: T146_Option;
    let mut _4: *mut u8;
    let mut _5: T30_Block;
    _5 = T30_Block { f0: rt::non_null_field(_1) };
    _4 = _0;
    _2 = f421_remove_by(_4, _5);
    return _2;
}

/// `core::mem::needs_drop<std::string::String, impl std::string::String::impl-Drop>`
/// `core::mem::needs_drop<boy_core::input::Change, impl boy_core::input::Change::impl-Drop>`
/// `core::mem::needs_drop<boy_core::anarchy::Player, impl boy_core::anarchy::Player::impl-Drop>`
#[inline]
pub unsafe fn f324_needs_drop() -> bool {
    let mut _0: bool;
    let mut _1: bool;
    _1 = f379_drops_nothing();
    _0 = !_1;
    return _0;
}

/// `core::slot::impl-Slot-T-2::clear<std::string::String, impl std::string::String::impl-Drop>`
#[inline]
pub unsafe fn f325_clear(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: ();
    let mut _3: *mut u8;
    _1 = _0;
    _3 = _1;
    _2 = f49_drop(_3);
    return ();
}

/// `alloc::vec::impl-Vec-T-A-2::truncate<core::slot::Slot<std::string::String>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::slot::impl-Drop-for-Slot-T<std::string::String>>`
pub unsafe fn f326_truncate(mut _0: *mut u8, mut _1: usize) -> () {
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
    _3 = f278_drops_nothing();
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
                _12 = f423_slot(_5, _6);
                _14 = _12;
                _13 = f88_drop(_14);
                _6 = rt::Int::add(_6, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::buffer::deallocate_in<core::slot::Slot<std::string::String>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f327_deallocate_in(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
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
    _5 = size_of::<T126_Slot>();
    _3 = rt::Int::mul(_2, _5);
    _6 = _1;
    _7 = align_of::<T126_Slot>();
    _8 = f281_deallocate(_0, _6, _3, _7);
    return ();
}

/// `std::collections::btree_map::raw::impl-RawMap-K-V::into_root<std::string::String, boy_core::input::Change>`
#[inline]
pub unsafe fn f328_into_root(mut _0: T27_RawMap) -> T28_Node {
    let mut _1: *mut u8;
    let mut _2: T28_Node;
    let mut _3: T28_Node;
    let mut _4: *mut u8;
    let mut _5: T28_Node;
    let mut _6: ();
    let mut _7: T27_RawMap;
    {
        let mut storage = core::mem::MaybeUninit::<T27_RawMap>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T27_RawMap>().write(_0);
        _4 = _1;
        _5 = f219_new();
        _3 = f425_replace(_4, _5);
        _1.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().write(0usize);
        _7 = _1.cast::<T27_RawMap>().read();
        _6 = f426_forget_linear(_7);
        _2 = _3;
        return _2;
    }
    rt::unreachable()
}

/// `std::collections::btree_map::walks::impl-IntoEntries-K-V::new<std::string::String, boy_core::input::Change>`
#[inline]
pub unsafe fn f329_new(mut _0: T28_Node, mut _1: usize) -> T87_IntoEntries {
    let mut _2: *mut u8;
    let mut _3: T87_IntoEntries;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: T29_Row;
    let mut _8: T8_Vec;
    let mut _9: ();
    let mut _10: T87_IntoEntries;
    let mut _11: T88_Taking;
    let mut _12: T89_Option;
    let mut _13: T88_Taking;
    let mut _14: T88_Taking;
    let mut _15: T89_Option;
    let mut _16: T90_Box;
    let mut _17: T159_Remains;
    let mut _18: T88_Taking;
    let mut _19: T28_Node;
    {
        let mut storage = core::mem::MaybeUninit::<T28_Node>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _2.cast::<T28_Node>().write(_0);
        _6 = _2.wrapping_add(const { rt::pick(12, 16) });
        _5 = f102_len(_6);
        _4 = _5 == 0usize;
        if _4 {
            _7 = _2.cast::<T29_Row>().read();
            _8 = _2.wrapping_add(const { rt::pick(12, 16) }).cast::<T8_Vec>().read();
            _9 = f427_destroy_empty(_8);
            _11 = f334_new(_7);
            _12 = T89_Option::v0();
            _13 = f428_empty();
            _10 = T87_IntoEntries { f0: _11, f1: _12, f2: _13, f3: _1 };
            return _10;
        }
        _14 = f428_empty();
        _19 = _2.cast::<T28_Node>().read();
        _17 = T159_Remains { f0: _19 };
        _16 = f429_new(_17);
        _15 = T89_Option::v1(_16);
        _18 = f428_empty();
        _3 = T87_IntoEntries { f0: _14, f1: _15, f2: _18, f3: _1 };
        return _3;
    }
    rt::unreachable()
}

/// `std::collections::btree_map::block::impl-Block-K-V::slots_mut<std::string::String, boy_core::input::Change>`
#[inline(always)]
pub unsafe fn f330_slots_mut(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> T96_generated_5515cc7a453fbe40 {
    let mut _3: T96_generated_5515cc7a453fbe40;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    _5 = _0;
    _4 = f295_shortcut(_5, _1, _2);
    _6 = _0;
    _3 = f292_slots_mut_by(_6, _1, _2, _4);
    return _3;
}

/// `std::collections::btree_map::block::impl-Block-K-V::empty<std::string::String, boy_core::input::Change>`
/// `std::collections::btree_map::block::impl-Block-K-V::empty<std::string::String, boy_core::anarchy::Player>`
/// `std::collections::btree_map::block::impl-Block-K-V::empty<std::string::String, u64>`
#[inline]
pub unsafe fn f331_empty() -> T30_Block {
    let mut _0: T30_Block;
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    _3 = core::ptr::without_provenance_mut::<u8>(0usize);
    _2 = _3.with_addr(1073741824usize);
    _1 = _2;
    _0 = T30_Block { f0: rt::non_null_field(_1) };
    return _0;
}

/// `core::mem::replace<std::collections::btree_map::block::Block<std::string::String, boy_core::input::Change>>`
/// `core::mem::replace<std::collections::btree_map::block::Block<std::string::String, boy_core::anarchy::Player>>`
/// `core::mem::replace<std::collections::btree_map::block::Block<std::string::String, u64>>`
#[inline]
pub unsafe fn f332_replace(mut _0: *mut u8, mut _1: T30_Block) -> T30_Block {
    let mut _2: T30_Block;
    let mut _3: *mut u8;
    let mut _4: T30_Block;
    let mut _5: *mut u8;
    let mut _6: ();
    _3 = _0;
    _5 = _3;
    _4 = _5.cast::<T30_Block>().read();
    _3.cast::<T30_Block>().write(_1);
    _6 = ();
    _2 = _4;
    return _2;
}

/// `std::collections::btree_map::walks::take_first<std::string::String, boy_core::input::Change, impl std::string::String::impl-Drop, impl boy_core::input::Change::impl-Drop>`
pub unsafe fn f333_take_first(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: ();
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: ();
    let mut _12: bool;
    let mut _13: bool;
    let mut _14: usize;
    let mut _15: *mut u8;
    let mut _16: usize;
    let mut _17: *mut u8;
    let mut _18: *mut u8;
    let mut _19: *mut u8;
    let mut _20: T160_Location;
    let mut _21: T28_Node;
    let mut _23: *mut u8;
    let mut _24: T18_generated_5515cc7a453fbe40;
    let mut _25: ();
    let mut _26: T17_Option;
    let mut _27: *mut u8;
    let mut _28: *mut u8;
    let mut _32: ();
    _4 = _0.wrapping_add(const { rt::pick(12, 16) });
    _3 = f102_len(_4);
    _2 = _3 == 0usize;
    if _2 {
        _5 = _0;
        _6 = _1;
        _7 = f430_take_leaf(_5, _6);
        return ();
    }
    _9 = _0.wrapping_add(const { rt::pick(12, 16) });
    _8 = f289_at_mut(_9, 0usize);
    _10 = _1;
    _11 = f333_take_first(_8, _10);
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _15 = _1;
                    _14 = f201_len(_15);
                    _12 = _14 > 0usize;
                    if _12 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _17 = _0;
                _16 = f201_len(_17);
                _13 = _16 == 0usize;
                if _13 {
                } else {
                    break 'b1;
                }
            }
            return ();
        }
    }
    {
        let mut storage = core::mem::MaybeUninit::<T28_Node>::uninit();
        _18 = (&raw mut storage).cast::<u8>();
        _19 = _0.wrapping_add(const { rt::pick(12, 16) });
        _20 = T160_Location::v0();
        _21 = f431_remove(_19, 0usize, _20);
        _18.cast::<T28_Node>().write(_21);
        _28 = _18;
        _32 = f369_drop(_28);
    }
    _27 = _0;
    _26 = f204_pop_first(_27);
    _24 = f432_unwrap_unchecked(_26);
    _23 = _1;
    _25 = f433_push(_23, _24);
    return ();
}

/// `std::collections::btree_map::row::impl-Taking-K-V-2::new<std::string::String, boy_core::input::Change>`
#[inline]
pub unsafe fn f334_new(mut _0: T29_Row) -> T88_Taking {
    let mut _1: *mut u8;
    let mut _2: T88_Taking;
    let mut _3: u16;
    let mut _4: u16;
    let mut _5: u16;
    let mut _6: *mut u8;
    let mut _7: T161_generated_2ddfb47c19085556;
    let mut _8: u16;
    let mut _9: u16;
    let mut _10: u16;
    let mut _11: *mut u8;
    let mut _12: T30_Block;
    let mut _13: T30_Block;
    let mut _14: u16;
    let mut _15: u16;
    let mut _16: u16;
    let mut _17: u16;
    let mut _18: T162_generated_6fd323230fcf4bdc;
    let mut _19: ();
    let mut _20: T29_Row;
    let mut _22: *mut u8;
    let mut _23: usize;
    let mut _24: ();
    let mut _25: T30_Block;
    let mut _26: usize;
    let mut _27: u32;
    let mut _28: u32;
    let mut _29: u32;
    {
        let mut storage = core::mem::MaybeUninit::<T29_Row>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T29_Row>().write(_0);
        {
            let mut storage = core::mem::MaybeUninit::<T30_Block>::uninit();
            _6 = (&raw mut storage).cast::<u8>();
            _8 = _1.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
            _9 = _1.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
            _10 = _1.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
            _7 = T161_generated_2ddfb47c19085556 { f0: _8, f1: _9, f2: _10 };
            _3 = _7.f0;
            _4 = _7.f1;
            _5 = _7.f2;
            _11 = _1;
            _12 = f331_empty();
            _13 = f332_replace(_11, _12);
            _6.cast::<T30_Block>().write(_13);
            _18 = T162_generated_6fd323230fcf4bdc { f0: 0u16, f1: 0u16, f2: 0u16, f3: 0u16 };
            _14 = _18.f0;
            _15 = _18.f1;
            _16 = _18.f2;
            _17 = _18.f3;
            _1.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().write(_14);
            _1.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().write(_15);
            _1.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().write(_16);
            _1.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().write(_17);
            _20 = _1.cast::<T29_Row>().read();
            _19 = f434_forget_linear(_20);
            _23 = _3 as usize;
            _22 = _6;
            _24 = f294_move_start(_22, _23, 0usize);
            _25 = _6.cast::<T30_Block>().read();
            _26 = _3 as usize;
            _28 = _3 as u32;
            _29 = _4 as u32;
            _27 = rt::Int::add(_28, _29);
            _2 = T88_Taking { f0: _25, f1: _26, f2: _27, f3: _5 };
        }
        return _2;
    }
    rt::unreachable()
}

/// `std::collections::btree_map::row::impl-Drop-for-Row-K-V::drop<std::string::String, boy_core::input::Change, impl std::string::String::impl-Drop, impl boy_core::input::Change::impl-Drop>`
#[inline]
pub unsafe fn f335_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: usize;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: bool;
    let mut _7: u16;
    let mut _8: T163_generated_2ddfb47c19085556;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: u16;
    let mut _13: u16;
    let mut _14: u16;
    let mut _15: *mut u8;
    let mut _16: T30_Block;
    let mut _17: T30_Block;
    let mut _18: u16;
    let mut _19: u16;
    let mut _20: u16;
    let mut _21: u16;
    let mut _22: T162_generated_6fd323230fcf4bdc;
    let mut _23: bool;
    let mut _24: bool;
    let mut _25: T4_RefSlice;
    let mut _26: T4_RefSlice;
    let mut _27: usize;
    let mut _28: T96_generated_5515cc7a453fbe40;
    let mut _29: *mut u8;
    let mut _30: bool;
    let mut _31: usize;
    let mut _32: *mut u8;
    let mut _33: ();
    let mut _34: usize;
    let mut _35: *mut u8;
    let mut _36: ();
    let mut _37: ();
    let mut _38: T30_Block;
    let mut _39: *mut u8;
    let mut _41: usize;
    let mut _43: ();
    let mut _45: *mut u8;
    _1 = _0;
    {
        let mut storage = core::mem::MaybeUninit::<T30_Block>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _7 = _1.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
        _6 = _7 == 0u16;
        if _6 {
            _39 = _0;
            _43 = f88_drop(_39);
            return ();
        }
        _12 = _1.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
        _9 = _12 as usize;
        _13 = _1.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
        _10 = _13 as usize;
        _14 = _1.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
        _11 = _14 as usize;
        _8 = T163_generated_2ddfb47c19085556 { f0: _9, f1: _10, f2: _11 };
        _2 = _8.f0;
        _3 = _8.f1;
        _4 = _8.f2;
        _15 = _1;
        _16 = f331_empty();
        _17 = f332_replace(_15, _16);
        _5.cast::<T30_Block>().write(_17);
        _22 = T162_generated_6fd323230fcf4bdc { f0: 0u16, f1: 0u16, f2: 0u16, f3: 0u16 };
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
                        _23 = f324_needs_drop();
                        if _23 {
                        } else {
                            break 'b3;
                        }
                        break 'b2;
                    }
                    _24 = f324_needs_drop();
                    if _24 {
                    } else {
                        break 'b1;
                    }
                }
                _29 = _5;
                _28 = f330_slots_mut(_29, _2, _4);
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
                            _45 = _39.cast::<T126_Slot>().wrapping_add(_31).cast::<u8>();
                            _32 = _45;
                            _33 = f325_clear(_32);
                            _34 = _27;
                            _41 = _26.f1;
                            _39 = _26.f0;
                            _41 = rt::Int::sub(_41, _34);
                            _41 = rt::Int::sub(_41, 1usize);
                            _45 = _39.cast::<T132_Slot>().wrapping_add(_34).cast::<u8>();
                            _35 = _45;
                            _36 = f435_clear(_35);
                            _27 = rt::Int::add(_27, 1usize);
                        } else {
                            break 'b4;
                        }
                    }
                }
                break 'b0;
            }
        }
        _38 = _5.cast::<T30_Block>().read();
        _37 = f436_free(_38, _2, _4);
    }
    _39 = _0;
    _43 = f88_drop(_39);
    return ();
}

/// `core::mem::swapping::swap_values<std::collections::btree_map::row::Taking<std::string::String, boy_core::input::Change>>`
pub unsafe fn f337_swap_values(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _2: T88_Taking;
    let mut _3: *mut u8;
    let mut _4: T88_Taking;
    let mut _5: *mut u8;
    let mut _6: ();
    let mut _7: ();
    _3 = _0;
    _2 = _3.cast::<T88_Taking>().read();
    _5 = _1;
    _4 = _5.cast::<T88_Taking>().read();
    _0.cast::<T88_Taking>().write(_4);
    _6 = ();
    _1.cast::<T88_Taking>().write(_2);
    _7 = ();
    return ();
}

/// `core::mem::swapping::swap_bytes`
pub unsafe fn f338_swap_bytes(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: rt::Blob<{ 1 }, { 64 }, false>;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: usize;
    let mut _15: usize;
    let mut _16: *mut u8;
    let mut _17: *mut u8;
    let mut _18: *mut u8;
    let mut _19: usize;
    let mut _20: usize;
    let mut _21: *mut u8;
    let mut _22: *mut u8;
    let mut _23: rt::Blob<{ 1 }, { 64 }, false>;
    let mut _24: *mut u8;
    let mut _25: ();
    let mut _26: ();
    let mut _27: bool;
    let mut _28: usize;
    let mut _29: *mut u8;
    let mut _30: *mut u8;
    let mut _31: rt::Blob<{ 1 }, { 8 }, false>;
    let mut _32: *mut u8;
    let mut _33: *mut u8;
    let mut _34: usize;
    let mut _35: usize;
    let mut _36: *mut u8;
    let mut _37: *mut u8;
    let mut _38: *mut u8;
    let mut _39: usize;
    let mut _40: usize;
    let mut _41: *mut u8;
    let mut _42: *mut u8;
    let mut _43: rt::Blob<{ 1 }, { 8 }, false>;
    let mut _44: *mut u8;
    let mut _45: ();
    let mut _46: ();
    let mut _47: bool;
    let mut _48: usize;
    let mut _49: *mut u8;
    let mut _50: *mut u8;
    let mut _51: rt::Blob<{ 1 }, { 1 }, false>;
    let mut _52: *mut u8;
    let mut _53: *mut u8;
    let mut _54: usize;
    let mut _55: usize;
    let mut _56: *mut u8;
    let mut _57: *mut u8;
    let mut _58: *mut u8;
    let mut _59: usize;
    let mut _60: usize;
    let mut _61: *mut u8;
    let mut _62: *mut u8;
    let mut _63: rt::Blob<{ 1 }, { 1 }, false>;
    let mut _64: *mut u8;
    let mut _65: ();
    let mut _66: ();
    _3 = 0usize;
    _4 = size_of::<rt::Blob<{ 1 }, { 64 }, false>>();
    'b0: {
        'l1: loop {
            _8 = rt::Int::sub(_2, _3);
            _7 = _8 >= _4;
            if _7 {
                _13 = _0;
                _16 = _0;
                _15 = _16.addr();
                _14 = rt::Int::add(_15, _3);
                _12 = _13.with_addr(_14);
                _9 = _12;
                _18 = _1;
                _21 = _1;
                _20 = _21.addr();
                _19 = rt::Int::add(_20, _3);
                _17 = _18.with_addr(_19);
                _10 = _17;
                _22 = _9;
                _11 = _22.cast::<rt::Blob<{ 1 }, { 64 }, false>>().read();
                _24 = _10;
                _23 = _24.cast::<rt::Blob<{ 1 }, { 64 }, false>>().read();
                _9.cast::<rt::Blob<{ 1 }, { 64 }, false>>().write(_23);
                _25 = ();
                _10.cast::<rt::Blob<{ 1 }, { 64 }, false>>().write(_11);
                _26 = ();
                _3 = rt::Int::add(_3, _4);
            } else {
                break 'b0;
            }
        }
    }
    _5 = size_of::<rt::Blob<{ 1 }, { 8 }, false>>();
    'b2: {
        'l3: loop {
            _28 = rt::Int::sub(_2, _3);
            _27 = _28 >= _5;
            if _27 {
                _33 = _0;
                _36 = _0;
                _35 = _36.addr();
                _34 = rt::Int::add(_35, _3);
                _32 = _33.with_addr(_34);
                _29 = _32;
                _38 = _1;
                _41 = _1;
                _40 = _41.addr();
                _39 = rt::Int::add(_40, _3);
                _37 = _38.with_addr(_39);
                _30 = _37;
                _42 = _29;
                _31 = _42.cast::<rt::Blob<{ 1 }, { 8 }, false>>().read();
                _44 = _30;
                _43 = _44.cast::<rt::Blob<{ 1 }, { 8 }, false>>().read();
                _29.cast::<rt::Blob<{ 1 }, { 8 }, false>>().write(_43);
                _45 = ();
                _30.cast::<rt::Blob<{ 1 }, { 8 }, false>>().write(_31);
                _46 = ();
                _3 = rt::Int::add(_3, _5);
            } else {
                break 'b2;
            }
        }
    }
    _6 = size_of::<rt::Blob<{ 1 }, { 1 }, false>>();
    'b4: {
        'l5: loop {
            _48 = rt::Int::sub(_2, _3);
            _47 = _48 >= _6;
            if _47 {
                _53 = _0;
                _56 = _0;
                _55 = _56.addr();
                _54 = rt::Int::add(_55, _3);
                _52 = _53.with_addr(_54);
                _49 = _52;
                _58 = _1;
                _61 = _1;
                _60 = _61.addr();
                _59 = rt::Int::add(_60, _3);
                _57 = _58.with_addr(_59);
                _50 = _57;
                _62 = _49;
                _51 = _62.cast::<rt::Blob<{ 1 }, { 1 }, false>>().read();
                _64 = _50;
                _63 = _64.cast::<rt::Blob<{ 1 }, { 1 }, false>>().read();
                _49.cast::<rt::Blob<{ 1 }, { 1 }, false>>().write(_63);
                _65 = ();
                _50.cast::<rt::Blob<{ 1 }, { 1 }, false>>().write(_51);
                _66 = ();
                _3 = rt::Int::add(_3, _6);
            } else {
                break 'b4;
            }
        }
    }
    return ();
}

/// `std::collections::btree_map::methods::impl-RawMap-K-V-3::remove_entry<std::string::String, boy_core::anarchy::Player, impl std::string::impl-Ord-for-String, impl std::string::String::impl-Drop, impl boy_core::anarchy::Player::impl-Drop, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<std::string::String, impl std::string::impl-Ord-for-String>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<std::string::String, impl std::string::impl-Ord-for-String>>`
pub unsafe fn f339_remove_entry(mut _0: *mut u8, mut _1: *mut u8) -> T148_Option {
    let mut _2: T148_Option;
    let mut _4: *mut u8;
    let mut _5: T30_Block;
    _5 = T30_Block { f0: rt::non_null_field(_1) };
    _4 = _0;
    _2 = f437_remove_by(_4, _5);
    return _2;
}

/// `std::collections::btree_map::by_key::impl-RawMap-K-V-2::insert_by<std::string::String, boy_core::anarchy::Player, impl std::string::String::impl-Drop, impl boy_core::anarchy::Player::impl-Drop, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<std::string::String, impl std::string::impl-Ord-for-String>>`
#[inline(never)]
pub unsafe fn f340_insert_by(mut _0: *mut u8, mut _1: T12_String, mut _2: T61_Player, mut _3: T10_Global) -> T117_Option {
    let mut _4: *mut u8;
    let mut _5: T117_Option;
    let mut _6: *mut u8;
    let mut _7: T165_Result;
    let mut _8: T73_Position;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: T166_generated_6fd323230fcf4bdc;
    let mut _12: *mut u8;
    let mut _13: T33_Trend;
    let mut _14: usize;
    let mut _15: T90_Box;
    let mut _16: *mut u8;
    let mut _17: usize;
    let mut _18: T117_Option;
    let mut _19: T61_Player;
    let mut _20: T93_generated_5515cc7a453fbe40;
    let mut _21: *mut u8;
    let mut _22: *mut u8;
    let mut _23: usize;
    let mut _24: *mut u8;
    let mut _25: T33_Trend;
    let mut _26: T33_Trend;
    let mut _27: bool;
    let mut _28: T73_Position;
    let mut _30: *mut u8;
    let mut _31: T73_Position;
    let mut _32: T60_generated_5515cc7a453fbe40;
    let mut _33: T12_String;
    let mut _34: T117_Option;
    let mut _35: *mut u8;
    let mut _36: ();
    let mut _37: T12_String;
    let mut _38: usize;
    let mut _39: usize;
    let mut _40: *mut u8;
    let mut _43: u32;
    let mut _44: ();
    {
        let mut storage = core::mem::MaybeUninit::<T12_String>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _4.cast::<T12_String>().write(_1);
        _12 = _0;
        _13 = _0.wrapping_add(const { rt::pick(28, 48) }).cast::<T33_Trend>().read();
        _14 = _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().read();
        _16 = _4;
        _15 = T90_Box { f0: rt::non_null_field(_16), f1: _3 };
        _11 = f438_find_mut(_12, _13, _14, _15);
        _6 = _11.f0;
        _7 = _11.f1;
        _8 = _11.f2;
        _43 = rt::Enum::variant_of(&_7);
        match _43 as u32 {
            0 => {
                _17 = rt::field::<_, usize>(&_7, 0, const { rt::pick(4, 8) });
                _21 = _6;
                _20 = f439_at_mut(_21, _17);
                _40 = _20.f1;
                _22 = _40;
                _19 = f440_replace(_22, _2);
                _18 = T117_Option::v1(_19);
                _40 = _4;
                _44 = f49_drop(_40);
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
        _10 = f201_len(_24);
        _26 = _0.wrapping_add(const { rt::pick(28, 48) }).cast::<T33_Trend>().read();
        _25 = f441_after(_26, _9, _10);
        _0.wrapping_add(const { rt::pick(28, 48) }).cast::<T33_Trend>().write(_25);
        _27 = _10 >= 63usize;
        if _27 {
            _31 = _8;
            _33 = _4.cast::<T12_String>().read();
            _32 = T60_generated_5515cc7a453fbe40 { f0: _33, f1: _2 };
            _30 = _0;
            _28 = f442_insert_at(_30, _31, _32);
            _34 = T117_Option::v0();
            return _34;
        }
        _35 = _6;
        _37 = _4.cast::<T12_String>().read();
        _36 = f443_insert(_35, _9, _37, _2);
        _39 = _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().read();
        _38 = f303_one_more(_39);
        _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().write(_38);
        _5 = T117_Option::v0();
        return _5;
    }
    rt::unreachable()
}

/// `std::collections::focus::impl-Focus-a-T-K-V::new<std::collections::btree_map::sorted::Sorted<std::string::String, u64, impl std::string::impl-Ord-for-String>, std::string::String, u64, std::collections::btree_map::entry::impl-Sorted-K-V::entry::closure-1<std::string::String, u64, impl std::string::impl-Ord-for-String, impl std::string::String::impl-Drop, non_null, non_null>, impl std::collections::btree_map::entry::impl-Sorted-K-V::entry::closure-1::FnOnce<std::string::String, u64, impl std::string::impl-Ord-for-String, impl std::string::String::impl-Drop>>`
#[inline(always)]
pub unsafe fn f341_new(mut _0: *mut u8, mut _1: T93_generated_5515cc7a453fbe40) -> T125_Result {
    let mut _2: T125_Result;
    let mut _3: *mut u8;
    let mut _4: T137_Result;
    let mut _5: *mut u8;
    let mut _6: T135_generated_5515cc7a453fbe40;
    let mut _7: T30_Block;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T75_Focus;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: ();
    let mut _15: *mut u8;
    let mut _19: u32;
    _3 = _0;
    _5 = _3;
    _4 = f444_find_in(_5, _1);
    _19 = rt::Enum::variant_of(&_4);
    match _19 as u32 {
        0 => {
            _6 = rt::field::<_, T135_generated_5515cc7a453fbe40>(&_4, 0, 0);
            _7 = _6.f0;
            _8 = _6.f1;
            _9 = _7.f0;
            _11 = _3;
            _12 = _9;
            _13 = _8;
            _10 = T75_Focus { f0: rt::non_null_field(_11), f1: rt::non_null_field(_12), f2: rt::non_null_field(_13) };
            _2 = T125_Result::v0(_10);
        }
        1 => {
            _14 = rt::field::<_, ()>(&_4, 1, 0);
            _15 = _3;
            _2 = T125_Result::v1(rt::non_null_field(_15));
        }
        _ => {
            rt::unreachable();
        }
    }
    return _2;
}

/// `std::collections::btree_map::leaves::impl-RawMap-K-V::insert_and_lend<std::string::String, u64>`
pub unsafe fn f343_insert_and_lend(mut _0: *mut u8, mut _1: T73_Position, mut _2: T12_String, mut _3: u64) -> *mut u8 {
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: usize;
    let mut _7: T4_RefSlice;
    let mut _8: *mut u8;
    let mut _9: bool;
    let mut _10: usize;
    let mut _11: *mut u8;
    let mut _12: T73_Position;
    let mut _14: *mut u8;
    let mut _15: T73_Position;
    let mut _16: T145_generated_5515cc7a453fbe40;
    let mut _17: *mut u8;
    let mut _18: *mut u8;
    let mut _19: T139_Option;
    let mut _20: *mut u8;
    let mut _21: T135_generated_5515cc7a453fbe40;
    let mut _22: usize;
    let mut _23: usize;
    let mut _24: *mut u8;
    let mut _25: ();
    let mut _26: T93_generated_5515cc7a453fbe40;
    let mut _27: *mut u8;
    let mut _28: *mut u8;
    let mut _32: ();
    _8 = _0;
    _7 = f298_leaf_at(_8, _1);
    _5 = _7.f0;
    _6 = _7.f1;
    _11 = _5;
    _10 = f201_len(_11);
    _9 = _10 >= 63usize;
    if _9 {
        _15 = _1;
        _16 = T145_generated_5515cc7a453fbe40 { f0: _2, f1: _3 };
        _14 = _0;
        _12 = f446_insert_at(_14, _15, _16);
        {
            let mut storage = core::mem::MaybeUninit::<T135_generated_5515cc7a453fbe40>::uninit();
            _18 = (&raw mut storage).cast::<u8>();
            _20 = _0;
            _19 = f447_hold_at(_20, _12);
            _21 = f301_unwrap_unchecked(_19);
            _18.cast::<T135_generated_5515cc7a453fbe40>().write(_21);
            _28 = rt::non_null(_18.wrapping_add(const { rt::pick(4, 8) }).cast::<*mut u8>().read());
            _17 = _28;
            _28 = _18;
            _32 = f88_drop(_28);
            return _17;
        }
    }
    _23 = _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().read();
    _22 = f303_one_more(_23);
    _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().write(_22);
    _24 = _5;
    _25 = f448_insert(_24, _6, _2, _3);
    _27 = _5;
    _26 = f449_at_mut(_27, _6);
    _28 = _26.f1;
    _4 = _28;
    return _4;
}

/// `alloc::boxed::impl-Drop-for-Box-T-A::drop<std::collections::btree_map::walks::Remains<std::string::String, boy_core::input::Change>, alloc::alloc::Global, impl std::collections::btree_map::walks::impl-Drop-for-Remains-K-V<std::string::String, boy_core::input::Change, impl std::string::String::impl-Drop, impl boy_core::input::Change::impl-Drop>, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
#[inline]
pub unsafe fn f344_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: ();
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: ();
    let mut _10: *mut u8;
    let mut _14: ();
    _1 = _0;
    _2 = rt::non_null(_1.cast::<*mut u8>().read());
    _3 = _2;
    _10 = _3;
    _4 = f450_drop(_10);
    _5 = _1.wrapping_add(const { rt::pick(4, 8) });
    _6 = _2;
    _7 = size_of::<T159_Remains>();
    _8 = align_of::<T159_Remains>();
    _9 = f281_deallocate(_5, _6, _7, _8);
    _10 = _0.wrapping_add(const { rt::pick(4, 8) });
    _14 = f88_drop(_10);
    return ();
}

/// `std::collections::btree_map::raw::impl-RawMap-K-V-2::get<std::string::String, boy_core::anarchy::Player, impl std::string::impl-Ord-for-String, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<std::string::String, impl std::string::impl-Ord-for-String>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<std::string::String, impl std::string::impl-Ord-for-String>>`
#[inline]
pub unsafe fn f345_get(mut _0: *mut u8, mut _1: *mut u8) -> T85_Option {
    let mut _2: T85_Option;
    let mut _3: T93_generated_5515cc7a453fbe40;
    let mut _4: T92_Option;
    let mut _5: T93_generated_5515cc7a453fbe40;
    let mut _6: T85_Option;
    let mut _7: *mut u8;
    let mut _11: u32;
    _4 = f451_get_key_value(_0, _1);
    _11 = rt::Enum::variant_of(&_4);
    match _11 as u32 {
        1 => {
            _5 = rt::field::<_, T93_generated_5515cc7a453fbe40>(&_4, 1, 0);
            _3 = _5;
        }
        0 => {
            _6 = T85_Option::v0();
            return _6;
        }
        _ => {
            rt::unreachable();
        }
    }
    _7 = _3.f1;
    _2 = T85_Option::v1(rt::non_null_field(_7));
    return _2;
}

/// `std::collections::btree_map::edges::impl-RawMap-K-V::end_run<std::string::String, boy_core::anarchy::Player>`
#[inline(always)]
pub unsafe fn f346_end_run(mut _0: *mut u8, mut _1: bool) -> T130_generated_5515cc7a453fbe40 {
    let mut _2: T130_generated_5515cc7a453fbe40;
    let mut _3: *mut u8;
    let mut _4: T99_Duration;
    let mut _5: T73_Position;
    let mut _6: T81_Run;
    let mut _7: T167_generated_5515cc7a453fbe40;
    let mut _8: *mut u8;
    let mut _9: T99_Duration;
    let mut _10: bool;
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _13: usize;
    let mut _14: *mut u8;
    let mut _15: *mut u8;
    let mut _16: *mut u8;
    let mut _17: T99_Duration;
    let mut _18: T73_Position;
    let mut _19: *mut u8;
    let mut _20: usize;
    let mut _21: *mut u8;
    let mut _22: T130_generated_5515cc7a453fbe40;
    let mut _23: T81_Run;
    let mut _24: T73_Position;
    _8 = _0;
    _9 = f350_root();
    _7 = T167_generated_5515cc7a453fbe40 { f0: rt::non_null_field(_8), f1: _9 };
    _3 = _7.f0;
    _4 = _7.f1;
    _5 = f347_last();
    'b0: {
        'l1: loop {
            _12 = _3.wrapping_add(const { rt::pick(12, 16) });
            _11 = f102_len(_12);
            _10 = _11 > 0usize;
            if _10 {
                _14 = _3;
                _13 = f288_end_index(_14, _1);
                _16 = _3.wrapping_add(const { rt::pick(12, 16) });
                _15 = f289_at_mut(_16, _13);
                _3 = _15;
                _17 = f357_to_child(_4, _13);
                _4 = _17;
                _18 = f453_join(0usize, _5);
                _5 = _18;
            } else {
                break 'b0;
            }
        }
    }
    _19 = _3;
    _21 = _3;
    _20 = f201_len(_21);
    _6 = f356_new(_19, 0usize, _20);
    if _1 {
        _22 = T130_generated_5515cc7a453fbe40 { f0: _6, f1: _5 };
        return _22;
    }
    _23 = _6;
    _24 = f454_first(_4);
    _2 = T130_generated_5515cc7a453fbe40 { f0: _23, f1: _24 };
    return _2;
}

/// `std::collections::btree_map::position::impl-Position::last`
#[inline]
pub unsafe fn f347_last() -> T73_Position {
    let mut _0: T73_Position;
    _0 = T73_Position { f0: 9223372036854775807u64 };
    return _0;
}

/// `std::collections::btree_map::ranges::impl-Entries-a-K-V::of_parts<std::string::String, boy_core::anarchy::Player>`
/// `std::collections::btree_map::ranges::impl-Entries-a-K-V::of_parts<std::string::String, u64>`
#[inline(always)]
pub unsafe fn f348_of_parts(mut _0: T81_Run, mut _1: *mut u8, mut _2: T73_Position, mut _3: T73_Position, mut _4: T81_Run) -> T80_Entries {
    let mut _5: T80_Entries;
    _5 = T80_Entries { f0: _0, f1: rt::non_null_field(_1), f2: _2, f3: _3, f4: _4, f5: false };
    return _5;
}

/// `std::collections::btree_map::position::impl-Path::root`
#[inline]
pub unsafe fn f350_root() -> T99_Duration {
    let mut _0: T99_Duration;
    _0 = T99_Duration { f0: 0u64, f1: 57u32 };
    return _0;
}

/// `std::collections::btree_map::position::impl-Path::digit_of`
#[inline]
pub unsafe fn f352_digit_of(mut _0: T99_Duration, mut _1: T73_Position) -> u64 {
    let mut _2: u64;
    let mut _3: u64;
    let mut _4: u64;
    let mut _5: u64;
    let mut _6: u32;
    _4 = _1.f0;
    _5 = _0.f0;
    _3 = rt::Int::sub(_4, _5);
    _6 = _0.f1;
    _2 = rt::Int::shr(_3, _6 as u64);
    return _2;
}

/// `core::cmp::impl-u64::min`
#[inline]
pub unsafe fn f354_min(mut _0: u64, mut _1: u64) -> u64 {
    let mut _2: u64;
    _2 = Ord::min(_0, _1);
    return _2;
}

/// `std::collections::btree_map::position::impl-Path::index_of`
#[inline]
pub unsafe fn f355_index_of(mut _0: T99_Duration, mut _1: T73_Position, mut _2: usize) -> usize {
    let mut _3: usize;
    let mut _4: u64;
    let mut _5: u64;
    let mut _6: u64;
    let mut _7: u64;
    let mut _8: u32;
    let mut _9: u64;
    let mut _10: u64;
    _6 = _1.f0;
    _7 = _0.f0;
    _5 = f68_saturating_sub(_6, _7);
    _8 = _0.f1;
    _4 = rt::Int::shr(_5, _8 as u64);
    _10 = _2 as u64;
    _9 = f354_min(_4, _10);
    _3 = rt::exact!(_9, u64, usize);
    return _3;
}

/// `std::collections::btree_map::runs::impl-Run-a-K-V::new<std::string::String, boy_core::anarchy::Player>`
#[inline(always)]
pub unsafe fn f356_new(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> T81_Run {
    let mut _3: T81_Run;
    let mut _4: T4_RefSlice;
    let mut _5: *mut u8;
    let mut _6: T4_RefSlice;
    let mut _7: T4_RefSlice;
    let mut _8: T4_RefSlice;
    let mut _9: T96_generated_5515cc7a453fbe40;
    let mut _10: *mut u8;
    let mut _12: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _6 = f455_keys(_0);
        _9 = f456_split_at(_6, _2);
        _5.cast::<T96_generated_5515cc7a453fbe40>().write(_9);
        _12 = _5.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
        _10 = rt::non_null(_5.cast::<*mut u8>().read());
        _4 = T4_RefSlice { f0: rt::non_null_field(_10), f1: _12 };
        _8 = f457_values(_0);
        _12 = _8.f1;
        _10 = _8.f0;
        _7 = T4_RefSlice { f0: rt::non_null_field(_10), f1: _12 };
        _3 = T81_Run { f0: _4, f1: _7, f2: _1 };
    }
    return _3;
}

/// `std::collections::btree_map::position::impl-Path::to_child`
#[inline]
pub unsafe fn f357_to_child(mut _0: T99_Duration, mut _1: usize) -> T99_Duration {
    let mut _2: T99_Duration;
    let mut _3: u64;
    let mut _4: T73_Position;
    let mut _5: u32;
    let mut _6: u32;
    _4 = f458_after(_0, _1);
    _3 = _4.f0;
    _6 = _0.f1;
    _5 = rt::Int::sub(_6, 6u32);
    _2 = T99_Duration { f0: _3, f1: _5 };
    return _2;
}

/// `std::collections::btree_map::position::impl-Path::last`
#[inline]
pub unsafe fn f358_last(mut _0: T99_Duration) -> T73_Position {
    let mut _1: T73_Position;
    let mut _2: u64;
    let mut _3: u64;
    let mut _4: u64;
    let mut _5: u64;
    let mut _6: u32;
    _4 = _0.f0;
    _6 = _0.f1;
    _5 = rt::Int::shl(64u64, _6 as u64);
    _3 = rt::Int::add(_4, _5);
    _2 = rt::Int::sub(_3, 1u64);
    _1 = T73_Position { f0: _2 };
    return _1;
}

/// `core::hint::select_unpredictable<std::collections::btree_map::position::Position, impl core::ops::impl-Drop-for-T<std::collections::btree_map::position::Position>>`
#[inline]
pub unsafe fn f359_select_unpredictable(mut _0: bool, mut _1: T73_Position, mut _2: T73_Position) -> T73_Position {
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T73_Position;
    let mut _6: bool;
    let mut _7: bool;
    let mut _8: *mut u8;
    let mut _12: ();
    {
        let mut storage = core::mem::MaybeUninit::<T73_Position>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T73_Position>::uninit();
            _4 = (&raw mut storage).cast::<u8>();
            _6 = false;
            _7 = false;
            _3.cast::<T73_Position>().write(_1);
            _7 = true;
            _4.cast::<T73_Position>().write(_2);
            _6 = true;
            if _0 {
                _5 = _3.cast::<T73_Position>().read();
                _7 = false;
            } else {
                _5 = _4.cast::<T73_Position>().read();
                _6 = false;
            }
            if _6 {
                _8 = _4;
                _12 = f88_drop(_8);
            }
            _6 = false;
            if _7 {
                _8 = _3;
                _12 = f88_drop(_8);
            }
            _7 = false;
            return _5;
        }
    }
    rt::unreachable()
}

/// `std::collections::btree_map::position::impl-Position::after`
#[inline]
pub unsafe fn f360_after(mut _0: T73_Position) -> T73_Position {
    let mut _1: T73_Position;
    let mut _2: u64;
    let mut _3: u64;
    _3 = _0.f0;
    _2 = rt::Int::add(_3, 1u64);
    _1 = T73_Position { f0: _2 };
    return _1;
}

/// `core::slice::views::empty<std::string::String>`
#[inline]
pub unsafe fn f362_empty() -> T4_RefSlice {
    let mut _0: T4_RefSlice;
    let mut _1: T4_RefSlice;
    let mut _2: T4_RefSlice;
    let mut _3: *mut u8;
    let mut _5: usize;
    _2 = f461_empty_mut();
    _5 = _2.f1;
    _3 = _2.f0;
    _1 = T4_RefSlice { f0: rt::non_null_field(_3), f1: _5 };
    _5 = _1.f1;
    _3 = _1.f0;
    _0 = T4_RefSlice { f0: rt::non_null_field(_3), f1: _5 };
    return _0;
}

/// `core::slice::views::empty<boy_core::anarchy::Player>`
#[inline]
pub unsafe fn f363_empty() -> T4_RefSlice {
    let mut _0: T4_RefSlice;
    let mut _1: T4_RefSlice;
    let mut _2: T4_RefSlice;
    let mut _3: *mut u8;
    let mut _5: usize;
    _2 = f462_empty_mut();
    _5 = _2.f1;
    _3 = _2.f0;
    _1 = T4_RefSlice { f0: rt::non_null_field(_3), f1: _5 };
    _5 = _1.f1;
    _3 = _1.f0;
    _0 = T4_RefSlice { f0: rt::non_null_field(_3), f1: _5 };
    return _0;
}

/// `alloc::alloc::max_count<generated_5515cc7a453fbe40<std::string::String, boy_core::anarchy::Player>>`
#[inline]
pub unsafe fn f364_max_count() -> usize {
    let mut _0: usize;
    let mut _1: usize;
    let mut _2: usize;
    let mut _3: usize;
    let mut _4: bool;
    _3 = !0usize;
    _1 = rt::Int::shr(_3, 1i32 as u64);
    _2 = size_of::<T60_generated_5515cc7a453fbe40>();
    _4 = _2 == 0usize;
    if _4 {
        _0 = _1;
    } else {
        _0 = rt::Int::div(_1, _2);
    }
    return _0;
}

/// `alloc::alloc::allocate<u8>`
pub unsafe fn f365_allocate(mut _0: usize) -> *mut u8 {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: usize;
    let mut _4: usize;
    _3 = f463_checked_size(_0);
    _4 = align_of::<u8>();
    _2 = f211_allocate_bytes(_3, _4);
    _1 = _2;
    return _1;
}

/// `alloc::vec::shifting::impl-Vec-T-A::copy_in<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f366_copy_in(mut _0: *mut u8, mut _1: T4_RefSlice, mut _2: usize) -> () {
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: ();
    let mut _9: *mut u8;
    let mut _10: T4_RefSlice;
    let mut _11: ();
    let mut _12: usize;
    let mut _13: *mut u8;
    let mut _15: usize;
    _4 = _0;
    _3 = _4;
    _7 = _0.wrapping_add(const { rt::pick(12, 24) });
    _8 = f464_make_room(_3, _7, _2);
    _5 = _3.wrapping_add(const { rt::pick(8, 16) }).cast::<usize>().read();
    _9 = rt::non_null(_3.cast::<*mut u8>().read());
    _6 = f279_slot(_9, _5);
    _15 = _1.f1;
    _13 = _1.f0;
    _10 = T4_RefSlice { f0: rt::non_null_field(_13), f1: _15 };
    _11 = f465_copy_to_raw(_10, _6);
    _12 = rt::Int::add(_5, _2);
    _3.wrapping_add(const { rt::pick(8, 16) }).cast::<usize>().write(_12);
    return ();
}

/// `std::collections::btree_map::node::impl-Node-K-V-3::clear<std::string::String, boy_core::input::Change, impl std::string::String::impl-Drop, impl boy_core::input::Change::impl-Drop>`
pub unsafe fn f368_clear(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: T4_RefSlice;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: T4_RefSlice;
    let mut _10: usize;
    let mut _11: *mut u8;
    let mut _12: ();
    let mut _13: T17_Option;
    let mut _14: *mut u8;
    let mut _15: *mut u8;
    let mut _16: T18_generated_5515cc7a453fbe40;
    let mut _17: T29_Row;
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
    _3 = f467_deref_mut(_5);
    _4 = 0usize;
    'b0: {
        'l1: loop {
            _7 = _4;
            _22 = _3.f1;
            _20 = _3.f0;
            _9 = T4_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
            _8 = f97_len(_9);
            _6 = _7 < _8;
            if _6 {
                _10 = _4;
                _22 = _3.f1;
                _20 = _3.f0;
                _22 = rt::Int::sub(_22, _10);
                _22 = rt::Int::sub(_22, 1usize);
                _26 = _20.cast::<T28_Node>().wrapping_add(_10).cast::<u8>();
                _11 = _26;
                _12 = f368_clear(_11);
                'b2: {
                    'b3: {
                        {
                            let mut storage = core::mem::MaybeUninit::<T18_generated_5515cc7a453fbe40>::uninit();
                            _15 = (&raw mut storage).cast::<u8>();
                            _14 = _1;
                            _13 = f204_pop_first(_14);
                            _23 = rt::Enum::variant_of(&_13);
                            match _23 as u32 {
                                1 => {
                                }
                                _ => {
                                    break 'b3;
                                }
                            }
                            _16 = rt::field::<_, T18_generated_5515cc7a453fbe40>(&_13, 1, 0);
                            _15.cast::<T18_generated_5515cc7a453fbe40>().write(_16);
                            _20 = _15;
                            _24 = f161_drop(_20);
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
    _17 = f311_new();
    _20 = _1;
    _24 = f335_drop(_20);
    _20.cast::<T29_Row>().write(_17);
    _18 = _2;
    _19 = f469_truncate(_18, 0usize);
    return ();
}

/// `std::collections::btree_map::node::impl-Drop-for-Node-K-V::drop<std::string::String, boy_core::input::Change, impl std::string::String::impl-Drop, impl boy_core::input::Change::impl-Drop>`
#[inline(never)]
pub unsafe fn f369_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f335_drop(_1);
    _1 = _0.wrapping_add(const { rt::pick(12, 16) });
    _5 = f470_drop(_1);
    return ();
}

/// `std::collections::btree_map::node::impl-Node-K-V-3::clear<std::string::String, boy_core::anarchy::Player, impl std::string::String::impl-Drop, impl boy_core::anarchy::Player::impl-Drop>`
pub unsafe fn f371_clear(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: T4_RefSlice;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: T4_RefSlice;
    let mut _10: usize;
    let mut _11: *mut u8;
    let mut _12: ();
    let mut _13: T148_Option;
    let mut _14: *mut u8;
    let mut _15: *mut u8;
    let mut _16: T60_generated_5515cc7a453fbe40;
    let mut _17: T29_Row;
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
    _3 = f467_deref_mut(_5);
    _4 = 0usize;
    'b0: {
        'l1: loop {
            _7 = _4;
            _22 = _3.f1;
            _20 = _3.f0;
            _9 = T4_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
            _8 = f97_len(_9);
            _6 = _7 < _8;
            if _6 {
                _10 = _4;
                _22 = _3.f1;
                _20 = _3.f0;
                _22 = rt::Int::sub(_22, _10);
                _22 = rt::Int::sub(_22, 1usize);
                _26 = _20.cast::<T28_Node>().wrapping_add(_10).cast::<u8>();
                _11 = _26;
                _12 = f371_clear(_11);
                'b2: {
                    'b3: {
                        {
                            let mut storage = core::mem::MaybeUninit::<T60_generated_5515cc7a453fbe40>::uninit();
                            _15 = (&raw mut storage).cast::<u8>();
                            _14 = _1;
                            _13 = f474_pop_first(_14);
                            _23 = rt::Enum::variant_of(&_13);
                            match _23 as u32 {
                                1 => {
                                }
                                _ => {
                                    break 'b3;
                                }
                            }
                            _16 = rt::field::<_, T60_generated_5515cc7a453fbe40>(&_13, 1, 0);
                            _15.cast::<T60_generated_5515cc7a453fbe40>().write(_16);
                            _20 = _15;
                            _24 = f161_drop(_20);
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
    _17 = f311_new();
    _20 = _1;
    _24 = f476_drop(_20);
    _20.cast::<T29_Row>().write(_17);
    _18 = _2;
    _19 = f477_truncate(_18, 0usize);
    return ();
}

/// `std::collections::btree_map::node::impl-Drop-for-Node-K-V::drop<std::string::String, boy_core::anarchy::Player, impl std::string::String::impl-Drop, impl boy_core::anarchy::Player::impl-Drop>`
#[inline(never)]
pub unsafe fn f372_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f476_drop(_1);
    _1 = _0.wrapping_add(const { rt::pick(12, 16) });
    _5 = f478_drop(_1);
    return ();
}

/// `core::mem::needs_drop<u64, impl core::ops::impl-Drop-for-T<u64>>`
#[inline]
pub unsafe fn f373_needs_drop() -> bool {
    let mut _0: bool;
    let mut _1: bool;
    _1 = f278_drops_nothing();
    _0 = !_1;
    return _0;
}

/// `std::collections::btree_map::node::impl-Node-K-V-3::clear<std::string::String, u64, impl std::string::String::impl-Drop, impl core::ops::impl-Drop-for-T<u64>>`
pub unsafe fn f374_clear(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: T4_RefSlice;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: T4_RefSlice;
    let mut _10: usize;
    let mut _11: *mut u8;
    let mut _12: ();
    let mut _13: T146_Option;
    let mut _14: *mut u8;
    let mut _15: *mut u8;
    let mut _16: T145_generated_5515cc7a453fbe40;
    let mut _17: T29_Row;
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
    _3 = f467_deref_mut(_5);
    _4 = 0usize;
    'b0: {
        'l1: loop {
            _7 = _4;
            _22 = _3.f1;
            _20 = _3.f0;
            _9 = T4_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
            _8 = f97_len(_9);
            _6 = _7 < _8;
            if _6 {
                _10 = _4;
                _22 = _3.f1;
                _20 = _3.f0;
                _22 = rt::Int::sub(_22, _10);
                _22 = rt::Int::sub(_22, 1usize);
                _26 = _20.cast::<T28_Node>().wrapping_add(_10).cast::<u8>();
                _11 = _26;
                _12 = f374_clear(_11);
                'b2: {
                    'b3: {
                        {
                            let mut storage = core::mem::MaybeUninit::<T145_generated_5515cc7a453fbe40>::uninit();
                            _15 = (&raw mut storage).cast::<u8>();
                            _14 = _1;
                            _13 = f482_pop_first(_14);
                            _23 = rt::Enum::variant_of(&_13);
                            match _23 as u32 {
                                1 => {
                                }
                                _ => {
                                    break 'b3;
                                }
                            }
                            _16 = rt::field::<_, T145_generated_5515cc7a453fbe40>(&_13, 1, 0);
                            _15.cast::<T145_generated_5515cc7a453fbe40>().write(_16);
                            _20 = _15;
                            _24 = f114_drop(_20);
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
    _17 = f311_new();
    _20 = _1;
    _24 = f484_drop(_20);
    _20.cast::<T29_Row>().write(_17);
    _18 = _2;
    _19 = f485_truncate(_18, 0usize);
    return ();
}

/// `std::collections::btree_map::node::impl-Drop-for-Node-K-V::drop<std::string::String, u64, impl std::string::String::impl-Drop, impl core::ops::impl-Drop-for-T<u64>>`
#[inline(never)]
pub unsafe fn f375_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _5: ();
    _1 = _0;
    _5 = f484_drop(_1);
    _1 = _0.wrapping_add(const { rt::pick(12, 16) });
    _5 = f486_drop(_1);
    return ();
}

/// `core::cmp::scalars::impl-Searched-for-u8::has`
#[inline(never)]
pub unsafe fn f376_has(mut _0: T4_RefSlice, mut _1: *mut u8) -> bool {
    let mut _2: bool;
    let mut _3: T4_RefSlice;
    let mut _4: *mut u8;
    let mut _6: usize;
    _6 = _0.f1;
    _4 = _0.f0;
    _3 = T4_RefSlice { f0: rt::non_null_field(_4), f1: _6 };
    _2 = f487_has_in_lanes(_3, _1);
    return _2;
}

/// `core::slice::from_raw_parts<u8>`
/// `core::slice::from_raw_parts<core::slot::Slot<std::string::String>>`
/// `core::slice::from_raw_parts<core::slot::Slot<boy_core::anarchy::Player>>`
/// `core::slice::from_raw_parts<core::slot::Slot<u64>>`
/// `core::slice::from_raw_parts<core::slot::Slot<boy_core::input::Change>>`
#[inline]
pub unsafe fn f377_from_raw_parts(mut _0: *mut u8, mut _1: usize) -> T4_RefSlice {
    let mut _2: T4_RefSlice;
    let mut _3: T4_RefSlice;
    let mut _4: T4_RefSlice;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _8: usize;
    _5 = _0;
    _4 = T4_RefSlice { f0: rt::non_null_field(_5), f1: _1 };
    _8 = _4.f1;
    _6 = _4.f0;
    _3 = T4_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _8 = _3.f1;
    _6 = _3.f0;
    _2 = T4_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    return _2;
}

/// `alloc::alloc::give_back`
#[inline]
pub unsafe fn f378_give_back(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> () {
    let mut _3: bool;
    let mut _4: ();
    _3 = _1 == 0usize;
    if _3 {
        return ();
    }
    _4 = f488_extern_deallocate(_0, _1, _2);
    return ();
}

/// `core::ops::Drop::drops_nothing<std::string::String, impl std::string::String::impl-Drop>`
/// `core::ops::Drop::drops_nothing<boy_core::input::Change, impl boy_core::input::Change::impl-Drop>`
/// `core::ops::Drop::drops_nothing<boy_core::anarchy::Player, impl boy_core::anarchy::Player::impl-Drop>`
/// `core::ops::Drop::drops_nothing<std::collections::btree_map::node::Node<std::string::String, boy_core::input::Change>, impl std::collections::btree_map::node::impl-Drop-for-Node-K-V<std::string::String, boy_core::input::Change, impl std::string::String::impl-Drop, impl boy_core::input::Change::impl-Drop>>`
/// `core::ops::Drop::drops_nothing<std::collections::btree_map::node::Node<std::string::String, boy_core::anarchy::Player>, impl std::collections::btree_map::node::impl-Drop-for-Node-K-V<std::string::String, boy_core::anarchy::Player, impl std::string::String::impl-Drop, impl boy_core::anarchy::Player::impl-Drop>>`
/// `core::ops::Drop::drops_nothing<std::collections::btree_map::node::Node<std::string::String, u64>, impl std::collections::btree_map::node::impl-Drop-for-Node-K-V<std::string::String, u64, impl std::string::String::impl-Drop, impl core::ops::impl-Drop-for-T<u64>>>`
#[inline]
pub unsafe fn f379_drops_nothing() -> bool {
    let mut _0: bool;
    _0 = false;
    return _0;
}

/// `alloc::vec::slot<std::collections::btree_map::node::Node<std::string::String, boy_core::input::Change>>`
/// `alloc::vec::slot<std::collections::btree_map::node::Node<std::string::String, boy_core::anarchy::Player>>`
/// `alloc::vec::slot<std::collections::btree_map::node::Node<std::string::String, u64>>`
#[inline]
pub unsafe fn f381_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T28_Node>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _2 = _3.with_addr(_4);
    return _2;
}

/// `std::collections::btree_map::node::impl-Node-K-V-2::mend<std::string::String, boy_core::input::Change, impl std::string::String::impl-Drop, impl boy_core::input::Change::impl-Drop>`
#[inline]
pub unsafe fn f382_mend(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: bool;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: *mut u8;
    _3 = _0;
    _2 = f489_is_sparse(_3, _1);
    if _2 {
        _5 = _0;
        _4 = f490_refill(_5, _1);
    }
    return ();
}

/// `std::collections::btree_map::node::impl-Node-K-V-2::shrink<std::string::String, boy_core::input::Change, impl std::string::String::impl-Drop, impl boy_core::input::Change::impl-Drop>`
#[inline]
pub unsafe fn f383_shrink(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: T28_Node;
    let mut _9: *mut u8;
    let mut _10: T160_Location;
    let mut _11: *mut u8;
    let mut _15: ();
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _5 = _0;
                    _4 = f201_len(_5);
                    _2 = _4 > 0usize;
                    if _2 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _7 = _0.wrapping_add(const { rt::pick(12, 16) });
                _6 = f102_len(_7);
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
    _10 = T160_Location::v0();
    _8 = f491_swap_remove(_9, 0usize, _10);
    _11 = _0;
    _15 = f369_drop(_11);
    _11.cast::<T28_Node>().write(_8);
    _1 = true;
    return _1;
}

/// `std::collections::btree_map::block::alignment`
#[inline(always)]
pub unsafe fn f384_alignment(mut _0: usize, mut _1: usize) -> usize {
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
pub unsafe fn f385_usable(mut _0: usize, mut _1: usize, mut _2: usize) -> usize {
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
pub unsafe fn f386_distance_by(mut _0: usize, mut _1: usize, mut _2: usize, mut _3: usize, mut _4: usize, mut _5: usize) -> usize {
    let mut _6: usize;
    let mut _7: bool;
    let mut _8: usize;
    _7 = f492_has_shortcut(_3, _4);
    if _7 {
        _8 = _0;
        return _8;
    }
    _6 = f493_distance(_1, _2, _3, _4, _5);
    return _6;
}

/// `core::slice::from_raw_parts_mut<core::slot::Slot<boy_core::input::Change>>`
#[inline]
pub unsafe fn f387_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T4_RefSlice {
    let mut _2: T4_RefSlice;
    let mut _3: T4_RefSlice;
    let mut _4: usize;
    let mut _5: T4_RefSlice;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _9: usize;
    _4 = size_of::<[T132_Slot; 0]>();
    _6 = _0;
    _5 = T4_RefSlice { f0: rt::non_null_field(_6), f1: _1 };
    _9 = _5.f1;
    _7 = _5.f0;
    _3 = T4_RefSlice { f0: rt::non_null_field(_7), f1: _9 };
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T4_RefSlice { f0: rt::non_null_field(_7), f1: _9 };
    return _2;
}

/// `std::collections::btree_map::block::shortcut`
#[inline(always)]
pub unsafe fn f388_shortcut(mut _0: usize, mut _1: usize, mut _2: usize, mut _3: usize, mut _4: usize) -> usize {
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: bool;
    _7 = f492_has_shortcut(_2, _3);
    _6 = !_7;
    if _6 {
        return 0usize;
    }
    _5 = f493_distance(_0, _1, _2, _3, _4);
    return _5;
}

/// `std::collections::btree_map::entry::impl-Sorted-K-V::entry::closure-1::FnOnce::call_once<std::string::String, boy_core::input::Change, impl std::string::impl-Ord-for-String, impl std::string::String::impl-Drop>`
#[inline]
pub unsafe fn f391_call_once(mut _0: T93_generated_5515cc7a453fbe40, mut _1: T30_Block) -> T139_Option {
    let mut _2: *mut u8;
    let mut _3: T139_Option;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    _2 = _1.f0;
    _8 = _0.f1;
    _6 = _8;
    _5 = _2;
    _7 = _0.f0;
    _3 = f495_hold(_5, _7, _6);
    return _3;
}

/// `core::option::impl-Option-T-3::ok_or<generated_5515cc7a453fbe40<std::collections::focus::Unshared<std::string::String>, non_null>, (), impl core::ops::impl-Drop-for-T<()>>`
#[inline]
pub unsafe fn f392_ok_or(mut _0: T139_Option, mut _1: ()) -> T137_Result {
    let mut _2: *mut u8;
    let mut _3: T137_Result;
    let mut _4: T135_generated_5515cc7a453fbe40;
    let mut _5: ();
    let mut _6: bool;
    let mut _7: *mut u8;
    let mut _10: u32;
    let mut _11: ();
    {
        let mut storage = core::mem::MaybeUninit::<()>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        _6 = false;
        _2.cast::<()>().write(_1);
        _6 = true;
        _10 = rt::Enum::variant_of(&_0);
        match _10 as u32 {
            1 => {
                _4 = rt::field::<_, T135_generated_5515cc7a453fbe40>(&_0, 1, 0);
                _3 = T137_Result::v0(_4);
            }
            0 => {
                _5 = _2.cast::<()>().read();
                _6 = false;
                _3 = T137_Result::v1(_5);
            }
            _ => {
                rt::unreachable();
            }
        }
        if _6 {
            _7 = _2;
            _11 = f88_drop(_7);
        }
        _6 = false;
        return _3;
    }
    rt::unreachable()
}

/// `std::collections::btree_map::position::impl-Position::split`
#[inline]
pub unsafe fn f393_split(mut _0: T73_Position) -> T155_generated_5515cc7a453fbe40 {
    let mut _1: T155_generated_5515cc7a453fbe40;
    let mut _2: usize;
    let mut _3: u64;
    let mut _4: u64;
    let mut _5: T73_Position;
    let mut _6: u64;
    let mut _7: u64;
    let mut _8: u64;
    _4 = _0.f0;
    _3 = rt::Int::shr(_4, 57u32 as u64);
    _2 = rt::exact!(_3, u64, usize);
    _8 = _0.f0;
    _7 = rt::Int::shl(_8, 6u32 as u64);
    _6 = _7 & 9223372036854775807u64;
    _5 = T73_Position { f0: _6 };
    _1 = T155_generated_5515cc7a453fbe40 { f0: _2, f1: _5 };
    return _1;
}

/// `core::cmp::impl-usize::min`
#[inline]
pub unsafe fn f394_min(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize;
    _2 = Ord::min(_0, _1);
    return _2;
}

/// `std::collections::btree_map::editing::impl-Node-K-V-2::insert_at<std::string::String, boy_core::input::Change>`
pub unsafe fn f395_insert_at(mut _0: *mut u8, mut _1: T73_Position, mut _2: T18_generated_5515cc7a453fbe40) -> T73_Position {
    let mut _3: T73_Position;
    let mut _4: usize;
    let mut _5: T73_Position;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: T73_Position;
    let mut _9: usize;
    let mut _10: T155_generated_5515cc7a453fbe40;
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _13: bool;
    let mut _14: usize;
    let mut _15: *mut u8;
    let mut _16: *mut u8;
    let mut _17: ();
    let mut _18: T73_Position;
    let mut _19: usize;
    let mut _20: T73_Position;
    let mut _21: *mut u8;
    let mut _22: *mut u8;
    let mut _23: bool;
    let mut _24: bool;
    let mut _25: *mut u8;
    let mut _26: T73_Position;
    let mut _27: bool;
    let mut _29: *mut u8;
    _10 = f393_split(_1);
    _4 = _10.f0;
    _5 = _10.f1;
    _12 = _0;
    _11 = f201_len(_12);
    _6 = f394_min(_4, _11);
    _15 = _0.wrapping_add(const { rt::pick(12, 16) });
    _14 = f102_len(_15);
    _13 = _6 >= _14;
    if _13 {
        _16 = _0;
        _17 = f497_insert_seldom(_16, _6, _2);
        _19 = f498_wrapping_add(_6, 1usize);
        _20 = f206_first();
        _18 = f453_join(_19, _20);
        return _18;
    }
    _21 = _0.wrapping_add(const { rt::pick(12, 16) });
    _7 = f289_at_mut(_21, _6);
    _22 = _7;
    _8 = f395_insert_at(_22, _5, _2);
    _25 = _7;
    _24 = f396_is_too_full(_25);
    _23 = !_24;
    if _23 {
        _26 = f453_join(_6, _8);
        return _26;
    }
    _9 = f397_cut_for(_8);
    _29 = _0;
    _27 = f499_split_child(_29, _6, 63usize, _9);
    _3 = f399_after_split(_6, _9, _8);
    return _3;
}

/// `std::collections::btree_map::node::impl-Node-K-V::is_too_full<std::string::String, boy_core::input::Change>`
/// `std::collections::btree_map::node::impl-Node-K-V::is_too_full<std::string::String, boy_core::anarchy::Player>`
/// `std::collections::btree_map::node::impl-Node-K-V::is_too_full<std::string::String, u64>`
#[inline]
pub unsafe fn f396_is_too_full(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _2: usize;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = f201_len(_3);
    _1 = _2 > 63usize;
    return _1;
}

/// `std::collections::btree_map::editing::cut_for`
#[inline]
pub unsafe fn f397_cut_for(mut _0: T73_Position) -> usize {
    let mut _1: usize;
    let mut _2: usize;
    let mut _3: T155_generated_5515cc7a453fbe40;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: usize;
    _3 = f393_split(_0);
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

/// `std::collections::btree_map::node::impl-Node-K-V::grow<std::string::String, boy_core::input::Change>`
pub unsafe fn f398_grow(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: T29_Row;
    let mut _3: T8_Vec;
    let mut _4: bool;
    let mut _5: T167_generated_5515cc7a453fbe40;
    let mut _6: *mut u8;
    let mut _7: T99_Duration;
    let mut _8: T140_generated_7f443bcd057b90f4;
    let mut _9: *mut u8;
    let mut _10: T29_Row;
    let mut _11: *mut u8;
    let mut _12: T8_Vec;
    let mut _14: *mut u8;
    let mut _15: T28_Node;
    let mut _16: ();
    let mut _17: bool;
    let mut _19: *mut u8;
    _6 = _0;
    _5 = f500_first_leaf(_6);
    _7 = _5.f1;
    _4 = f501_is_longest(_7);
    if _4 {
        _8 = f307_out_of_memory();
        rt::unreachable();
    }
    _9 = _0;
    _10 = f311_new();
    _2 = f502_replace(_9, _10);
    _11 = _0.wrapping_add(const { rt::pick(12, 16) });
    _12 = f312_new();
    _3 = f503_replace(_11, _12);
    _15 = T28_Node { f0: _2, f1: _3 };
    _14 = _0.wrapping_add(const { rt::pick(12, 16) });
    _16 = f504_push(_14, _15);
    _19 = _0;
    _17 = f499_split_child(_19, 0usize, 63usize, _1);
    return ();
}

/// `std::collections::btree_map::editing::after_split`
pub unsafe fn f399_after_split(mut _0: usize, mut _1: usize, mut _2: T73_Position) -> T73_Position {
    let mut _3: T73_Position;
    let mut _4: T73_Position;
    let mut _5: usize;
    let mut _6: T73_Position;
    let mut _7: bool;
    let mut _8: u64;
    let mut _9: u64;
    let mut _10: T73_Position;
    let mut _11: usize;
    let mut _12: T73_Position;
    let mut _13: u64;
    let mut _14: u64;
    let mut _15: u64;
    _5 = rt::Int::add(_1, 1usize);
    _6 = f206_first();
    _4 = f453_join(_5, _6);
    _8 = _2.f0;
    _9 = _4.f0;
    _7 = _8 < _9;
    if _7 {
        _10 = f453_join(_0, _2);
        return _10;
    }
    _11 = f498_wrapping_add(_0, 1usize);
    _14 = _2.f0;
    _15 = _4.f0;
    _13 = rt::Int::sub(_14, _15);
    _12 = T73_Position { f0: _13 };
    _3 = f453_join(_11, _12);
    return _3;
}

/// `std::collections::btree_map::editing::impl-Node-K-V::hold_at<std::string::String, boy_core::input::Change>`
pub unsafe fn f400_hold_at(mut _0: *mut u8, mut _1: T73_Position) -> T139_Option {
    let mut _2: T139_Option;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: T73_Position;
    let mut _6: T155_generated_5515cc7a453fbe40;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: u64;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    let mut _15: usize;
    let mut _16: T73_Position;
    let mut _17: T155_generated_5515cc7a453fbe40;
    let mut _18: T73_Position;
    let mut _19: bool;
    let mut _20: bool;
    let mut _21: usize;
    let mut _22: usize;
    let mut _23: *mut u8;
    let mut _24: T139_Option;
    let mut _25: T135_generated_5515cc7a453fbe40;
    let mut _27: *mut u8;
    let mut _28: usize;
    _3 = _0;
    _6 = f393_split(_1);
    _4 = _6.f0;
    _5 = _6.f1;
    'b0: {
        'l1: loop {
            'b2: {
                'b3: {
                    _9 = _5.f0;
                    _7 = _9 != 0u64;
                    if _7 {
                    } else {
                        break 'b3;
                    }
                    _10 = _4;
                    _12 = _3.wrapping_add(const { rt::pick(12, 16) });
                    _11 = f102_len(_12);
                    _8 = _10 < _11;
                    if _8 {
                    } else {
                        break 'b3;
                    }
                    _14 = _3.wrapping_add(const { rt::pick(12, 16) });
                    _13 = f289_at_mut(_14, _4);
                    _3 = _13;
                    _17 = f393_split(_5);
                    _15 = _17.f0;
                    _16 = _17.f1;
                    _4 = _15;
                    _18 = _16;
                    _5 = _18;
                    break 'b2;
                }
                break 'b0;
            }
        }
    }
    'b4: {
        'b5: {
            'b6: {
                'b7: {
                    _19 = _4 == 0usize;
                    if _19 {
                    } else {
                        break 'b7;
                    }
                    break 'b6;
                }
                _21 = _4;
                _23 = _3;
                _22 = f201_len(_23);
                _20 = _21 > _22;
                if _20 {
                } else {
                    break 'b5;
                }
            }
            _24 = T139_Option::v0();
            return _24;
        }
    }
    _28 = rt::Int::sub(_4, 1usize);
    _27 = _3;
    _25 = f505_hold(_27, _28);
    _2 = T139_Option::v1(_25);
    return _2;
}

/// `core::hint::unreachable_unchecked`
#[inline]
pub unsafe fn f401_unreachable_unchecked() -> T140_generated_7f443bcd057b90f4 {
    let mut _1: *mut u8;
    let mut _2: T140_generated_7f443bcd057b90f4;
    _1 = core::ptr::without_provenance_mut::<u8>(0usize);
    _2 = _1.cast::<T140_generated_7f443bcd057b90f4>().read();
    rt::unreachable();
}

/// `std::collections::btree_map::room::try_open<std::string::String, boy_core::input::Change>`
#[inline(always)]
pub unsafe fn f402_try_open(mut _0: *mut u8, mut _1: *mut u8, mut _2: *mut u8, mut _3: *mut u8, mut _4: usize, mut _5: usize) -> bool {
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
                _10 = f506_is_light();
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
            _11 = f507_try_reserve(_13, _15, _17, _18, _4, 1usize);
            return _11;
        }
    }
    _25 = _3;
    _20 = _0;
    _22 = _1;
    _24 = _2;
    _6 = f508_try_shift(_20, _22, _24, _25, _4, _5);
    return _6;
}

/// `core::slot::impl-Slot-T::put<std::string::String>`
#[inline]
pub unsafe fn f403_put(mut _0: *mut u8, mut _1: T12_String) -> () {
    let mut _2: *mut u8;
    let mut _3: ();
    _2 = _0;
    _2.cast::<T12_String>().write(_1);
    _3 = ();
    return ();
}

/// `core::slot::impl-Slot-T::put<boy_core::input::Change>`
#[inline]
pub unsafe fn f404_put(mut _0: *mut u8, mut _1: T19_Change) -> () {
    let mut _2: *mut u8;
    let mut _3: ();
    _2 = _0;
    _2.cast::<T19_Change>().write(_1);
    _3 = ();
    return ();
}

/// `core::slot::impl-Slot-T::get<std::string::String>`
/// `core::slot::impl-Slot-T::get_mut<boy_core::input::Change>`
/// `core::slot::impl-Slot-T::get_mut<boy_core::anarchy::Player>`
/// `core::slot::impl-Slot-T::get_mut<u64>`
/// `core::slot::impl-Slot-T::get_mut<std::string::String>`
/// `core::slot::impl-Slot-T::get<boy_core::anarchy::Player>`
/// `std::borrow::impl-Borrow-q-T-for-T::borrow<std::string::String>`
#[inline]
pub unsafe fn f405_get(mut _0: *mut u8) -> *mut u8 {
    let mut _1: *mut u8;
    _1 = _0;
    return _1;
}

/// `global::extern-allocate`
#[inline(always)]
pub unsafe fn f407_extern_allocate(mut _0: usize, mut _1: usize) -> T141_Result {
    let mut _2: T141_Result;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    _4 = S9_HEAP.get();
    _3 = _4;
    _2 = f509_allocate(_3, _0, _1);
    return _2;
}

/// `alloc::alloc::impl-Allocator-for-Global::allocate`
#[inline]
pub unsafe fn f408_allocate(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> T141_Result {
    let mut _3: T141_Result;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    _5 = S8_LEDGER.get();
    _4 = _5;
    _3 = f308_take(_1, _2);
    return _3;
}

/// `alloc::alloc::impl-Allocator-for-Global::reallocate`
#[inline]
pub unsafe fn f409_reallocate(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize, mut _4: usize) -> T141_Result {
    let mut _5: T141_Result;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    _7 = S8_LEDGER.get();
    _6 = _7;
    _5 = f510_resize(_1, _2, _3, _4);
    return _5;
}

#[cfg(target_pointer_width = "32")]
pub use self::f225_dangling_address as f411_dangling_address;
#[cfg(target_pointer_width = "64")]
/// `alloc::vec::buffer::dangling_address<std::collections::btree_map::node::Node<std::string::String, boy_core::anarchy::Player>>`
/// `alloc::vec::buffer::dangling_address<std::collections::btree_map::node::Node<std::string::String, u64>>`
/// `alloc::vec::buffer::dangling_address<std::collections::btree_map::node::Node<std::string::String, boy_core::input::Change>>`
#[inline]
pub unsafe fn f411_dangling_address() -> usize {
    let mut _0: usize;
    let mut _1: usize;
    let mut _2: bool;
    _1 = align_of::<T28_Node>();
    _2 = _1 < 16usize;
    if _2 {
        _0 = 16usize;
    } else {
        _0 = _1;
    }
    return _0;
}

/// `std::collections::btree_map::edges::impl-RawMap-K-V::end_run<std::string::String, u64>`
#[inline(always)]
pub unsafe fn f414_end_run(mut _0: *mut u8, mut _1: bool) -> T130_generated_5515cc7a453fbe40 {
    let mut _2: T130_generated_5515cc7a453fbe40;
    let mut _3: *mut u8;
    let mut _4: T99_Duration;
    let mut _5: T73_Position;
    let mut _6: T81_Run;
    let mut _7: T167_generated_5515cc7a453fbe40;
    let mut _8: *mut u8;
    let mut _9: T99_Duration;
    let mut _10: bool;
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _13: usize;
    let mut _14: *mut u8;
    let mut _15: *mut u8;
    let mut _16: *mut u8;
    let mut _17: T99_Duration;
    let mut _18: T73_Position;
    let mut _19: *mut u8;
    let mut _20: usize;
    let mut _21: *mut u8;
    let mut _22: T130_generated_5515cc7a453fbe40;
    let mut _23: T81_Run;
    let mut _24: T73_Position;
    _8 = _0;
    _9 = f350_root();
    _7 = T167_generated_5515cc7a453fbe40 { f0: rt::non_null_field(_8), f1: _9 };
    _3 = _7.f0;
    _4 = _7.f1;
    _5 = f347_last();
    'b0: {
        'l1: loop {
            _12 = _3.wrapping_add(const { rt::pick(12, 16) });
            _11 = f102_len(_12);
            _10 = _11 > 0usize;
            if _10 {
                _14 = _3;
                _13 = f288_end_index(_14, _1);
                _16 = _3.wrapping_add(const { rt::pick(12, 16) });
                _15 = f289_at_mut(_16, _13);
                _3 = _15;
                _17 = f357_to_child(_4, _13);
                _4 = _17;
                _18 = f453_join(0usize, _5);
                _5 = _18;
            } else {
                break 'b0;
            }
        }
    }
    _19 = _3;
    _21 = _3;
    _20 = f201_len(_21);
    _6 = f418_new(_19, 0usize, _20);
    if _1 {
        _22 = T130_generated_5515cc7a453fbe40 { f0: _6, f1: _5 };
        return _22;
    }
    _23 = _6;
    _24 = f454_first(_4);
    _2 = T130_generated_5515cc7a453fbe40 { f0: _23, f1: _24 };
    return _2;
}

/// `std::collections::btree_map::runs::impl-Run-a-K-V::new<std::string::String, u64>`
#[inline(always)]
pub unsafe fn f418_new(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> T81_Run {
    let mut _3: T81_Run;
    let mut _4: T4_RefSlice;
    let mut _5: *mut u8;
    let mut _6: T4_RefSlice;
    let mut _7: T4_RefSlice;
    let mut _8: T4_RefSlice;
    let mut _9: T96_generated_5515cc7a453fbe40;
    let mut _10: *mut u8;
    let mut _12: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _6 = f512_keys(_0);
        _9 = f456_split_at(_6, _2);
        _5.cast::<T96_generated_5515cc7a453fbe40>().write(_9);
        _12 = _5.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
        _10 = rt::non_null(_5.cast::<*mut u8>().read());
        _4 = T4_RefSlice { f0: rt::non_null_field(_10), f1: _12 };
        _8 = f513_values(_0);
        _12 = _8.f1;
        _10 = _8.f0;
        _7 = T4_RefSlice { f0: rt::non_null_field(_10), f1: _12 };
        _3 = T81_Run { f0: _4, f1: _7, f2: _1 };
    }
    return _3;
}

/// `core::slice::views::empty<u64>`
#[inline]
pub unsafe fn f420_empty() -> T4_RefSlice {
    let mut _0: T4_RefSlice;
    let mut _1: T4_RefSlice;
    let mut _2: T4_RefSlice;
    let mut _3: *mut u8;
    let mut _5: usize;
    _2 = f515_empty_mut();
    _5 = _2.f1;
    _3 = _2.f0;
    _1 = T4_RefSlice { f0: rt::non_null_field(_3), f1: _5 };
    _5 = _1.f1;
    _3 = _1.f0;
    _0 = T4_RefSlice { f0: rt::non_null_field(_3), f1: _5 };
    return _0;
}

/// `std::collections::btree_map::by_key::impl-RawMap-K-V-2::remove_by<std::string::String, u64, impl std::string::String::impl-Drop, impl core::ops::impl-Drop-for-T<u64>, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<std::string::String, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<std::string::String, impl std::string::impl-Ord-for-String>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<std::string::String, impl std::string::impl-Ord-for-String>>>`
#[inline]
pub unsafe fn f421_remove_by(mut _0: *mut u8, mut _1: T30_Block) -> T146_Option {
    let mut _2: T146_Option;
    let mut _3: usize;
    let mut _4: *mut u8;
    let mut _5: T165_Result;
    let mut _6: T73_Position;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: bool;
    let mut _11: usize;
    let mut _12: T146_Option;
    let mut _13: *mut u8;
    let mut _14: T166_generated_6fd323230fcf4bdc;
    let mut _15: *mut u8;
    let mut _16: T33_Trend;
    let mut _17: usize;
    let mut _18: T146_Option;
    let mut _19: *mut u8;
    let mut _20: T33_Trend;
    let mut _21: T33_Trend;
    let mut _22: usize;
    let mut _23: bool;
    let mut _24: usize;
    let mut _25: usize;
    let mut _26: T146_Option;
    let mut _27: T145_generated_5515cc7a453fbe40;
    let mut _28: *mut u8;
    let mut _29: T145_generated_5515cc7a453fbe40;
    let mut _30: *mut u8;
    let mut _34: u32;
    _11 = _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().read();
    _10 = _11 == 0usize;
    if _10 {
        _12 = T146_Option::v0();
        return _12;
    }
    _13 = _0;
    _3 = f199_least_in_leaf(_13);
    _15 = _0;
    _16 = _0.wrapping_add(const { rt::pick(30, 50) }).cast::<T33_Trend>().read();
    _17 = _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().read();
    _14 = f517_find_mut(_15, _16, _17, _1);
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
        _18 = T146_Option::v0();
        return _18;
    }
    _19 = _4;
    _9 = f201_len(_19);
    _21 = _0.wrapping_add(const { rt::pick(30, 50) }).cast::<T33_Trend>().read();
    _22 = rt::Int::sub(_9, 1usize);
    _20 = f441_after(_21, _8, _22);
    _0.wrapping_add(const { rt::pick(30, 50) }).cast::<T33_Trend>().write(_20);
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
            _24 = f203_one_fewer(_25);
            _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().write(_24);
            _28 = _4;
            _27 = f518_remove(_28, _8);
            _26 = T146_Option::v1(_27);
            return _26;
        }
    }
    _30 = _0;
    _29 = f519_remove_at(_30, _6);
    _2 = T146_Option::v1(_29);
    return _2;
}

#[cfg(target_pointer_width = "32")]
pub use self::f229_slot as f423_slot;
#[cfg(target_pointer_width = "64")]
/// `alloc::vec::slot<core::slot::Slot<std::string::String>>`
#[inline]
pub unsafe fn f423_slot(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T126_Slot>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _2 = _3.with_addr(_4);
    return _2;
}

/// `core::mem::replace<std::collections::btree_map::node::Node<std::string::String, boy_core::input::Change>>`
#[inline]
pub unsafe fn f425_replace(mut _0: *mut u8, mut _1: T28_Node) -> T28_Node {
    let mut _2: T28_Node;
    let mut _3: *mut u8;
    let mut _4: T28_Node;
    let mut _5: *mut u8;
    let mut _6: ();
    _3 = _0;
    _5 = _3;
    _4 = _5.cast::<T28_Node>().read();
    _3.cast::<T28_Node>().write(_1);
    _6 = ();
    _2 = _4;
    return _2;
}

/// `core::mem::forget_linear<std::collections::btree_map::raw::RawMap<std::string::String, boy_core::input::Change>>`
#[inline]
pub unsafe fn f426_forget_linear(mut _0: T27_RawMap) -> () {
    let mut _1: ();
    _1 = ();
    return ();
}

/// `alloc::vec::impl-Vec-T-A::destroy_empty<std::collections::btree_map::node::Node<std::string::String, boy_core::input::Change>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f427_destroy_empty(mut _0: T8_Vec) -> () {
    let mut _1: *mut u8;
    let mut _2: T9_Header;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T10_Global;
    let mut _6: ();
    let mut _7: T8_Vec;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: ();
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _16: ();
    {
        let mut storage = core::mem::MaybeUninit::<T8_Vec>::uninit();
        _1 = (&raw mut storage).cast::<u8>();
        _1.cast::<T8_Vec>().write(_0);
        {
            let mut storage = core::mem::MaybeUninit::<T10_Global>::uninit();
            _3 = (&raw mut storage).cast::<u8>();
            _2 = _1.cast::<T9_Header>().read();
            _4 = _1.wrapping_add(const { rt::pick(12, 24) });
            _5 = _4.cast::<T10_Global>().read();
            _3.cast::<T10_Global>().write(_5);
            _7 = _1.cast::<T8_Vec>().read();
            _6 = ();
            _8 = _3;
            _9 = _2.f0;
            _11 = _2.f1;
            _10 = f520_deallocate_in(_8, _9, _11);
            _12 = _3;
            _16 = f88_drop(_12);
        }
        return ();
    }
    rt::unreachable()
}

/// `std::collections::btree_map::row::impl-Taking-K-V-2::empty<std::string::String, boy_core::input::Change>`
#[inline]
pub unsafe fn f428_empty() -> T88_Taking {
    let mut _0: T88_Taking;
    let mut _1: T30_Block;
    _1 = f331_empty();
    _0 = T88_Taking { f0: _1, f1: 0usize, f2: 0u32, f3: 0u16 };
    return _0;
}

/// `alloc::boxed::impl-Box-T::new<std::collections::btree_map::walks::Remains<std::string::String, boy_core::input::Change>>`
#[inline]
pub unsafe fn f429_new(mut _0: T159_Remains) -> T90_Box {
    let mut _1: T90_Box;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: ();
    let mut _5: *mut u8;
    let mut _6: T10_Global;
    _2 = f521_allocate_one();
    _3 = _2;
    _3.cast::<T159_Remains>().write(_0);
    _4 = ();
    _5 = _2;
    _6 = T10_Global {  };
    _1 = T90_Box { f0: rt::non_null_field(_5), f1: _6 };
    return _1;
}

/// `std::collections::btree_map::walks::take_leaf<std::string::String, boy_core::input::Change>`
#[inline]
pub unsafe fn f430_take_leaf(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: *mut u8;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: ();
    _4 = _0;
    _3 = f201_len(_4);
    _2 = _3 > 0usize;
    if _2 {
        _7 = _1;
        _6 = _0;
        _8 = f522_swap(_6, _7);
    }
    return ();
}

/// `alloc::vec::editing::impl-Vec-T-A::remove<std::collections::btree_map::node::Node<std::string::String, boy_core::input::Change>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::editing::impl-Vec-T-A::remove<std::collections::btree_map::node::Node<std::string::String, u64>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::editing::impl-Vec-T-A::remove<std::collections::btree_map::node::Node<std::string::String, boy_core::anarchy::Player>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f431_remove(mut _0: *mut u8, mut _1: usize, mut _2: T160_Location) -> T28_Node {
    let mut _3: T28_Node;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: T3_RefStr;
    let mut _8: *mut u8;
    let mut _9: T4_RefSlice;
    let mut _10: T140_generated_7f443bcd057b90f4;
    let mut _11: *mut u8;
    let mut _14: usize;
    _6 = _0;
    _5 = f102_len(_6);
    _4 = _5 <= _1;
    if _4 {
        _8 = S10_string_0.get();
        _14 = 19usize;
        _9 = T4_RefSlice { f0: rt::non_null_field(_8), f1: _14 };
        _7 = T3_RefStr { f0: _9 };
        _10 = f523_abort(_7, _2);
        rt::unreachable();
    }
    _11 = _0;
    _3 = f524_remove_at(_11, _1);
    return _3;
}

/// `core::option::unchecked::impl-Option-T::unwrap_unchecked<generated_5515cc7a453fbe40<std::string::String, boy_core::input::Change>>`
#[inline]
pub unsafe fn f432_unwrap_unchecked(mut _0: T17_Option) -> T18_generated_5515cc7a453fbe40 {
    let mut _1: T18_generated_5515cc7a453fbe40;
    let mut _2: T18_generated_5515cc7a453fbe40;
    let mut _3: T140_generated_7f443bcd057b90f4;
    let mut _7: u32;
    _7 = rt::Enum::variant_of(&_0);
    match _7 as u32 {
        1 => {
            _2 = rt::field::<_, T18_generated_5515cc7a453fbe40>(&_0, 1, 0);
            _1 = _2;
        }
        0 => {
            _3 = f401_unreachable_unchecked();
            rt::unreachable();
        }
        _ => {
            rt::unreachable();
        }
    }
    return _1;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::push<std::string::String, boy_core::input::Change>`
#[inline]
pub unsafe fn f433_push(mut _0: *mut u8, mut _1: T18_generated_5515cc7a453fbe40) -> () {
    let mut _2: usize;
    let mut _3: T12_String;
    let mut _4: T19_Change;
    let mut _5: T4_RefSlice;
    let mut _6: T4_RefSlice;
    let mut _7: u16;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: ();
    let mut _13: T96_generated_5515cc7a453fbe40;
    let mut _15: *mut u8;
    let mut _16: usize;
    let mut _17: usize;
    let mut _18: usize;
    let mut _19: u16;
    let mut _20: u16;
    let mut _21: u16;
    let mut _22: u16;
    let mut _23: u16;
    let mut _24: usize;
    let mut _25: *mut u8;
    let mut _26: ();
    let mut _27: usize;
    let mut _28: *mut u8;
    let mut _29: ();
    let mut _30: *mut u8;
    let mut _32: usize;
    let mut _36: *mut u8;
    _7 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
    _2 = _7 as usize;
    _8 = _0;
    _9 = _0.wrapping_add(const { rt::pick(6, 10) });
    _10 = _0.wrapping_add(const { rt::pick(8, 12) });
    _11 = _0.wrapping_add(const { rt::pick(10, 14) });
    _12 = f525_reserve(_8, _9, _10, _11, _2, 1usize);
    _3 = _1.f0;
    _4 = _1.f1;
    _19 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _16 = _19 as usize;
    _20 = _0.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _17 = _20 as usize;
    _21 = _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _18 = _21 as usize;
    _15 = _0;
    _13 = f292_slots_mut_by(_15, _16, _17, _18);
    _5 = _13.f0;
    _6 = _13.f1;
    _22 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
    _23 = rt::Int::add(_22, 1u16);
    _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().write(_23);
    _24 = _2;
    _32 = _5.f1;
    _30 = _5.f0;
    _32 = rt::Int::sub(_32, _24);
    _32 = rt::Int::sub(_32, 1usize);
    _36 = _30.cast::<T126_Slot>().wrapping_add(_24).cast::<u8>();
    _25 = _36;
    _26 = f403_put(_25, _3);
    _27 = _2;
    _32 = _6.f1;
    _30 = _6.f0;
    _32 = rt::Int::sub(_32, _27);
    _32 = rt::Int::sub(_32, 1usize);
    _36 = _30.cast::<T132_Slot>().wrapping_add(_27).cast::<u8>();
    _28 = _36;
    _29 = f404_put(_28, _4);
    return ();
}

/// `core::mem::forget_linear<std::collections::btree_map::row::Row<std::string::String, boy_core::input::Change>>`
#[inline]
pub unsafe fn f434_forget_linear(mut _0: T29_Row) -> () {
    let mut _1: ();
    _1 = ();
    return ();
}

/// `core::slot::impl-Slot-T-2::clear<boy_core::input::Change, impl boy_core::input::Change::impl-Drop>`
/// `core::slot::impl-Slot-T-2::clear<boy_core::anarchy::Player, impl boy_core::anarchy::Player::impl-Drop>`
/// `core::slot::impl-Slot-T-2::clear<u64, impl core::ops::impl-Drop-for-T<u64>>`
#[inline]
pub unsafe fn f435_clear(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: ();
    let mut _3: *mut u8;
    _1 = _0;
    _3 = _1;
    _2 = f88_drop(_3);
    return ();
}

/// `std::collections::btree_map::block::impl-Block-K-V::free<std::string::String, boy_core::input::Change>`
#[inline]
pub unsafe fn f436_free(mut _0: T30_Block, mut _1: usize, mut _2: usize) -> () {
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
    _8 = size_of::<T126_Slot>();
    _9 = size_of::<T132_Slot>();
    _4 = _3;
    _11 = _4.addr();
    _13 = size_of::<T12_String>();
    _12 = rt::Int::mul(_1, _13);
    _10 = rt::Int::sub(_11, _12);
    _5 = _4.with_addr(_10);
    _14 = size_of::<T12_String>();
    _15 = size_of::<T19_Change>();
    _16 = align_of::<T19_Change>();
    _6 = f526_block_size(_2, _14, _15, _16);
    _18 = align_of::<T12_String>();
    _19 = align_of::<T19_Change>();
    _17 = f384_alignment(_18, _19);
    _20 = f527_deallocate_bytes(_5, _6, _17);
    return ();
}

/// `std::collections::btree_map::by_key::impl-RawMap-K-V-2::remove_by<std::string::String, boy_core::anarchy::Player, impl std::string::String::impl-Drop, impl boy_core::anarchy::Player::impl-Drop, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<std::string::String, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<std::string::String, impl std::string::impl-Ord-for-String>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<std::string::String, impl std::string::impl-Ord-for-String>>>`
#[inline]
pub unsafe fn f437_remove_by(mut _0: *mut u8, mut _1: T30_Block) -> T148_Option {
    let mut _2: T148_Option;
    let mut _3: usize;
    let mut _4: *mut u8;
    let mut _5: T165_Result;
    let mut _6: T73_Position;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: bool;
    let mut _11: usize;
    let mut _12: T148_Option;
    let mut _13: *mut u8;
    let mut _14: T166_generated_6fd323230fcf4bdc;
    let mut _15: *mut u8;
    let mut _16: T33_Trend;
    let mut _17: usize;
    let mut _18: T148_Option;
    let mut _19: *mut u8;
    let mut _20: T33_Trend;
    let mut _21: T33_Trend;
    let mut _22: usize;
    let mut _23: bool;
    let mut _24: usize;
    let mut _25: usize;
    let mut _26: T148_Option;
    let mut _27: T60_generated_5515cc7a453fbe40;
    let mut _28: *mut u8;
    let mut _29: T60_generated_5515cc7a453fbe40;
    let mut _30: *mut u8;
    let mut _34: u32;
    _11 = _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().read();
    _10 = _11 == 0usize;
    if _10 {
        _12 = T148_Option::v0();
        return _12;
    }
    _13 = _0;
    _3 = f199_least_in_leaf(_13);
    _15 = _0;
    _16 = _0.wrapping_add(const { rt::pick(30, 50) }).cast::<T33_Trend>().read();
    _17 = _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().read();
    _14 = f529_find_mut(_15, _16, _17, _1);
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
        _18 = T148_Option::v0();
        return _18;
    }
    _19 = _4;
    _9 = f201_len(_19);
    _21 = _0.wrapping_add(const { rt::pick(30, 50) }).cast::<T33_Trend>().read();
    _22 = rt::Int::sub(_9, 1usize);
    _20 = f441_after(_21, _8, _22);
    _0.wrapping_add(const { rt::pick(30, 50) }).cast::<T33_Trend>().write(_20);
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
            _24 = f203_one_fewer(_25);
            _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().write(_24);
            _28 = _4;
            _27 = f530_remove(_28, _8);
            _26 = T148_Option::v1(_27);
            return _26;
        }
    }
    _30 = _0;
    _29 = f531_remove_at(_30, _6);
    _2 = T148_Option::v1(_29);
    return _2;
}

/// `std::collections::btree_map::by_key::find_mut<std::string::String, boy_core::anarchy::Player, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<std::string::String, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<std::string::String, impl std::string::impl-Ord-for-String>>>`
#[inline(always)]
pub unsafe fn f438_find_mut(mut _0: *mut u8, mut _1: T33_Trend, mut _2: usize, mut _3: T90_Box) -> T166_generated_6fd323230fcf4bdc {
    let mut _5: *mut u8;
    let mut _6: T99_Duration;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _11: T165_Result;
    let mut _12: *mut u8;
    let mut _13: usize;
    let mut _14: T166_generated_6fd323230fcf4bdc;
    let mut _15: *mut u8;
    let mut _16: T165_Result;
    let mut _17: T73_Position;
    let mut _18: T99_Duration;
    let mut _19: usize;
    let mut _20: usize;
    let mut _21: T166_generated_6fd323230fcf4bdc;
    let mut _22: *mut u8;
    let mut _23: T165_Result;
    let mut _24: T73_Position;
    let mut _25: *mut u8;
    let mut _26: *mut u8;
    let mut _27: T99_Duration;
    let mut _31: u32;
    _5 = _0;
    _6 = f350_root();
    'b0: {
        'l1: loop {
            _10 = _5.wrapping_add(const { rt::pick(12, 16) });
            _9 = f102_len(_10);
            _7 = _9 == 0usize;
            _12 = _5;
            _11 = f532_search_along(_12, _1, _2, _3);
            _31 = rt::Enum::variant_of(&_11);
            match _31 as u32 {
                0 => {
                    _13 = rt::field::<_, usize>(&_11, 0, const { rt::pick(4, 8) });
                    _15 = _5;
                    _16 = T165_Result::v0(_13);
                    _18 = _6;
                    _19 = rt::Int::add(_13, 1usize);
                    _17 = f458_after(_18, _19);
                    _14 = T166_generated_6fd323230fcf4bdc { f0: rt::non_null_field(_15), f1: _16, f2: _17, f3: _7 };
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
                _23 = T165_Result::v1(_8);
                _24 = f458_after(_6, _8);
                _21 = T166_generated_6fd323230fcf4bdc { f0: rt::non_null_field(_22), f1: _23, f2: _24, f3: true };
                return _21;
            }
            _26 = _5.wrapping_add(const { rt::pick(12, 16) });
            _25 = f289_at_mut(_26, _8);
            _5 = _25;
            _27 = f357_to_child(_6, _8);
            _6 = _27;
        }
    }
    rt::unreachable()
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::at_mut<std::string::String, boy_core::anarchy::Player>`
#[inline(always)]
pub unsafe fn f439_at_mut(mut _0: *mut u8, mut _1: usize) -> T93_generated_5515cc7a453fbe40 {
    let mut _2: T93_generated_5515cc7a453fbe40;
    let mut _3: T4_RefSlice;
    let mut _4: T4_RefSlice;
    let mut _5: T4_RefSlice;
    let mut _6: T96_generated_5515cc7a453fbe40;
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
    _6 = f534_slots_mut_by(_8, _9, _10, _11);
    _3 = _6.f0;
    _4 = _6.f1;
    _23 = _3.f1;
    _21 = _3.f0;
    _5 = T4_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
    _17 = _1;
    _23 = _5.f1;
    _21 = _5.f0;
    _23 = rt::Int::sub(_23, _17);
    _23 = rt::Int::sub(_23, 1usize);
    _27 = _21.cast::<T126_Slot>().wrapping_add(_17).cast::<u8>();
    _16 = _27;
    _15 = f405_get(_16);
    _19 = _1;
    _23 = _4.f1;
    _21 = _4.f0;
    _23 = rt::Int::sub(_23, _19);
    _23 = rt::Int::sub(_23, 1usize);
    _27 = _21.cast::<T178_Slot>().wrapping_add(_19).cast::<u8>();
    _20 = _27;
    _18 = f405_get(_20);
    _2 = T93_generated_5515cc7a453fbe40 { f0: rt::non_null_field(_15), f1: rt::non_null_field(_18) };
    return _2;
}

/// `core::mem::replace<boy_core::anarchy::Player>`
#[inline]
pub unsafe fn f440_replace(mut _0: *mut u8, mut _1: T61_Player) -> T61_Player {
    let mut _2: T61_Player;
    let mut _3: *mut u8;
    let mut _4: T61_Player;
    let mut _5: *mut u8;
    let mut _6: ();
    _3 = _0;
    _5 = _3;
    _4 = _5.cast::<T61_Player>().read();
    _3.cast::<T61_Player>().write(_1);
    _6 = ();
    _2 = _4;
    return _2;
}

/// `std::collections::btree_map::search::impl-Trend::after`
#[inline(always)]
pub unsafe fn f441_after(mut _0: T33_Trend, mut _1: usize, mut _2: usize) -> T33_Trend {
    let mut _3: T33_Trend;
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
    _3 = T33_Trend { f0: _4 };
    return _3;
}

/// `std::collections::btree_map::by_position::impl-RawMap-K-V::insert_at<std::string::String, boy_core::anarchy::Player>`
#[inline(never)]
pub unsafe fn f442_insert_at(mut _0: *mut u8, mut _1: T73_Position, mut _2: T60_generated_5515cc7a453fbe40) -> T73_Position {
    let mut _3: T73_Position;
    let mut _4: T73_Position;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _9: bool;
    let mut _10: bool;
    let mut _11: *mut u8;
    let mut _12: T73_Position;
    let mut _13: *mut u8;
    let mut _14: ();
    _7 = _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().read();
    _6 = f303_one_more(_7);
    _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().write(_6);
    _8 = _0;
    _4 = f536_insert_at(_8, _1, _2);
    _11 = _0;
    _10 = f396_is_too_full(_11);
    _9 = !_10;
    if _9 {
        _12 = _4;
        return _12;
    }
    _5 = f397_cut_for(_4);
    _13 = _0;
    _14 = f538_grow(_13, _5);
    _3 = f399_after_split(0usize, _5, _4);
    return _3;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::insert<std::string::String, boy_core::anarchy::Player>`
#[inline(always)]
pub unsafe fn f443_insert(mut _0: *mut u8, mut _1: usize, mut _2: T12_String, mut _3: T61_Player) -> () {
    let mut _4: usize;
    let mut _5: T4_RefSlice;
    let mut _6: T4_RefSlice;
    let mut _7: u16;
    let mut _8: bool;
    let mut _9: bool;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: T140_generated_7f443bcd057b90f4;
    let mut _15: T96_generated_5515cc7a453fbe40;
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
    _9 = f539_try_open(_10, _11, _12, _13, _4, _1);
    _8 = !_9;
    if _8 {
        _14 = f307_out_of_memory();
        rt::unreachable();
    }
    _21 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _18 = _21 as usize;
    _22 = _0.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _19 = _22 as usize;
    _23 = _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _20 = _23 as usize;
    _17 = _0;
    _15 = f534_slots_mut_by(_17, _18, _19, _20);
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
    _38 = _32.cast::<T126_Slot>().wrapping_add(_26).cast::<u8>();
    _27 = _38;
    _28 = f403_put(_27, _2);
    _29 = _1;
    _34 = _6.f1;
    _32 = _6.f0;
    _34 = rt::Int::sub(_34, _29);
    _34 = rt::Int::sub(_34, 1usize);
    _38 = _32.cast::<T178_Slot>().wrapping_add(_29).cast::<u8>();
    _30 = _38;
    _31 = f540_put(_30, _3);
    return ();
}

/// `std::collections::focus::find_in<std::collections::btree_map::sorted::Sorted<std::string::String, u64, impl std::string::impl-Ord-for-String>, std::string::String, u64, std::collections::btree_map::entry::impl-Sorted-K-V::entry::closure-1<std::string::String, u64, impl std::string::impl-Ord-for-String, impl std::string::String::impl-Drop, non_null, non_null>, impl std::collections::btree_map::entry::impl-Sorted-K-V::entry::closure-1::FnOnce<std::string::String, u64, impl std::string::impl-Ord-for-String, impl std::string::String::impl-Drop>>`
#[inline(always)]
pub unsafe fn f444_find_in(mut _0: *mut u8, mut _1: T93_generated_5515cc7a453fbe40) -> T137_Result {
    let mut _2: T137_Result;
    let mut _3: T139_Option;
    let mut _4: T93_generated_5515cc7a453fbe40;
    let mut _5: *mut u8;
    let mut _6: T30_Block;
    _4 = _1;
    _5 = _0;
    _6 = T30_Block { f0: rt::non_null_field(_5) };
    _3 = f541_call_once(_4, _6);
    _2 = f392_ok_or(_3, ());
    return _2;
}

/// `std::collections::btree_map::by_position::impl-RawMap-K-V::insert_at<std::string::String, u64>`
#[inline(never)]
pub unsafe fn f446_insert_at(mut _0: *mut u8, mut _1: T73_Position, mut _2: T145_generated_5515cc7a453fbe40) -> T73_Position {
    let mut _3: T73_Position;
    let mut _4: T73_Position;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _9: bool;
    let mut _10: bool;
    let mut _11: *mut u8;
    let mut _12: T73_Position;
    let mut _13: *mut u8;
    let mut _14: ();
    _7 = _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().read();
    _6 = f303_one_more(_7);
    _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().write(_6);
    _8 = _0;
    _4 = f543_insert_at(_8, _1, _2);
    _11 = _0;
    _10 = f396_is_too_full(_11);
    _9 = !_10;
    if _9 {
        _12 = _4;
        return _12;
    }
    _5 = f397_cut_for(_4);
    _13 = _0;
    _14 = f545_grow(_13, _5);
    _3 = f399_after_split(0usize, _5, _4);
    return _3;
}

/// `std::collections::btree_map::by_position::impl-RawMap-K-V::hold_at<std::string::String, u64>`
#[inline]
pub unsafe fn f447_hold_at(mut _0: *mut u8, mut _1: T73_Position) -> T139_Option {
    let mut _2: T139_Option;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = f546_hold_at(_3, _1);
    return _2;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::insert<std::string::String, u64>`
#[inline(always)]
pub unsafe fn f448_insert(mut _0: *mut u8, mut _1: usize, mut _2: T12_String, mut _3: u64) -> () {
    let mut _4: usize;
    let mut _5: T4_RefSlice;
    let mut _6: T4_RefSlice;
    let mut _7: u16;
    let mut _8: bool;
    let mut _9: bool;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: T140_generated_7f443bcd057b90f4;
    let mut _15: T96_generated_5515cc7a453fbe40;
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
    _9 = f547_try_open(_10, _11, _12, _13, _4, _1);
    _8 = !_9;
    if _8 {
        _14 = f307_out_of_memory();
        rt::unreachable();
    }
    _21 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _18 = _21 as usize;
    _22 = _0.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _19 = _22 as usize;
    _23 = _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _20 = _23 as usize;
    _17 = _0;
    _15 = f548_slots_mut_by(_17, _18, _19, _20);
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
    _38 = _32.cast::<T126_Slot>().wrapping_add(_26).cast::<u8>();
    _27 = _38;
    _28 = f403_put(_27, _2);
    _29 = _1;
    _34 = _6.f1;
    _32 = _6.f0;
    _34 = rt::Int::sub(_34, _29);
    _34 = rt::Int::sub(_34, 1usize);
    _38 = _32.cast::<T181_Slot>().wrapping_add(_29).cast::<u8>();
    _30 = _38;
    _31 = f549_put(_30, _3);
    return ();
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::at_mut<std::string::String, u64>`
#[inline(always)]
pub unsafe fn f449_at_mut(mut _0: *mut u8, mut _1: usize) -> T93_generated_5515cc7a453fbe40 {
    let mut _2: T93_generated_5515cc7a453fbe40;
    let mut _3: T4_RefSlice;
    let mut _4: T4_RefSlice;
    let mut _5: T4_RefSlice;
    let mut _6: T96_generated_5515cc7a453fbe40;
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
    _6 = f548_slots_mut_by(_8, _9, _10, _11);
    _3 = _6.f0;
    _4 = _6.f1;
    _23 = _3.f1;
    _21 = _3.f0;
    _5 = T4_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
    _17 = _1;
    _23 = _5.f1;
    _21 = _5.f0;
    _23 = rt::Int::sub(_23, _17);
    _23 = rt::Int::sub(_23, 1usize);
    _27 = _21.cast::<T126_Slot>().wrapping_add(_17).cast::<u8>();
    _16 = _27;
    _15 = f405_get(_16);
    _19 = _1;
    _23 = _4.f1;
    _21 = _4.f0;
    _23 = rt::Int::sub(_23, _19);
    _23 = rt::Int::sub(_23, 1usize);
    _27 = _21.cast::<T181_Slot>().wrapping_add(_19).cast::<u8>();
    _20 = _27;
    _18 = f405_get(_20);
    _2 = T93_generated_5515cc7a453fbe40 { f0: rt::non_null_field(_15), f1: rt::non_null_field(_18) };
    return _2;
}

/// `std::collections::btree_map::walks::impl-Drop-for-Remains-K-V::drop<std::string::String, boy_core::input::Change, impl std::string::String::impl-Drop, impl boy_core::input::Change::impl-Drop>`
pub unsafe fn f450_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: *mut u8;
    let mut _5: ();
    let mut _6: *mut u8;
    let mut _10: ();
    _1 = _0;
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _2 = f324_needs_drop();
                    if _2 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _3 = f324_needs_drop();
                if _3 {
                } else {
                    break 'b1;
                }
            }
            _4 = _1;
            _5 = f368_clear(_4);
            break 'b0;
        }
    }
    _6 = _0;
    _10 = f369_drop(_6);
    return ();
}

/// `std::collections::btree_map::methods::impl-RawMap-K-V-2::get_key_value<std::string::String, boy_core::anarchy::Player, impl std::string::impl-Ord-for-String, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<std::string::String, impl std::string::impl-Ord-for-String>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<std::string::String, impl std::string::impl-Ord-for-String>>`
#[inline]
pub unsafe fn f451_get_key_value(mut _0: *mut u8, mut _1: *mut u8) -> T92_Option {
    let mut _2: T92_Option;
    let mut _3: T30_Block;
    _3 = T30_Block { f0: rt::non_null_field(_1) };
    _2 = f551_get_by(_0, _3);
    return _2;
}

/// `std::collections::btree_map::position::impl-Position::join`
#[inline]
pub unsafe fn f453_join(mut _0: usize, mut _1: T73_Position) -> T73_Position {
    let mut _2: T73_Position;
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
    _2 = T73_Position { f0: _3 };
    return _2;
}

/// `std::collections::btree_map::position::impl-Path::first`
#[inline]
pub unsafe fn f454_first(mut _0: T99_Duration) -> T73_Position {
    let mut _1: T73_Position;
    let mut _2: u64;
    _2 = _0.f0;
    _1 = T73_Position { f0: _2 };
    return _1;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::keys<std::string::String, boy_core::anarchy::Player>`
#[inline(always)]
pub unsafe fn f455_keys(mut _0: *mut u8) -> T4_RefSlice {
    let mut _1: T4_RefSlice;
    let mut _2: T4_RefSlice;
    let mut _3: T4_RefSlice;
    let mut _4: T96_generated_5515cc7a453fbe40;
    let mut _5: *mut u8;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: u16;
    let mut _10: u16;
    let mut _11: u16;
    let mut _12: T4_RefSlice;
    let mut _13: T4_RefSlice;
    let mut _14: *mut u8;
    let mut _15: T4_RefSlice;
    let mut _16: usize;
    let mut _17: u16;
    let mut _18: T96_generated_5515cc7a453fbe40;
    let mut _19: *mut u8;
    let mut _21: usize;
    _5 = _0;
    _9 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _6 = _9 as usize;
    _10 = _0.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _7 = _10 as usize;
    _11 = _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _8 = _11 as usize;
    _4 = f552_slots(_5, _6, _7, _8);
    _3 = _4.f0;
    {
        let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
        _14 = (&raw mut storage).cast::<u8>();
        _15 = _3;
        _17 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
        _16 = _17 as usize;
        _18 = f553_split_at(_15, _16);
        _14.cast::<T96_generated_5515cc7a453fbe40>().write(_18);
        _21 = _14.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
        _19 = rt::non_null(_14.cast::<*mut u8>().read());
        _13 = T4_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
        _12 = f554_values(_13);
        _21 = _12.f1;
        _19 = _12.f0;
        _2 = T4_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
    }
    _21 = _2.f1;
    _19 = _2.f0;
    _1 = T4_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
    return _1;
}

/// `core::slice::impl-RefSlice-a-T::split_at<std::string::String>`
#[inline]
pub unsafe fn f456_split_at(mut _0: T4_RefSlice, mut _1: usize) -> T96_generated_5515cc7a453fbe40 {
    let mut _2: T96_generated_5515cc7a453fbe40;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: T4_RefSlice;
    let mut _7: T4_RefSlice;
    let mut _8: T4_RefSlice;
    let mut _9: T4_RefSlice;
    let mut _10: *mut u8;
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _14: usize;
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = f555_element(_3, _1);
    _7 = T4_RefSlice { f0: rt::non_null_field(_3), f1: _1 };
    _14 = _7.f1;
    _12 = _7.f0;
    _6 = T4_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
    _10 = _5;
    _11 = rt::Int::sub(_4, _1);
    _9 = T4_RefSlice { f0: rt::non_null_field(_10), f1: _11 };
    _14 = _9.f1;
    _12 = _9.f0;
    _8 = T4_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
    _2 = T96_generated_5515cc7a453fbe40 { f0: _6, f1: _8 };
    return _2;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::values<std::string::String, boy_core::anarchy::Player>`
#[inline(always)]
pub unsafe fn f457_values(mut _0: *mut u8) -> T4_RefSlice {
    let mut _1: T4_RefSlice;
    let mut _2: T4_RefSlice;
    let mut _3: T4_RefSlice;
    let mut _4: T96_generated_5515cc7a453fbe40;
    let mut _5: *mut u8;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: u16;
    let mut _10: u16;
    let mut _11: u16;
    let mut _12: T4_RefSlice;
    let mut _13: T4_RefSlice;
    let mut _14: *mut u8;
    let mut _15: T4_RefSlice;
    let mut _16: usize;
    let mut _17: u16;
    let mut _18: T96_generated_5515cc7a453fbe40;
    let mut _19: *mut u8;
    let mut _21: usize;
    _5 = _0;
    _9 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _6 = _9 as usize;
    _10 = _0.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _7 = _10 as usize;
    _11 = _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _8 = _11 as usize;
    _4 = f552_slots(_5, _6, _7, _8);
    _3 = _4.f1;
    {
        let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
        _14 = (&raw mut storage).cast::<u8>();
        _15 = _3;
        _17 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
        _16 = _17 as usize;
        _18 = f556_split_at(_15, _16);
        _14.cast::<T96_generated_5515cc7a453fbe40>().write(_18);
        _21 = _14.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
        _19 = rt::non_null(_14.cast::<*mut u8>().read());
        _13 = T4_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
        _12 = f557_values(_13);
        _21 = _12.f1;
        _19 = _12.f0;
        _2 = T4_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
    }
    _21 = _2.f1;
    _19 = _2.f0;
    _1 = T4_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
    return _1;
}

/// `std::collections::btree_map::position::impl-Path::after`
#[inline]
pub unsafe fn f458_after(mut _0: T99_Duration, mut _1: usize) -> T73_Position {
    let mut _2: T73_Position;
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
    _2 = T73_Position { f0: _3 };
    return _2;
}

/// `core::slice::views::empty_mut<std::string::String>`
#[inline]
pub unsafe fn f461_empty_mut() -> T4_RefSlice {
    let mut _0: T4_RefSlice;
    let mut _1: T4_RefSlice;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: T4_RefSlice;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _9: usize;
    _3 = core::ptr::without_provenance_mut::<u8>(0usize);
    _4 = align_of::<[T12_String; 0]>();
    _2 = _3.with_addr(_4);
    _6 = _2;
    _5 = T4_RefSlice { f0: rt::non_null_field(_6), f1: 0usize };
    _9 = _5.f1;
    _7 = _5.f0;
    _1 = T4_RefSlice { f0: rt::non_null_field(_7), f1: _9 };
    _9 = _1.f1;
    _7 = _1.f0;
    _0 = T4_RefSlice { f0: rt::non_null_field(_7), f1: _9 };
    return _0;
}

/// `core::slice::views::empty_mut<boy_core::anarchy::Player>`
#[inline]
pub unsafe fn f462_empty_mut() -> T4_RefSlice {
    let mut _0: T4_RefSlice;
    let mut _1: T4_RefSlice;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: T4_RefSlice;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _9: usize;
    _3 = core::ptr::without_provenance_mut::<u8>(0usize);
    _4 = align_of::<[T61_Player; 0]>();
    _2 = _3.with_addr(_4);
    _6 = _2;
    _5 = T4_RefSlice { f0: rt::non_null_field(_6), f1: 0usize };
    _9 = _5.f1;
    _7 = _5.f0;
    _1 = T4_RefSlice { f0: rt::non_null_field(_7), f1: _9 };
    _9 = _1.f1;
    _7 = _1.f0;
    _0 = T4_RefSlice { f0: rt::non_null_field(_7), f1: _9 };
    return _0;
}

/// `alloc::alloc::checked_size<u8>`
pub unsafe fn f463_checked_size(mut _0: usize) -> usize {
    let mut _1: usize;
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: T140_generated_7f443bcd057b90f4;
    let mut _5: usize;
    _3 = f558_max_count();
    _2 = _0 > _3;
    if _2 {
        _4 = f307_out_of_memory();
        rt::unreachable();
    }
    _5 = size_of::<u8>();
    _1 = rt::Int::mul(_0, _5);
    return _1;
}

/// `alloc::vec::buffer::make_room<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f464_make_room(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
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
        _8 = size_of::<u8>();
        _7 = f559_larger_capacity(_3, _4, _2, _8);
        _10 = rt::non_null(_0.cast::<*mut u8>().read());
        _9 = f560_grow_to(_1, _10, _4, _7);
        _0.cast::<*mut u8>().write(_9);
        _0.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().write(_7);
    }
    return ();
}

/// `core::slice::copying::copy_to_raw<u8>`
#[inline]
pub unsafe fn f465_copy_to_raw(mut _0: T4_RefSlice, mut _1: *mut u8) -> () {
    let mut _2: *mut u8;
    let mut _3: usize;
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: ();
    _2 = _0.f0;
    _3 = _0.f1;
    _4 = _2;
    _6 = size_of::<u8>();
    _5 = rt::Int::mul(_3, _6);
    _7 = rt::copy_bytes_nonoverlapping(_4, _1, _5);
    return ();
}

/// `alloc::vec::impl-DerefSliceMut-for-Vec-T-A::deref_mut<std::collections::btree_map::node::Node<std::string::String, boy_core::input::Change>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::impl-DerefSliceMut-for-Vec-T-A::deref_mut<std::collections::btree_map::node::Node<std::string::String, boy_core::anarchy::Player>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::impl-DerefSliceMut-for-Vec-T-A::deref_mut<std::collections::btree_map::node::Node<std::string::String, u64>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f467_deref_mut(mut _0: *mut u8) -> T4_RefSlice {
    let mut _1: T4_RefSlice;
    let mut _2: T4_RefSlice;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T4_RefSlice;
    let mut _6: T4_RefSlice;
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
    _6 = f561_from_raw_parts_mut(_7, _9);
    _12 = _6.f1;
    _10 = _6.f0;
    _5 = T4_RefSlice { f0: rt::non_null_field(_10), f1: _12 };
    _12 = _5.f1;
    _10 = _5.f0;
    _2 = T4_RefSlice { f0: rt::non_null_field(_10), f1: _12 };
    _12 = _2.f1;
    _10 = _2.f0;
    _1 = T4_RefSlice { f0: rt::non_null_field(_10), f1: _12 };
    return _1;
}

/// `alloc::vec::impl-Vec-T-A-2::truncate<std::collections::btree_map::node::Node<std::string::String, boy_core::input::Change>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl std::collections::btree_map::node::impl-Drop-for-Node-K-V<std::string::String, boy_core::input::Change, impl std::string::String::impl-Drop, impl boy_core::input::Change::impl-Drop>>`
pub unsafe fn f469_truncate(mut _0: *mut u8, mut _1: usize) -> () {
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
    _3 = f379_drops_nothing();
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
                _12 = f381_slot(_5, _6);
                _14 = _12;
                _13 = f369_drop(_14);
                _6 = rt::Int::add(_6, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<std::collections::btree_map::node::Node<std::string::String, boy_core::input::Change>, alloc::alloc::Global, impl std::collections::btree_map::node::impl-Drop-for-Node-K-V<std::string::String, boy_core::input::Change, impl std::string::String::impl-Drop, impl boy_core::input::Change::impl-Drop>, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f470_drop(mut _0: *mut u8) -> () {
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
    _4 = f469_truncate(_3, 0usize);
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
        _10 = f520_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(const { rt::pick(12, 24) });
        _14 = _5.cast::<T10_Global>().read();
        _12.cast::<T10_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(const { rt::pick(12, 24) });
    _19 = f88_drop(_15);
    return ();
}

/// `std::collections::btree_map::row::impl-Row-K-V::pop_first<std::string::String, boy_core::anarchy::Player>`
#[inline]
pub unsafe fn f474_pop_first(mut _0: *mut u8) -> T148_Option {
    let mut _1: T148_Option;
    let mut _2: usize;
    let mut _3: T4_RefSlice;
    let mut _4: T4_RefSlice;
    let mut _5: T60_generated_5515cc7a453fbe40;
    let mut _6: bool;
    let mut _7: u16;
    let mut _8: T148_Option;
    let mut _9: u16;
    let mut _10: T96_generated_5515cc7a453fbe40;
    let mut _12: *mut u8;
    let mut _13: usize;
    let mut _14: usize;
    let mut _15: u16;
    let mut _16: u16;
    let mut _17: T12_String;
    let mut _18: usize;
    let mut _19: *mut u8;
    let mut _20: T61_Player;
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
        _8 = T148_Option::v0();
        return _8;
    }
    _9 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _2 = _9 as usize;
    _15 = _0.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _13 = _15 as usize;
    _16 = _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _14 = _16 as usize;
    _12 = _0;
    _10 = f534_slots_mut_by(_12, _2, _13, _14);
    _3 = _10.f0;
    _4 = _10.f1;
    _18 = 0usize;
    _40 = _3.f1;
    _38 = _3.f0;
    _40 = rt::Int::sub(_40, _18);
    _40 = rt::Int::sub(_40, 1usize);
    _44 = _38.cast::<T126_Slot>().wrapping_add(_18).cast::<u8>();
    _19 = _44;
    _17 = f233_take(_19);
    _21 = 0usize;
    _40 = _4.f1;
    _38 = _4.f0;
    _40 = rt::Int::sub(_40, _21);
    _40 = rt::Int::sub(_40, 1usize);
    _44 = _38.cast::<T178_Slot>().wrapping_add(_21).cast::<u8>();
    _22 = _44;
    _20 = f564_take(_22);
    _5 = T60_generated_5515cc7a453fbe40 { f0: _17, f1: _20 };
    _25 = rt::Int::add(_2, 1usize);
    _24 = _0;
    _26 = f294_move_start(_24, _2, _25);
    _27 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _28 = rt::Int::add(_27, 1u16);
    _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().write(_28);
    _31 = _0;
    _34 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _32 = _34 as usize;
    _35 = _0.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _33 = _35 as usize;
    _30 = f566_shortcut(_31, _32, _33);
    _29 = rt::exact!(_30, usize, u16);
    _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().write(_29);
    _36 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
    _37 = rt::Int::sub(_36, 1u16);
    _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().write(_37);
    _1 = T148_Option::v1(_5);
    return _1;
}

/// `std::collections::btree_map::row::impl-Drop-for-Row-K-V::drop<std::string::String, boy_core::anarchy::Player, impl std::string::String::impl-Drop, impl boy_core::anarchy::Player::impl-Drop>`
#[inline]
pub unsafe fn f476_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: usize;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: bool;
    let mut _7: u16;
    let mut _8: T163_generated_2ddfb47c19085556;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: u16;
    let mut _13: u16;
    let mut _14: u16;
    let mut _15: *mut u8;
    let mut _16: T30_Block;
    let mut _17: T30_Block;
    let mut _18: u16;
    let mut _19: u16;
    let mut _20: u16;
    let mut _21: u16;
    let mut _22: T162_generated_6fd323230fcf4bdc;
    let mut _23: bool;
    let mut _24: bool;
    let mut _25: T4_RefSlice;
    let mut _26: T4_RefSlice;
    let mut _27: usize;
    let mut _28: T96_generated_5515cc7a453fbe40;
    let mut _29: *mut u8;
    let mut _30: bool;
    let mut _31: usize;
    let mut _32: *mut u8;
    let mut _33: ();
    let mut _34: usize;
    let mut _35: *mut u8;
    let mut _36: ();
    let mut _37: ();
    let mut _38: T30_Block;
    let mut _39: *mut u8;
    let mut _41: usize;
    let mut _43: ();
    let mut _45: *mut u8;
    _1 = _0;
    {
        let mut storage = core::mem::MaybeUninit::<T30_Block>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _7 = _1.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
        _6 = _7 == 0u16;
        if _6 {
            _39 = _0;
            _43 = f88_drop(_39);
            return ();
        }
        _12 = _1.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
        _9 = _12 as usize;
        _13 = _1.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
        _10 = _13 as usize;
        _14 = _1.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
        _11 = _14 as usize;
        _8 = T163_generated_2ddfb47c19085556 { f0: _9, f1: _10, f2: _11 };
        _2 = _8.f0;
        _3 = _8.f1;
        _4 = _8.f2;
        _15 = _1;
        _16 = f331_empty();
        _17 = f332_replace(_15, _16);
        _5.cast::<T30_Block>().write(_17);
        _22 = T162_generated_6fd323230fcf4bdc { f0: 0u16, f1: 0u16, f2: 0u16, f3: 0u16 };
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
                        _23 = f324_needs_drop();
                        if _23 {
                        } else {
                            break 'b3;
                        }
                        break 'b2;
                    }
                    _24 = f324_needs_drop();
                    if _24 {
                    } else {
                        break 'b1;
                    }
                }
                _29 = _5;
                _28 = f570_slots_mut(_29, _2, _4);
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
                            _45 = _39.cast::<T126_Slot>().wrapping_add(_31).cast::<u8>();
                            _32 = _45;
                            _33 = f325_clear(_32);
                            _34 = _27;
                            _41 = _26.f1;
                            _39 = _26.f0;
                            _41 = rt::Int::sub(_41, _34);
                            _41 = rt::Int::sub(_41, 1usize);
                            _45 = _39.cast::<T178_Slot>().wrapping_add(_34).cast::<u8>();
                            _35 = _45;
                            _36 = f435_clear(_35);
                            _27 = rt::Int::add(_27, 1usize);
                        } else {
                            break 'b4;
                        }
                    }
                }
                break 'b0;
            }
        }
        _38 = _5.cast::<T30_Block>().read();
        _37 = f572_free(_38, _2, _4);
    }
    _39 = _0;
    _43 = f88_drop(_39);
    return ();
}

/// `alloc::vec::impl-Vec-T-A-2::truncate<std::collections::btree_map::node::Node<std::string::String, boy_core::anarchy::Player>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl std::collections::btree_map::node::impl-Drop-for-Node-K-V<std::string::String, boy_core::anarchy::Player, impl std::string::String::impl-Drop, impl boy_core::anarchy::Player::impl-Drop>>`
pub unsafe fn f477_truncate(mut _0: *mut u8, mut _1: usize) -> () {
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
    _3 = f379_drops_nothing();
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
                _12 = f381_slot(_5, _6);
                _14 = _12;
                _13 = f372_drop(_14);
                _6 = rt::Int::add(_6, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<std::collections::btree_map::node::Node<std::string::String, boy_core::anarchy::Player>, alloc::alloc::Global, impl std::collections::btree_map::node::impl-Drop-for-Node-K-V<std::string::String, boy_core::anarchy::Player, impl std::string::String::impl-Drop, impl boy_core::anarchy::Player::impl-Drop>, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f478_drop(mut _0: *mut u8) -> () {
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
    _4 = f477_truncate(_3, 0usize);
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
        _10 = f520_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(const { rt::pick(12, 24) });
        _14 = _5.cast::<T10_Global>().read();
        _12.cast::<T10_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(const { rt::pick(12, 24) });
    _19 = f88_drop(_15);
    return ();
}

/// `std::collections::btree_map::row::impl-Row-K-V::pop_first<std::string::String, u64>`
#[inline]
pub unsafe fn f482_pop_first(mut _0: *mut u8) -> T146_Option {
    let mut _1: T146_Option;
    let mut _2: usize;
    let mut _3: T4_RefSlice;
    let mut _4: T4_RefSlice;
    let mut _5: T145_generated_5515cc7a453fbe40;
    let mut _6: bool;
    let mut _7: u16;
    let mut _8: T146_Option;
    let mut _9: u16;
    let mut _10: T96_generated_5515cc7a453fbe40;
    let mut _12: *mut u8;
    let mut _13: usize;
    let mut _14: usize;
    let mut _15: u16;
    let mut _16: u16;
    let mut _17: T12_String;
    let mut _18: usize;
    let mut _19: *mut u8;
    let mut _20: u64;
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
        _8 = T146_Option::v0();
        return _8;
    }
    _9 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _2 = _9 as usize;
    _15 = _0.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _13 = _15 as usize;
    _16 = _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _14 = _16 as usize;
    _12 = _0;
    _10 = f548_slots_mut_by(_12, _2, _13, _14);
    _3 = _10.f0;
    _4 = _10.f1;
    _18 = 0usize;
    _40 = _3.f1;
    _38 = _3.f0;
    _40 = rt::Int::sub(_40, _18);
    _40 = rt::Int::sub(_40, 1usize);
    _44 = _38.cast::<T126_Slot>().wrapping_add(_18).cast::<u8>();
    _19 = _44;
    _17 = f233_take(_19);
    _21 = 0usize;
    _40 = _4.f1;
    _38 = _4.f0;
    _40 = rt::Int::sub(_40, _21);
    _40 = rt::Int::sub(_40, 1usize);
    _44 = _38.cast::<T181_Slot>().wrapping_add(_21).cast::<u8>();
    _22 = _44;
    _20 = f576_take(_22);
    _5 = T145_generated_5515cc7a453fbe40 { f0: _17, f1: _20 };
    _25 = rt::Int::add(_2, 1usize);
    _24 = _0;
    _26 = f294_move_start(_24, _2, _25);
    _27 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _28 = rt::Int::add(_27, 1u16);
    _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().write(_28);
    _31 = _0;
    _34 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _32 = _34 as usize;
    _35 = _0.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _33 = _35 as usize;
    _30 = f578_shortcut(_31, _32, _33);
    _29 = rt::exact!(_30, usize, u16);
    _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().write(_29);
    _36 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
    _37 = rt::Int::sub(_36, 1u16);
    _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().write(_37);
    _1 = T146_Option::v1(_5);
    return _1;
}

/// `std::collections::btree_map::row::impl-Drop-for-Row-K-V::drop<std::string::String, u64, impl std::string::String::impl-Drop, impl core::ops::impl-Drop-for-T<u64>>`
#[inline]
pub unsafe fn f484_drop(mut _0: *mut u8) -> () {
    let mut _1: *mut u8;
    let mut _2: usize;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: bool;
    let mut _7: u16;
    let mut _8: T163_generated_2ddfb47c19085556;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: u16;
    let mut _13: u16;
    let mut _14: u16;
    let mut _15: *mut u8;
    let mut _16: T30_Block;
    let mut _17: T30_Block;
    let mut _18: u16;
    let mut _19: u16;
    let mut _20: u16;
    let mut _21: u16;
    let mut _22: T162_generated_6fd323230fcf4bdc;
    let mut _23: bool;
    let mut _24: bool;
    let mut _25: T4_RefSlice;
    let mut _26: T4_RefSlice;
    let mut _27: usize;
    let mut _28: T96_generated_5515cc7a453fbe40;
    let mut _29: *mut u8;
    let mut _30: bool;
    let mut _31: usize;
    let mut _32: *mut u8;
    let mut _33: ();
    let mut _34: usize;
    let mut _35: *mut u8;
    let mut _36: ();
    let mut _37: ();
    let mut _38: T30_Block;
    let mut _39: *mut u8;
    let mut _41: usize;
    let mut _43: ();
    let mut _45: *mut u8;
    _1 = _0;
    {
        let mut storage = core::mem::MaybeUninit::<T30_Block>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _7 = _1.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
        _6 = _7 == 0u16;
        if _6 {
            _39 = _0;
            _43 = f88_drop(_39);
            return ();
        }
        _12 = _1.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
        _9 = _12 as usize;
        _13 = _1.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
        _10 = _13 as usize;
        _14 = _1.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
        _11 = _14 as usize;
        _8 = T163_generated_2ddfb47c19085556 { f0: _9, f1: _10, f2: _11 };
        _2 = _8.f0;
        _3 = _8.f1;
        _4 = _8.f2;
        _15 = _1;
        _16 = f331_empty();
        _17 = f332_replace(_15, _16);
        _5.cast::<T30_Block>().write(_17);
        _22 = T162_generated_6fd323230fcf4bdc { f0: 0u16, f1: 0u16, f2: 0u16, f3: 0u16 };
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
                        _23 = f324_needs_drop();
                        if _23 {
                        } else {
                            break 'b3;
                        }
                        break 'b2;
                    }
                    _24 = f373_needs_drop();
                    if _24 {
                    } else {
                        break 'b1;
                    }
                }
                _29 = _5;
                _28 = f581_slots_mut(_29, _2, _4);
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
                            _45 = _39.cast::<T126_Slot>().wrapping_add(_31).cast::<u8>();
                            _32 = _45;
                            _33 = f325_clear(_32);
                            _34 = _27;
                            _41 = _26.f1;
                            _39 = _26.f0;
                            _41 = rt::Int::sub(_41, _34);
                            _41 = rt::Int::sub(_41, 1usize);
                            _45 = _39.cast::<T181_Slot>().wrapping_add(_34).cast::<u8>();
                            _35 = _45;
                            _36 = f435_clear(_35);
                            _27 = rt::Int::add(_27, 1usize);
                        } else {
                            break 'b4;
                        }
                    }
                }
                break 'b0;
            }
        }
        _38 = _5.cast::<T30_Block>().read();
        _37 = f583_free(_38, _2, _4);
    }
    _39 = _0;
    _43 = f88_drop(_39);
    return ();
}

/// `alloc::vec::impl-Vec-T-A-2::truncate<std::collections::btree_map::node::Node<std::string::String, u64>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global, impl std::collections::btree_map::node::impl-Drop-for-Node-K-V<std::string::String, u64, impl std::string::String::impl-Drop, impl core::ops::impl-Drop-for-T<u64>>>`
pub unsafe fn f485_truncate(mut _0: *mut u8, mut _1: usize) -> () {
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
    _3 = f379_drops_nothing();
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
                _12 = f381_slot(_5, _6);
                _14 = _12;
                _13 = f375_drop(_14);
                _6 = rt::Int::add(_6, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `alloc::vec::impl-Drop-for-Vec-T-A::drop<std::collections::btree_map::node::Node<std::string::String, u64>, alloc::alloc::Global, impl std::collections::btree_map::node::impl-Drop-for-Node-K-V<std::string::String, u64, impl std::string::String::impl-Drop, impl core::ops::impl-Drop-for-T<u64>>, impl alloc::alloc::impl-Allocator-for-Global, impl core::ops::impl-Drop-for-T<alloc::alloc::Global>>`
pub unsafe fn f486_drop(mut _0: *mut u8) -> () {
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
    _4 = f485_truncate(_3, 0usize);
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
        _10 = f520_deallocate_in(_8, _9, _11);
        _12 = _1.wrapping_add(const { rt::pick(12, 24) });
        _14 = _5.cast::<T10_Global>().read();
        _12.cast::<T10_Global>().write(_14);
        _13 = ();
    }
    _15 = _0.wrapping_add(const { rt::pick(12, 24) });
    _19 = f88_drop(_15);
    return ();
}

/// `core::cmp::blocks::has_in_lanes<u8, impl core::cmp::scalars::impl-InLanes-for-u8>`
#[inline]
pub unsafe fn f487_has_in_lanes(mut _0: T4_RefSlice, mut _1: *mut u8) -> bool {
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: T95_generated_5515cc7a453fbe40;
    let mut _6: usize;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: usize;
    let mut _10: bool;
    let mut _11: T4_RefSlice;
    let mut _12: usize;
    let mut _13: bool;
    let mut _14: bool;
    let mut _15: usize;
    let mut _16: u64;
    let mut _17: T4_RefSlice;
    let mut _18: usize;
    let mut _19: usize;
    let mut _20: bool;
    let mut _21: bool;
    let mut _22: usize;
    let mut _23: u64;
    let mut _24: T4_RefSlice;
    let mut _25: bool;
    let mut _26: bool;
    let mut _27: *mut u8;
    let mut _28: usize;
    let mut _29: *mut u8;
    let mut _31: usize;
    let mut _35: *mut u8;
    _6 = f97_len(_0);
    _5 = T95_generated_5515cc7a453fbe40 { f0: 0usize, f1: _6 };
    _3 = _5.f0;
    _4 = _5.f1;
    'b0: {
        'l1: loop {
            'b2: {
                'b3: {
                    _9 = rt::Int::sub(_4, _3);
                    _7 = 128usize <= _9;
                    if _7 {
                    } else {
                        break 'b3;
                    }
                    _31 = _0.f1;
                    _29 = _0.f0;
                    _11 = T4_RefSlice { f0: rt::non_null_field(_29), f1: _31 };
                    _12 = rt::Int::add(_3, 128usize);
                    _10 = f586_may_have(_11, _1, _12);
                    _8 = !_10;
                    if _8 {
                    } else {
                        break 'b3;
                    }
                    _3 = rt::Int::add(_3, 128usize);
                    break 'b2;
                }
                break 'b0;
            }
        }
    }
    'b4: {
        'l5: loop {
            'b6: {
                'b7: {
                    _15 = rt::Int::sub(_4, _3);
                    _13 = 16usize <= _15;
                    if _13 {
                    } else {
                        break 'b7;
                    }
                    _31 = _0.f1;
                    _29 = _0.f0;
                    _17 = T4_RefSlice { f0: rt::non_null_field(_29), f1: _31 };
                    _19 = _3;
                    _18 = rt::Int::add(_19, 16usize);
                    _16 = f587_marks_of_step(_17, _1, _18);
                    _14 = _16 == 0u64;
                    if _14 {
                    } else {
                        break 'b7;
                    }
                    _3 = rt::Int::add(_3, 16usize);
                    break 'b6;
                }
                break 'b4;
            }
        }
    }
    'b8: {
        'b9: {
            _22 = rt::Int::sub(_4, _3);
            _20 = _22 < 16usize;
            if _20 {
            } else {
                break 'b9;
            }
            _31 = _0.f1;
            _29 = _0.f0;
            _24 = T4_RefSlice { f0: rt::non_null_field(_29), f1: _31 };
            _23 = f587_marks_of_step(_24, _1, _4);
            _21 = _23 == 0u64;
            if _21 {
            } else {
                break 'b9;
            }
            return false;
        }
    }
    'b10: {
        'l11: loop {
            _25 = _3 < _4;
            if _25 {
                _28 = _3;
                _31 = _0.f1;
                _29 = _0.f0;
                _31 = rt::Int::sub(_31, _28);
                _31 = rt::Int::sub(_31, 1usize);
                _35 = _29.wrapping_add(_28);
                _27 = _35;
                _26 = f98_eq(_27, _1);
                if _26 {
                    return true;
                }
                _3 = rt::Int::add(_3, 1usize);
            } else {
                break 'b10;
            }
        }
    }
    _2 = false;
    return _2;
}

/// `global::extern-deallocate`
#[inline(always)]
pub unsafe fn f488_extern_deallocate(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> () {
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: ();
    _4 = S9_HEAP.get();
    _3 = _4;
    _5 = f589_deallocate(_3, _0, _1, _2);
    return ();
}

/// `std::collections::btree_map::node::impl-Node-K-V-2::is_sparse<std::string::String, boy_core::input::Change, impl std::string::String::impl-Drop, impl boy_core::input::Change::impl-Drop>`
/// `std::collections::btree_map::node::impl-Node-K-V-2::is_sparse<std::string::String, u64, impl std::string::String::impl-Drop, impl core::ops::impl-Drop-for-T<u64>>`
/// `std::collections::btree_map::node::impl-Node-K-V-2::is_sparse<std::string::String, boy_core::anarchy::Player, impl std::string::String::impl-Drop, impl boy_core::anarchy::Player::impl-Drop>`
#[inline]
pub unsafe fn f489_is_sparse(mut _0: *mut u8, mut _1: usize) -> bool {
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
            _5 = f102_len(_6);
            _3 = _1 < _5;
            if _3 {
            } else {
                break 'b1;
            }
            _10 = _0.wrapping_add(const { rt::pick(12, 16) });
            _9 = f289_at_mut(_10, _1);
            _8 = _9;
            _7 = f201_len(_8);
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

/// `std::collections::btree_map::node::impl-Node-K-V-2::refill<std::string::String, boy_core::input::Change, impl std::string::String::impl-Drop, impl boy_core::input::Change::impl-Drop>`
#[inline(never)]
pub unsafe fn f490_refill(mut _0: *mut u8, mut _1: usize) -> usize {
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
    _3 = f499_split_child(_6, _7, _9, 32usize);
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
    _12 = f591_merge_children(_11, _4);
    _2 = _4;
    return _2;
}

/// `alloc::vec::editing::impl-Vec-T-A::swap_remove<std::collections::btree_map::node::Node<std::string::String, boy_core::input::Change>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::editing::impl-Vec-T-A::swap_remove<std::collections::btree_map::node::Node<std::string::String, u64>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::editing::impl-Vec-T-A::swap_remove<std::collections::btree_map::node::Node<std::string::String, boy_core::anarchy::Player>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f491_swap_remove(mut _0: *mut u8, mut _1: usize, mut _2: T160_Location) -> T28_Node {
    let mut _3: T28_Node;
    let mut _4: usize;
    let mut _5: T28_Node;
    let mut _6: *mut u8;
    let mut _7: bool;
    let mut _8: T3_RefStr;
    let mut _9: *mut u8;
    let mut _10: T4_RefSlice;
    let mut _11: T140_generated_7f443bcd057b90f4;
    let mut _12: *mut u8;
    let mut _13: bool;
    let mut _14: usize;
    let mut _15: T28_Node;
    let mut _16: *mut u8;
    let mut _19: usize;
    _6 = _0;
    _4 = f102_len(_6);
    _7 = _4 <= _1;
    if _7 {
        _9 = S11_string_0.get();
        _19 = 19usize;
        _10 = T4_RefSlice { f0: rt::non_null_field(_9), f1: _19 };
        _8 = T3_RefStr { f0: _10 };
        _11 = f523_abort(_8, _2);
        rt::unreachable();
    }
    _12 = _0;
    _5 = f592_remove_last(_12);
    _14 = rt::Int::sub(_4, 1usize);
    _13 = _1 == _14;
    if _13 {
        _15 = _5;
        return _15;
    }
    _16 = _0;
    _3 = f593_replace(_16, _1, _5);
    return _3;
}

/// `std::collections::btree_map::block::has_shortcut`
#[inline(always)]
pub unsafe fn f492_has_shortcut(mut _0: usize, mut _1: usize) -> bool {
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
pub unsafe fn f493_distance(mut _0: usize, mut _1: usize, mut _2: usize, mut _3: usize, mut _4: usize) -> usize {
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
    _11 = f594_padding(_1, _2, _4);
    _8 = rt::Int::add(_9, _11);
    _12 = rt::Int::mul(_6, _3);
    _5 = rt::Int::add(_8, _12);
    return _5;
}

/// `std::collections::btree_map::raw::impl-RawMap-K-V-2::hold<std::string::String, boy_core::input::Change, impl std::string::impl-Ord-for-String>`
#[inline]
pub unsafe fn f495_hold(mut _0: *mut u8, mut _1: *mut u8, mut _2: *mut u8) -> T139_Option {
    let mut _3: T139_Option;
    let mut _5: *mut u8;
    let mut _6: T90_Box;
    let mut _7: T10_Global;
    let mut _8: *mut u8;
    _7 = T10_Global {  };
    _6 = T90_Box { f0: rt::non_null_field(_1), f1: _7 };
    _8 = _2;
    _5 = _0;
    _3 = f595_hold_by(_5, _6, _8);
    return _3;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::insert_seldom<std::string::String, boy_core::input::Change>`
#[inline(never)]
pub unsafe fn f497_insert_seldom(mut _0: *mut u8, mut _1: usize, mut _2: T18_generated_5515cc7a453fbe40) -> () {
    let mut _3: T12_String;
    let mut _4: T19_Change;
    let mut _5: *mut u8;
    let mut _6: ();
    _3 = _2.f0;
    _4 = _2.f1;
    _5 = _0;
    _6 = f304_insert(_5, _1, _3, _4);
    return ();
}

/// `core::num::unsigned::arithmetic::impl-usize::wrapping_add`
#[inline]
pub unsafe fn f498_wrapping_add(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize;
    _2 = _0.wrapping_add(_1);
    return _2;
}

/// `std::collections::btree_map::node::impl-Node-K-V::split_child<std::string::String, boy_core::input::Change>`
pub unsafe fn f499_split_child(mut _0: *mut u8, mut _1: usize, mut _2: usize, mut _3: usize) -> bool {
    let mut _4: bool;
    let mut _5: T18_generated_5515cc7a453fbe40;
    let mut _6: T28_Node;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: T188_Option;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _15: *mut u8;
    let mut _16: usize;
    let mut _17: T28_Node;
    let mut _18: ();
    let mut _19: T160_Location;
    let mut _23: u32;
    'b0: {
        'b1: {
            {
                let mut storage = core::mem::MaybeUninit::<T188_Option>::uninit();
                _7 = (&raw mut storage).cast::<u8>();
                _9 = _0.wrapping_add(const { rt::pick(12, 16) });
                _8 = f289_at_mut(_9, _1);
                _10 = _8;
                _11 = f596_split(_10, _2, _3);
                _7.cast::<T188_Option>().write(_11);
                _23 = <T188_Option as rt::Enum>::variant(_7, true);
                match _23 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b1;
                    }
                }
                _5 = _7.cast::<T18_generated_5515cc7a453fbe40>().read();
                _6 = _7.wrapping_add(const { rt::pick_layout(160, 176, 192) }).cast::<T28_Node>().read();
            }
            break 'b0;
        }
        return false;
    }
    _12 = _0;
    _13 = f497_insert_seldom(_12, _1, _5);
    _16 = rt::Int::add(_1, 1usize);
    _17 = _6;
    _15 = _0.wrapping_add(const { rt::pick(12, 16) });
    _19 = T160_Location::v0();
    _18 = f597_insert(_15, _16, _17, _19);
    _4 = true;
    return _4;
}

/// `std::collections::btree_map::position::impl-Node-K-V::first_leaf<std::string::String, boy_core::input::Change>`
/// `std::collections::btree_map::position::impl-Node-K-V::first_leaf<std::string::String, boy_core::anarchy::Player>`
/// `std::collections::btree_map::position::impl-Node-K-V::first_leaf<std::string::String, u64>`
pub unsafe fn f500_first_leaf(mut _0: *mut u8) -> T167_generated_5515cc7a453fbe40 {
    let mut _1: T167_generated_5515cc7a453fbe40;
    let mut _2: *mut u8;
    let mut _3: T99_Duration;
    let mut _4: T167_generated_5515cc7a453fbe40;
    let mut _5: T99_Duration;
    let mut _6: T190_Option;
    let mut _7: T167_generated_5515cc7a453fbe40;
    let mut _8: *mut u8;
    let mut _9: T99_Duration;
    let mut _10: T99_Duration;
    let mut _14: u32;
    _5 = f350_root();
    _4 = T167_generated_5515cc7a453fbe40 { f0: rt::non_null_field(_0), f1: _5 };
    _2 = _4.f0;
    _3 = _4.f1;
    'b0: {
        'l1: loop {
            'b2: {
                'b3: {
                    _6 = f598_child(_2, _3, 0usize);
                    _14 = rt::Enum::variant_of(&_6);
                    match _14 as u32 {
                        1 => {
                        }
                        _ => {
                            break 'b3;
                        }
                    }
                    _7 = rt::field::<_, T167_generated_5515cc7a453fbe40>(&_6, 1, 0);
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
    _1 = T167_generated_5515cc7a453fbe40 { f0: rt::non_null_field(_2), f1: _3 };
    return _1;
}

/// `std::collections::btree_map::position::impl-Path::is_longest`
#[inline]
pub unsafe fn f501_is_longest(mut _0: T99_Duration) -> bool {
    let mut _1: bool;
    let mut _2: u32;
    _2 = _0.f1;
    _1 = _2 < 6u32;
    return _1;
}

/// `core::mem::replace<std::collections::btree_map::row::Row<std::string::String, boy_core::input::Change>>`
/// `core::mem::replace<std::collections::btree_map::row::Row<std::string::String, boy_core::anarchy::Player>>`
/// `core::mem::replace<std::collections::btree_map::row::Row<std::string::String, u64>>`
#[inline]
pub unsafe fn f502_replace(mut _0: *mut u8, mut _1: T29_Row) -> T29_Row {
    let mut _2: T29_Row;
    let mut _3: *mut u8;
    let mut _4: T29_Row;
    let mut _5: *mut u8;
    let mut _6: ();
    _3 = _0;
    _5 = _3;
    _4 = _5.cast::<T29_Row>().read();
    _3.cast::<T29_Row>().write(_1);
    _6 = ();
    _2 = _4;
    return _2;
}

/// `core::mem::replace<alloc::vec::Vec<std::collections::btree_map::node::Node<std::string::String, boy_core::input::Change>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>>`
/// `core::mem::replace<alloc::vec::Vec<std::collections::btree_map::node::Node<std::string::String, boy_core::anarchy::Player>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>>`
/// `core::mem::replace<alloc::vec::Vec<std::collections::btree_map::node::Node<std::string::String, u64>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>>`
#[inline]
pub unsafe fn f503_replace(mut _0: *mut u8, mut _1: T8_Vec) -> T8_Vec {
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

/// `alloc::vec::impl-Vec-T-A::push<std::collections::btree_map::node::Node<std::string::String, boy_core::input::Change>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::impl-Vec-T-A::push<std::collections::btree_map::node::Node<std::string::String, boy_core::anarchy::Player>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::impl-Vec-T-A::push<std::collections::btree_map::node::Node<std::string::String, u64>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f504_push(mut _0: *mut u8, mut _1: T28_Node) -> () {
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
        _8 = size_of::<T28_Node>();
        _7 = f130_doubled(_4, _8);
        _10 = _0.wrapping_add(const { rt::pick(12, 24) });
        _11 = rt::non_null(_2.cast::<*mut u8>().read());
        _9 = f599_grow_to(_10, _11, _4, _7);
        _2.cast::<*mut u8>().write(_9);
        _2.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().write(_7);
    }
    _13 = rt::non_null(_2.cast::<*mut u8>().read());
    _12 = f381_slot(_13, _4);
    _12.cast::<T28_Node>().write(_1);
    _14 = ();
    _15 = rt::Int::add(_4, 1usize);
    _2.wrapping_add(const { rt::pick(8, 16) }).cast::<usize>().write(_15);
    return ();
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::hold<std::string::String, boy_core::input::Change>`
#[inline(always)]
pub unsafe fn f505_hold(mut _0: *mut u8, mut _1: usize) -> T135_generated_5515cc7a453fbe40 {
    let mut _2: T135_generated_5515cc7a453fbe40;
    let mut _3: T4_RefSlice;
    let mut _4: T4_RefSlice;
    let mut _5: T96_generated_5515cc7a453fbe40;
    let mut _7: *mut u8;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: u16;
    let mut _12: u16;
    let mut _13: u16;
    let mut _14: T30_Block;
    let mut _15: *mut u8;
    let mut _16: usize;
    let mut _17: *mut u8;
    let mut _18: *mut u8;
    let mut _19: usize;
    let mut _20: *mut u8;
    let mut _21: *mut u8;
    let mut _23: usize;
    let mut _27: *mut u8;
    _11 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _8 = _11 as usize;
    _12 = _0.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _9 = _12 as usize;
    _13 = _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _10 = _13 as usize;
    _7 = _0;
    _5 = f292_slots_mut_by(_7, _8, _9, _10);
    _3 = _5.f0;
    _4 = _5.f1;
    _16 = _1;
    _23 = _3.f1;
    _21 = _3.f0;
    _23 = rt::Int::sub(_23, _16);
    _23 = rt::Int::sub(_23, 1usize);
    _27 = _21.cast::<T126_Slot>().wrapping_add(_16).cast::<u8>();
    _17 = _27;
    _15 = f405_get(_17);
    _14 = f601_new(_15);
    _19 = _1;
    _23 = _4.f1;
    _21 = _4.f0;
    _23 = rt::Int::sub(_23, _19);
    _23 = rt::Int::sub(_23, 1usize);
    _27 = _21.cast::<T132_Slot>().wrapping_add(_19).cast::<u8>();
    _20 = _27;
    _18 = f405_get(_20);
    _2 = T135_generated_5515cc7a453fbe40 { f0: _14, f1: rt::non_null_field(_18) };
    return _2;
}

/// `std::collections::btree_map::shifting::is_light<std::string::String, boy_core::input::Change>`
#[inline(always)]
pub unsafe fn f506_is_light() -> bool {
    let mut _0: bool;
    let mut _1: usize;
    let mut _2: usize;
    let mut _3: usize;
    _2 = f602_size_of();
    _3 = f603_size_of();
    _1 = f498_wrapping_add(_2, _3);
    _0 = _1 <= 16usize;
    return _0;
}

/// `std::collections::btree_map::room::try_reserve<std::string::String, boy_core::input::Change>`
#[inline(always)]
pub unsafe fn f507_try_reserve(mut _0: *mut u8, mut _1: *mut u8, mut _2: *mut u8, mut _3: *mut u8, mut _4: usize, mut _5: usize) -> bool {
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
    let mut _22: T1_Wake;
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
    _22 = T1_Wake::v0();
    _15 = _0;
    _17 = _1;
    _19 = _2;
    _21 = _3;
    _6 = f604_try_make_room(_15, _17, _19, _21, _4, _5, _22);
    return _6;
}

/// `std::collections::btree_map::room::try_shift<std::string::String, boy_core::input::Change>`
#[inline(always)]
pub unsafe fn f508_try_shift(mut _0: *mut u8, mut _1: *mut u8, mut _2: *mut u8, mut _3: *mut u8, mut _4: usize, mut _5: usize) -> bool {
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: T4_RefSlice;
    let mut _10: T4_RefSlice;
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
    let mut _27: T1_Wake;
    let mut _29: *mut u8;
    let mut _31: *mut u8;
    let mut _32: usize;
    let mut _33: *mut u8;
    let mut _34: ();
    let mut _35: u16;
    let mut _36: bool;
    let mut _37: T1_Wake;
    let mut _38: bool;
    let mut _39: bool;
    let mut _40: bool;
    let mut _42: *mut u8;
    let mut _44: *mut u8;
    let mut _46: *mut u8;
    let mut _47: *mut u8;
    let mut _48: T1_Wake;
    let mut _49: T96_generated_5515cc7a453fbe40;
    let mut _51: *mut u8;
    let mut _52: usize;
    let mut _53: usize;
    let mut _54: usize;
    let mut _55: u16;
    let mut _56: u16;
    let mut _57: u16;
    let mut _59: T4_RefSlice;
    let mut _60: T4_RefSlice;
    let mut _61: ();
    let mut _62: *mut u8;
    let mut _64: usize;
    _11 = _1.cast::<u16>().read();
    _7 = _11 as usize;
    _14 = _2.cast::<u16>().read();
    _13 = _14 as usize;
    _12 = rt::Int::sub(_13, _7);
    _8 = rt::Int::sub(_12, _4);
    _15 = f605_opens_front(_5, _4, _7, _8);
    if _15 {
        'b0: {
            'b1: {
                _16 = _7 == 0usize;
                if _16 {
                } else {
                    break 'b1;
                }
                _27 = T1_Wake::v1();
                _20 = _0;
                _22 = _1;
                _24 = _2;
                _26 = _3;
                _18 = f604_try_make_room(_20, _22, _24, _26, _4, 1usize, _27);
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
        _34 = f606_open_front(_29, _31, _32, _33, _4, _5);
        return true;
    }
    _36 = _8 == 0usize;
    if _36 {
        _38 = f607_is_two_sided(_4);
        if _38 {
            _37 = T1_Wake::v2();
        } else {
            _37 = T1_Wake::v0();
        }
        _47 = _3;
        _48 = _37;
        _42 = _0;
        _44 = _1;
        _46 = _2;
        _40 = f604_try_make_room(_42, _44, _46, _47, _4, 1usize, _48);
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
    _49 = f292_slots_mut_by(_51, _52, _53, _54);
    _9 = _49.f0;
    _10 = _49.f1;
    _64 = _10.f1;
    _62 = _10.f0;
    _60 = T4_RefSlice { f0: rt::non_null_field(_62), f1: _64 };
    _64 = _9.f1;
    _62 = _9.f0;
    _59 = T4_RefSlice { f0: rt::non_null_field(_62), f1: _64 };
    _61 = f608_open(_59, _60, _5, _4);
    _6 = true;
    return _6;
}

/// `boy_core::__default_allocator::HEAP`
pub static S9_HEAP: rt::Static<T10_Global> = rt::Static::new(unsafe { T10_Global {  } });

/// `heap::alloc::impl-Allocator-for-Heap::allocate`
pub unsafe fn f509_allocate(_: *mut u8, a: usize, b: usize, ) -> T141_Result {
    let block = rt::allocate(a, b, false);
    if block.is_null() { T141_Result::v1(rt::zeroed()) } else { T141_Result::v0(block) }
}

/// `alloc::alloc::resize`
#[inline]
pub unsafe fn f510_resize(mut _0: *mut u8, mut _1: usize, mut _2: usize, mut _3: usize) -> T141_Result {
    let mut _4: T141_Result;
    let mut _5: bool;
    let mut _6: T141_Result;
    _5 = _1 == 0usize;
    if _5 {
        _6 = f308_take(_2, _3);
        return _6;
    }
    _4 = f609_extern_reallocate(_0, _1, _2, _3);
    return _4;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::keys<std::string::String, u64>`
#[inline(always)]
pub unsafe fn f512_keys(mut _0: *mut u8) -> T4_RefSlice {
    let mut _1: T4_RefSlice;
    let mut _2: T4_RefSlice;
    let mut _3: T4_RefSlice;
    let mut _4: T96_generated_5515cc7a453fbe40;
    let mut _5: *mut u8;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: u16;
    let mut _10: u16;
    let mut _11: u16;
    let mut _12: T4_RefSlice;
    let mut _13: T4_RefSlice;
    let mut _14: *mut u8;
    let mut _15: T4_RefSlice;
    let mut _16: usize;
    let mut _17: u16;
    let mut _18: T96_generated_5515cc7a453fbe40;
    let mut _19: *mut u8;
    let mut _21: usize;
    _5 = _0;
    _9 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _6 = _9 as usize;
    _10 = _0.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _7 = _10 as usize;
    _11 = _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _8 = _11 as usize;
    _4 = f610_slots(_5, _6, _7, _8);
    _3 = _4.f0;
    {
        let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
        _14 = (&raw mut storage).cast::<u8>();
        _15 = _3;
        _17 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
        _16 = _17 as usize;
        _18 = f553_split_at(_15, _16);
        _14.cast::<T96_generated_5515cc7a453fbe40>().write(_18);
        _21 = _14.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
        _19 = rt::non_null(_14.cast::<*mut u8>().read());
        _13 = T4_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
        _12 = f554_values(_13);
        _21 = _12.f1;
        _19 = _12.f0;
        _2 = T4_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
    }
    _21 = _2.f1;
    _19 = _2.f0;
    _1 = T4_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
    return _1;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::values<std::string::String, u64>`
#[inline(always)]
pub unsafe fn f513_values(mut _0: *mut u8) -> T4_RefSlice {
    let mut _1: T4_RefSlice;
    let mut _2: T4_RefSlice;
    let mut _3: T4_RefSlice;
    let mut _4: T96_generated_5515cc7a453fbe40;
    let mut _5: *mut u8;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: u16;
    let mut _10: u16;
    let mut _11: u16;
    let mut _12: T4_RefSlice;
    let mut _13: T4_RefSlice;
    let mut _14: *mut u8;
    let mut _15: T4_RefSlice;
    let mut _16: usize;
    let mut _17: u16;
    let mut _18: T96_generated_5515cc7a453fbe40;
    let mut _19: *mut u8;
    let mut _21: usize;
    _5 = _0;
    _9 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _6 = _9 as usize;
    _10 = _0.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _7 = _10 as usize;
    _11 = _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _8 = _11 as usize;
    _4 = f610_slots(_5, _6, _7, _8);
    _3 = _4.f1;
    {
        let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
        _14 = (&raw mut storage).cast::<u8>();
        _15 = _3;
        _17 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
        _16 = _17 as usize;
        _18 = f611_split_at(_15, _16);
        _14.cast::<T96_generated_5515cc7a453fbe40>().write(_18);
        _21 = _14.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
        _19 = rt::non_null(_14.cast::<*mut u8>().read());
        _13 = T4_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
        _12 = f612_values(_13);
        _21 = _12.f1;
        _19 = _12.f0;
        _2 = T4_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
    }
    _21 = _2.f1;
    _19 = _2.f0;
    _1 = T4_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
    return _1;
}

/// `core::slice::views::empty_mut<u64>`
#[inline]
pub unsafe fn f515_empty_mut() -> T4_RefSlice {
    let mut _0: T4_RefSlice;
    let mut _1: T4_RefSlice;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: T4_RefSlice;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _9: usize;
    _3 = core::ptr::without_provenance_mut::<u8>(0usize);
    _4 = align_of::<[u64; 0]>();
    _2 = _3.with_addr(_4);
    _6 = _2;
    _5 = T4_RefSlice { f0: rt::non_null_field(_6), f1: 0usize };
    _9 = _5.f1;
    _7 = _5.f0;
    _1 = T4_RefSlice { f0: rt::non_null_field(_7), f1: _9 };
    _9 = _1.f1;
    _7 = _1.f0;
    _0 = T4_RefSlice { f0: rt::non_null_field(_7), f1: _9 };
    return _0;
}

/// `std::collections::btree_map::by_key::find_mut<std::string::String, u64, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<std::string::String, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<std::string::String, impl std::string::impl-Ord-for-String>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<std::string::String, impl std::string::impl-Ord-for-String>>>`
#[inline(always)]
pub unsafe fn f517_find_mut(mut _0: *mut u8, mut _1: T33_Trend, mut _2: usize, mut _3: T30_Block) -> T166_generated_6fd323230fcf4bdc {
    let mut _5: *mut u8;
    let mut _6: T99_Duration;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _11: T165_Result;
    let mut _12: *mut u8;
    let mut _13: usize;
    let mut _14: T166_generated_6fd323230fcf4bdc;
    let mut _15: *mut u8;
    let mut _16: T165_Result;
    let mut _17: T73_Position;
    let mut _18: T99_Duration;
    let mut _19: usize;
    let mut _20: usize;
    let mut _21: T166_generated_6fd323230fcf4bdc;
    let mut _22: *mut u8;
    let mut _23: T165_Result;
    let mut _24: T73_Position;
    let mut _25: *mut u8;
    let mut _26: *mut u8;
    let mut _27: T99_Duration;
    let mut _31: u32;
    _5 = _0;
    _6 = f350_root();
    'b0: {
        'l1: loop {
            _10 = _5.wrapping_add(const { rt::pick(12, 16) });
            _9 = f102_len(_10);
            _7 = _9 == 0usize;
            _12 = _5;
            _11 = f613_search_along(_12, _1, _2, _3);
            _31 = rt::Enum::variant_of(&_11);
            match _31 as u32 {
                0 => {
                    _13 = rt::field::<_, usize>(&_11, 0, const { rt::pick(4, 8) });
                    _15 = _5;
                    _16 = T165_Result::v0(_13);
                    _18 = _6;
                    _19 = rt::Int::add(_13, 1usize);
                    _17 = f458_after(_18, _19);
                    _14 = T166_generated_6fd323230fcf4bdc { f0: rt::non_null_field(_15), f1: _16, f2: _17, f3: _7 };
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
                _23 = T165_Result::v1(_8);
                _24 = f458_after(_6, _8);
                _21 = T166_generated_6fd323230fcf4bdc { f0: rt::non_null_field(_22), f1: _23, f2: _24, f3: true };
                return _21;
            }
            _26 = _5.wrapping_add(const { rt::pick(12, 16) });
            _25 = f289_at_mut(_26, _8);
            _5 = _25;
            _27 = f357_to_child(_6, _8);
            _6 = _27;
        }
    }
    rt::unreachable()
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::remove<std::string::String, u64>`
#[inline(always)]
pub unsafe fn f518_remove(mut _0: *mut u8, mut _1: usize) -> T145_generated_5515cc7a453fbe40 {
    let mut _2: T145_generated_5515cc7a453fbe40;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: T4_RefSlice;
    let mut _6: T4_RefSlice;
    let mut _7: T12_String;
    let mut _8: u64;
    let mut _9: T95_generated_5515cc7a453fbe40;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: u16;
    let mut _14: u16;
    let mut _15: T96_generated_5515cc7a453fbe40;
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
    _9 = T95_generated_5515cc7a453fbe40 { f0: _10, f1: _11 };
    _3 = _9.f0;
    _4 = _9.f1;
    _20 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _18 = _20 as usize;
    _21 = _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _19 = _21 as usize;
    _17 = _0;
    _15 = f548_slots_mut_by(_17, _18, _3, _19);
    _5 = _15.f0;
    _6 = _15.f1;
    _22 = _1;
    _34 = _5.f1;
    _32 = _5.f0;
    _34 = rt::Int::sub(_34, _22);
    _34 = rt::Int::sub(_34, 1usize);
    _38 = _32.cast::<T126_Slot>().wrapping_add(_22).cast::<u8>();
    _23 = _38;
    _7 = f233_take(_23);
    _24 = _1;
    _34 = _6.f1;
    _32 = _6.f0;
    _34 = rt::Int::sub(_34, _24);
    _34 = rt::Int::sub(_34, 1usize);
    _38 = _32.cast::<T181_Slot>().wrapping_add(_24).cast::<u8>();
    _25 = _38;
    _8 = f576_take(_25);
    _26 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
    _27 = rt::Int::sub(_26, 1u16);
    _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().write(_27);
    _28 = _0;
    _29 = _0.wrapping_add(const { rt::pick(6, 10) });
    _30 = _0.wrapping_add(const { rt::pick(10, 14) });
    _31 = f614_close(_28, _29, _3, _30, _4, _1);
    _2 = T145_generated_5515cc7a453fbe40 { f0: _7, f1: _8 };
    return _2;
}

/// `std::collections::btree_map::by_position::impl-RawMap-K-V-2::remove_at<std::string::String, u64, impl std::string::String::impl-Drop, impl core::ops::impl-Drop-for-T<u64>>`
pub unsafe fn f519_remove_at(mut _0: *mut u8, mut _1: T73_Position) -> T145_generated_5515cc7a453fbe40 {
    let mut _2: T145_generated_5515cc7a453fbe40;
    let mut _3: T145_generated_5515cc7a453fbe40;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: ();
    _4 = _0;
    _3 = f615_remove_at(_4, _1);
    _5 = _0;
    _6 = _0.wrapping_add(const { rt::pick(24, 40) });
    _7 = f616_lose_one(_5, _6);
    _2 = _3;
    return _2;
}

/// `alloc::vec::buffer::deallocate_in<std::collections::btree_map::node::Node<std::string::String, boy_core::input::Change>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::buffer::deallocate_in<std::collections::btree_map::node::Node<std::string::String, boy_core::anarchy::Player>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::buffer::deallocate_in<std::collections::btree_map::node::Node<std::string::String, u64>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f520_deallocate_in(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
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
    _5 = size_of::<T28_Node>();
    _3 = rt::Int::mul(_2, _5);
    _6 = _1;
    _7 = align_of::<T28_Node>();
    _8 = f281_deallocate(_0, _6, _3, _7);
    return ();
}

/// `alloc::alloc::allocate_one<std::collections::btree_map::walks::Remains<std::string::String, boy_core::input::Change>>`
pub unsafe fn f521_allocate_one() -> *mut u8 {
    let mut _0: *mut u8;
    let mut _1: *mut u8;
    let mut _2: usize;
    let mut _3: usize;
    _2 = size_of::<T159_Remains>();
    _3 = align_of::<T159_Remains>();
    _1 = f211_allocate_bytes(_2, _3);
    _0 = _1;
    return _0;
}

/// `core::mem::swap<std::collections::btree_map::row::Row<std::string::String, boy_core::input::Change>>`
pub unsafe fn f522_swap(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: bool;
    let mut _6: ();
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: ();
    _2 = _0;
    _3 = _1;
    _4 = size_of::<T29_Row>();
    _5 = _4 <= 128usize;
    if _5 {
        _6 = f617_swap_values(_2, _3);
    } else {
        _7 = _2;
        _8 = _3;
        _9 = f338_swap_bytes(_7, _8, _4);
    }
    return ();
}

/// `alloc::vec::editing::impl-Vec-T-A::remove::string-0`
pub static S10_string_0: rt::Static<[u8; 19]> = rt::Static::new(unsafe { *b"index out of bounds" });

/// `core::panicking::abort`
#[inline(never)]
pub unsafe fn f523_abort(mut _0: T3_RefStr, mut _1: T160_Location) -> T140_generated_7f443bcd057b90f4 {
    let mut _2: T140_generated_7f443bcd057b90f4;
    let mut _3: T3_RefStr;
    let mut _4: T4_RefSlice;
    let mut _5: T4_RefSlice;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T160_Location;
    let mut _11: T196_LocationText;
    let mut _12: *mut u8;
    let mut _14: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T196_LocationText>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T160_Location>::uninit();
            _9 = (&raw mut storage).cast::<u8>();
            _3 = _0;
            _10 = f618_aborting_caller(_1);
            _9.cast::<T160_Location>().write(_10);
            _8 = _9;
            _11 = f619_text(_8);
            _7.cast::<T196_LocationText>().write(_11);
            _6 = _7;
            _5 = f620_as_bytes(_6);
            _14 = _5.f1;
            _12 = _5.f0;
            _4 = T4_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _2 = f621_abort_at(_3, _4);
        }
    }
    return _2;
}

/// `alloc::vec::shifting::impl-Vec-T-A::remove_at<std::collections::btree_map::node::Node<std::string::String, boy_core::input::Change>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::shifting::impl-Vec-T-A::remove_at<std::collections::btree_map::node::Node<std::string::String, u64>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::shifting::impl-Vec-T-A::remove_at<std::collections::btree_map::node::Node<std::string::String, boy_core::anarchy::Player>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f524_remove_at(mut _0: *mut u8, mut _1: usize) -> T28_Node {
    let mut _2: T28_Node;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: T28_Node;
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
    _6 = f381_slot(_9, _1);
    _10 = _6;
    _7 = _10.cast::<T28_Node>().read();
    _13 = rt::non_null(_3.cast::<*mut u8>().read());
    _14 = rt::Int::add(_1, 1usize);
    _12 = f381_slot(_13, _14);
    _11 = _12;
    _15 = rt::Int::sub(_5, _1);
    _16 = f622_copy(_11, _6, _15);
    _3.wrapping_add(const { rt::pick(8, 16) }).cast::<usize>().write(_5);
    _2 = _7;
    return _2;
}

/// `std::collections::btree_map::room::reserve<std::string::String, boy_core::input::Change>`
#[inline(always)]
pub unsafe fn f525_reserve(mut _0: *mut u8, mut _1: *mut u8, mut _2: *mut u8, mut _3: *mut u8, mut _4: usize, mut _5: usize) -> () {
    let mut _6: bool;
    let mut _7: bool;
    let mut _9: *mut u8;
    let mut _11: *mut u8;
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    let mut _15: T140_generated_7f443bcd057b90f4;
    _14 = _3;
    _9 = _0;
    _11 = _1;
    _13 = _2;
    _7 = f507_try_reserve(_9, _11, _13, _14, _4, _5);
    _6 = !_7;
    if _6 {
        _15 = f307_out_of_memory();
        rt::unreachable();
    }
    return ();
}

/// `std::collections::btree_map::block::block_size`
#[inline(always)]
pub unsafe fn f526_block_size(mut _0: usize, mut _1: usize, mut _2: usize, mut _3: usize) -> usize {
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: usize;
    _6 = rt::Int::mul(_0, _1);
    _7 = f594_padding(_0, _1, _3);
    _5 = rt::Int::add(_6, _7);
    _8 = rt::Int::mul(_0, _2);
    _4 = rt::Int::add(_5, _8);
    return _4;
}

/// `alloc::alloc::deallocate_bytes`
#[inline]
pub unsafe fn f527_deallocate_bytes(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> () {
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: ();
    _4 = S8_LEDGER.get();
    _3 = _4;
    _5 = f378_give_back(_0, _1, _2);
    return ();
}

/// `std::collections::btree_map::by_key::find_mut<std::string::String, boy_core::anarchy::Player, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<std::string::String, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<std::string::String, impl std::string::impl-Ord-for-String>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<std::string::String, impl std::string::impl-Ord-for-String>>>`
#[inline(always)]
pub unsafe fn f529_find_mut(mut _0: *mut u8, mut _1: T33_Trend, mut _2: usize, mut _3: T30_Block) -> T166_generated_6fd323230fcf4bdc {
    let mut _5: *mut u8;
    let mut _6: T99_Duration;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _11: T165_Result;
    let mut _12: *mut u8;
    let mut _13: usize;
    let mut _14: T166_generated_6fd323230fcf4bdc;
    let mut _15: *mut u8;
    let mut _16: T165_Result;
    let mut _17: T73_Position;
    let mut _18: T99_Duration;
    let mut _19: usize;
    let mut _20: usize;
    let mut _21: T166_generated_6fd323230fcf4bdc;
    let mut _22: *mut u8;
    let mut _23: T165_Result;
    let mut _24: T73_Position;
    let mut _25: *mut u8;
    let mut _26: *mut u8;
    let mut _27: T99_Duration;
    let mut _31: u32;
    _5 = _0;
    _6 = f350_root();
    'b0: {
        'l1: loop {
            _10 = _5.wrapping_add(const { rt::pick(12, 16) });
            _9 = f102_len(_10);
            _7 = _9 == 0usize;
            _12 = _5;
            _11 = f623_search_along(_12, _1, _2, _3);
            _31 = rt::Enum::variant_of(&_11);
            match _31 as u32 {
                0 => {
                    _13 = rt::field::<_, usize>(&_11, 0, const { rt::pick(4, 8) });
                    _15 = _5;
                    _16 = T165_Result::v0(_13);
                    _18 = _6;
                    _19 = rt::Int::add(_13, 1usize);
                    _17 = f458_after(_18, _19);
                    _14 = T166_generated_6fd323230fcf4bdc { f0: rt::non_null_field(_15), f1: _16, f2: _17, f3: _7 };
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
                _23 = T165_Result::v1(_8);
                _24 = f458_after(_6, _8);
                _21 = T166_generated_6fd323230fcf4bdc { f0: rt::non_null_field(_22), f1: _23, f2: _24, f3: true };
                return _21;
            }
            _26 = _5.wrapping_add(const { rt::pick(12, 16) });
            _25 = f289_at_mut(_26, _8);
            _5 = _25;
            _27 = f357_to_child(_6, _8);
            _6 = _27;
        }
    }
    rt::unreachable()
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::remove<std::string::String, boy_core::anarchy::Player>`
#[inline(always)]
pub unsafe fn f530_remove(mut _0: *mut u8, mut _1: usize) -> T60_generated_5515cc7a453fbe40 {
    let mut _2: T60_generated_5515cc7a453fbe40;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: T4_RefSlice;
    let mut _6: T4_RefSlice;
    let mut _7: T12_String;
    let mut _8: T61_Player;
    let mut _9: T95_generated_5515cc7a453fbe40;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: u16;
    let mut _14: u16;
    let mut _15: T96_generated_5515cc7a453fbe40;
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
    _9 = T95_generated_5515cc7a453fbe40 { f0: _10, f1: _11 };
    _3 = _9.f0;
    _4 = _9.f1;
    _20 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _18 = _20 as usize;
    _21 = _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _19 = _21 as usize;
    _17 = _0;
    _15 = f534_slots_mut_by(_17, _18, _3, _19);
    _5 = _15.f0;
    _6 = _15.f1;
    _22 = _1;
    _34 = _5.f1;
    _32 = _5.f0;
    _34 = rt::Int::sub(_34, _22);
    _34 = rt::Int::sub(_34, 1usize);
    _38 = _32.cast::<T126_Slot>().wrapping_add(_22).cast::<u8>();
    _23 = _38;
    _7 = f233_take(_23);
    _24 = _1;
    _34 = _6.f1;
    _32 = _6.f0;
    _34 = rt::Int::sub(_34, _24);
    _34 = rt::Int::sub(_34, 1usize);
    _38 = _32.cast::<T178_Slot>().wrapping_add(_24).cast::<u8>();
    _25 = _38;
    _8 = f564_take(_25);
    _26 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
    _27 = rt::Int::sub(_26, 1u16);
    _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().write(_27);
    _28 = _0;
    _29 = _0.wrapping_add(const { rt::pick(6, 10) });
    _30 = _0.wrapping_add(const { rt::pick(10, 14) });
    _31 = f624_close(_28, _29, _3, _30, _4, _1);
    _2 = T60_generated_5515cc7a453fbe40 { f0: _7, f1: _8 };
    return _2;
}

/// `std::collections::btree_map::by_position::impl-RawMap-K-V-2::remove_at<std::string::String, boy_core::anarchy::Player, impl std::string::String::impl-Drop, impl boy_core::anarchy::Player::impl-Drop>`
pub unsafe fn f531_remove_at(mut _0: *mut u8, mut _1: T73_Position) -> T60_generated_5515cc7a453fbe40 {
    let mut _2: T60_generated_5515cc7a453fbe40;
    let mut _3: T60_generated_5515cc7a453fbe40;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: ();
    _4 = _0;
    _3 = f625_remove_at(_4, _1);
    _5 = _0;
    _6 = _0.wrapping_add(const { rt::pick(24, 40) });
    _7 = f626_lose_one(_5, _6);
    _2 = _3;
    return _2;
}

/// `std::collections::btree_map::search::search_along<std::string::String, boy_core::anarchy::Player, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<std::string::String, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<std::string::String, impl std::string::impl-Ord-for-String>>>`
#[inline(always)]
pub unsafe fn f532_search_along(mut _0: *mut u8, mut _1: T33_Trend, mut _2: usize, mut _3: T90_Box) -> T165_Result {
    let mut _4: T165_Result;
    let mut _5: T4_RefSlice;
    let mut _6: T4_RefSlice;
    let mut _7: *mut u8;
    let mut _9: usize;
    _6 = f455_keys(_0);
    _9 = _6.f1;
    _7 = _6.f0;
    _5 = T4_RefSlice { f0: rt::non_null_field(_7), f1: _9 };
    _4 = f627_follow(_5, _1, _2, _3);
    return _4;
}

/// `std::collections::btree_map::block::impl-Block-K-V::slots_mut_by<std::string::String, boy_core::anarchy::Player>`
#[inline(always)]
pub unsafe fn f534_slots_mut_by(mut _0: *mut u8, mut _1: usize, mut _2: usize, mut _3: usize) -> T96_generated_5515cc7a453fbe40 {
    let mut _4: T96_generated_5515cc7a453fbe40;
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
    let mut _25: T4_RefSlice;
    let mut _26: T4_RefSlice;
    let mut _27: *mut u8;
    let mut _28: T4_RefSlice;
    let mut _29: T4_RefSlice;
    let mut _30: *mut u8;
    let mut _31: *mut u8;
    let mut _33: usize;
    _11 = size_of::<[T126_Slot; 0]>();
    _12 = size_of::<[T178_Slot; 0]>();
    _13 = rt::non_null(_0.cast::<*mut u8>().read());
    _5 = _13;
    _14 = align_of::<T12_String>();
    _15 = align_of::<T61_Player>();
    _6 = f384_alignment(_14, _15);
    _17 = _5.addr();
    _16 = f385_usable(_17, _2, _6);
    _7 = _5.with_addr(_16);
    _18 = size_of::<T12_String>();
    _19 = size_of::<T61_Player>();
    _20 = align_of::<T61_Player>();
    _8 = f386_distance_by(_3, _1, _2, _18, _19, _20);
    _21 = _7;
    _24 = _7;
    _23 = _24.addr();
    _22 = rt::Int::add(_23, _8);
    _9 = _21.with_addr(_22);
    _10 = rt::Int::sub(_2, _1);
    _27 = _7;
    _26 = f322_from_raw_parts_mut(_27, _10);
    _33 = _26.f1;
    _31 = _26.f0;
    _25 = T4_RefSlice { f0: rt::non_null_field(_31), f1: _33 };
    _30 = _9;
    _29 = f628_from_raw_parts_mut(_30, _10);
    _33 = _29.f1;
    _31 = _29.f0;
    _28 = T4_RefSlice { f0: rt::non_null_field(_31), f1: _33 };
    _4 = T96_generated_5515cc7a453fbe40 { f0: _25, f1: _28 };
    return _4;
}

/// `std::collections::btree_map::editing::impl-Node-K-V-2::insert_at<std::string::String, boy_core::anarchy::Player>`
pub unsafe fn f536_insert_at(mut _0: *mut u8, mut _1: T73_Position, mut _2: T60_generated_5515cc7a453fbe40) -> T73_Position {
    let mut _3: T73_Position;
    let mut _4: usize;
    let mut _5: T73_Position;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: T73_Position;
    let mut _9: usize;
    let mut _10: T155_generated_5515cc7a453fbe40;
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _13: bool;
    let mut _14: usize;
    let mut _15: *mut u8;
    let mut _16: *mut u8;
    let mut _17: ();
    let mut _18: T73_Position;
    let mut _19: usize;
    let mut _20: T73_Position;
    let mut _21: *mut u8;
    let mut _22: *mut u8;
    let mut _23: bool;
    let mut _24: bool;
    let mut _25: *mut u8;
    let mut _26: T73_Position;
    let mut _27: bool;
    let mut _29: *mut u8;
    _10 = f393_split(_1);
    _4 = _10.f0;
    _5 = _10.f1;
    _12 = _0;
    _11 = f201_len(_12);
    _6 = f394_min(_4, _11);
    _15 = _0.wrapping_add(const { rt::pick(12, 16) });
    _14 = f102_len(_15);
    _13 = _6 >= _14;
    if _13 {
        _16 = _0;
        _17 = f629_insert_seldom(_16, _6, _2);
        _19 = f498_wrapping_add(_6, 1usize);
        _20 = f206_first();
        _18 = f453_join(_19, _20);
        return _18;
    }
    _21 = _0.wrapping_add(const { rt::pick(12, 16) });
    _7 = f289_at_mut(_21, _6);
    _22 = _7;
    _8 = f536_insert_at(_22, _5, _2);
    _25 = _7;
    _24 = f396_is_too_full(_25);
    _23 = !_24;
    if _23 {
        _26 = f453_join(_6, _8);
        return _26;
    }
    _9 = f397_cut_for(_8);
    _29 = _0;
    _27 = f630_split_child(_29, _6, 63usize, _9);
    _3 = f399_after_split(_6, _9, _8);
    return _3;
}

/// `std::collections::btree_map::node::impl-Node-K-V::grow<std::string::String, boy_core::anarchy::Player>`
pub unsafe fn f538_grow(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: T29_Row;
    let mut _3: T8_Vec;
    let mut _4: bool;
    let mut _5: T167_generated_5515cc7a453fbe40;
    let mut _6: *mut u8;
    let mut _7: T99_Duration;
    let mut _8: T140_generated_7f443bcd057b90f4;
    let mut _9: *mut u8;
    let mut _10: T29_Row;
    let mut _11: *mut u8;
    let mut _12: T8_Vec;
    let mut _14: *mut u8;
    let mut _15: T28_Node;
    let mut _16: ();
    let mut _17: bool;
    let mut _19: *mut u8;
    _6 = _0;
    _5 = f500_first_leaf(_6);
    _7 = _5.f1;
    _4 = f501_is_longest(_7);
    if _4 {
        _8 = f307_out_of_memory();
        rt::unreachable();
    }
    _9 = _0;
    _10 = f311_new();
    _2 = f502_replace(_9, _10);
    _11 = _0.wrapping_add(const { rt::pick(12, 16) });
    _12 = f312_new();
    _3 = f503_replace(_11, _12);
    _15 = T28_Node { f0: _2, f1: _3 };
    _14 = _0.wrapping_add(const { rt::pick(12, 16) });
    _16 = f504_push(_14, _15);
    _19 = _0;
    _17 = f630_split_child(_19, 0usize, 63usize, _1);
    return ();
}

/// `std::collections::btree_map::room::try_open<std::string::String, boy_core::anarchy::Player>`
#[inline(always)]
pub unsafe fn f539_try_open(mut _0: *mut u8, mut _1: *mut u8, mut _2: *mut u8, mut _3: *mut u8, mut _4: usize, mut _5: usize) -> bool {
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
                _10 = f635_is_light();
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
            _11 = f636_try_reserve(_13, _15, _17, _18, _4, 1usize);
            return _11;
        }
    }
    _25 = _3;
    _20 = _0;
    _22 = _1;
    _24 = _2;
    _6 = f637_try_shift(_20, _22, _24, _25, _4, _5);
    return _6;
}

/// `core::slot::impl-Slot-T::put<boy_core::anarchy::Player>`
#[inline]
pub unsafe fn f540_put(mut _0: *mut u8, mut _1: T61_Player) -> () {
    let mut _2: *mut u8;
    let mut _3: ();
    _2 = _0;
    _2.cast::<T61_Player>().write(_1);
    _3 = ();
    return ();
}

/// `std::collections::btree_map::entry::impl-Sorted-K-V::entry::closure-1::FnOnce::call_once<std::string::String, u64, impl std::string::impl-Ord-for-String, impl std::string::String::impl-Drop>`
#[inline]
pub unsafe fn f541_call_once(mut _0: T93_generated_5515cc7a453fbe40, mut _1: T30_Block) -> T139_Option {
    let mut _2: *mut u8;
    let mut _3: T139_Option;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    _2 = _1.f0;
    _8 = _0.f1;
    _6 = _8;
    _5 = _2;
    _7 = _0.f0;
    _3 = f638_hold(_5, _7, _6);
    return _3;
}

/// `std::collections::btree_map::editing::impl-Node-K-V-2::insert_at<std::string::String, u64>`
pub unsafe fn f543_insert_at(mut _0: *mut u8, mut _1: T73_Position, mut _2: T145_generated_5515cc7a453fbe40) -> T73_Position {
    let mut _3: T73_Position;
    let mut _4: usize;
    let mut _5: T73_Position;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: T73_Position;
    let mut _9: usize;
    let mut _10: T155_generated_5515cc7a453fbe40;
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _13: bool;
    let mut _14: usize;
    let mut _15: *mut u8;
    let mut _16: *mut u8;
    let mut _17: ();
    let mut _18: T73_Position;
    let mut _19: usize;
    let mut _20: T73_Position;
    let mut _21: *mut u8;
    let mut _22: *mut u8;
    let mut _23: bool;
    let mut _24: bool;
    let mut _25: *mut u8;
    let mut _26: T73_Position;
    let mut _27: bool;
    let mut _29: *mut u8;
    _10 = f393_split(_1);
    _4 = _10.f0;
    _5 = _10.f1;
    _12 = _0;
    _11 = f201_len(_12);
    _6 = f394_min(_4, _11);
    _15 = _0.wrapping_add(const { rt::pick(12, 16) });
    _14 = f102_len(_15);
    _13 = _6 >= _14;
    if _13 {
        _16 = _0;
        _17 = f639_insert_seldom(_16, _6, _2);
        _19 = f498_wrapping_add(_6, 1usize);
        _20 = f206_first();
        _18 = f453_join(_19, _20);
        return _18;
    }
    _21 = _0.wrapping_add(const { rt::pick(12, 16) });
    _7 = f289_at_mut(_21, _6);
    _22 = _7;
    _8 = f543_insert_at(_22, _5, _2);
    _25 = _7;
    _24 = f396_is_too_full(_25);
    _23 = !_24;
    if _23 {
        _26 = f453_join(_6, _8);
        return _26;
    }
    _9 = f397_cut_for(_8);
    _29 = _0;
    _27 = f640_split_child(_29, _6, 63usize, _9);
    _3 = f399_after_split(_6, _9, _8);
    return _3;
}

/// `std::collections::btree_map::node::impl-Node-K-V::grow<std::string::String, u64>`
pub unsafe fn f545_grow(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: T29_Row;
    let mut _3: T8_Vec;
    let mut _4: bool;
    let mut _5: T167_generated_5515cc7a453fbe40;
    let mut _6: *mut u8;
    let mut _7: T99_Duration;
    let mut _8: T140_generated_7f443bcd057b90f4;
    let mut _9: *mut u8;
    let mut _10: T29_Row;
    let mut _11: *mut u8;
    let mut _12: T8_Vec;
    let mut _14: *mut u8;
    let mut _15: T28_Node;
    let mut _16: ();
    let mut _17: bool;
    let mut _19: *mut u8;
    _6 = _0;
    _5 = f500_first_leaf(_6);
    _7 = _5.f1;
    _4 = f501_is_longest(_7);
    if _4 {
        _8 = f307_out_of_memory();
        rt::unreachable();
    }
    _9 = _0;
    _10 = f311_new();
    _2 = f502_replace(_9, _10);
    _11 = _0.wrapping_add(const { rt::pick(12, 16) });
    _12 = f312_new();
    _3 = f503_replace(_11, _12);
    _15 = T28_Node { f0: _2, f1: _3 };
    _14 = _0.wrapping_add(const { rt::pick(12, 16) });
    _16 = f504_push(_14, _15);
    _19 = _0;
    _17 = f640_split_child(_19, 0usize, 63usize, _1);
    return ();
}

/// `std::collections::btree_map::editing::impl-Node-K-V::hold_at<std::string::String, u64>`
pub unsafe fn f546_hold_at(mut _0: *mut u8, mut _1: T73_Position) -> T139_Option {
    let mut _2: T139_Option;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: T73_Position;
    let mut _6: T155_generated_5515cc7a453fbe40;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: u64;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    let mut _15: usize;
    let mut _16: T73_Position;
    let mut _17: T155_generated_5515cc7a453fbe40;
    let mut _18: T73_Position;
    let mut _19: bool;
    let mut _20: bool;
    let mut _21: usize;
    let mut _22: usize;
    let mut _23: *mut u8;
    let mut _24: T139_Option;
    let mut _25: T135_generated_5515cc7a453fbe40;
    let mut _27: *mut u8;
    let mut _28: usize;
    _3 = _0;
    _6 = f393_split(_1);
    _4 = _6.f0;
    _5 = _6.f1;
    'b0: {
        'l1: loop {
            'b2: {
                'b3: {
                    _9 = _5.f0;
                    _7 = _9 != 0u64;
                    if _7 {
                    } else {
                        break 'b3;
                    }
                    _10 = _4;
                    _12 = _3.wrapping_add(const { rt::pick(12, 16) });
                    _11 = f102_len(_12);
                    _8 = _10 < _11;
                    if _8 {
                    } else {
                        break 'b3;
                    }
                    _14 = _3.wrapping_add(const { rt::pick(12, 16) });
                    _13 = f289_at_mut(_14, _4);
                    _3 = _13;
                    _17 = f393_split(_5);
                    _15 = _17.f0;
                    _16 = _17.f1;
                    _4 = _15;
                    _18 = _16;
                    _5 = _18;
                    break 'b2;
                }
                break 'b0;
            }
        }
    }
    'b4: {
        'b5: {
            'b6: {
                'b7: {
                    _19 = _4 == 0usize;
                    if _19 {
                    } else {
                        break 'b7;
                    }
                    break 'b6;
                }
                _21 = _4;
                _23 = _3;
                _22 = f201_len(_23);
                _20 = _21 > _22;
                if _20 {
                } else {
                    break 'b5;
                }
            }
            _24 = T139_Option::v0();
            return _24;
        }
    }
    _28 = rt::Int::sub(_4, 1usize);
    _27 = _3;
    _25 = f645_hold(_27, _28);
    _2 = T139_Option::v1(_25);
    return _2;
}

/// `std::collections::btree_map::room::try_open<std::string::String, u64>`
#[inline(always)]
pub unsafe fn f547_try_open(mut _0: *mut u8, mut _1: *mut u8, mut _2: *mut u8, mut _3: *mut u8, mut _4: usize, mut _5: usize) -> bool {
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
                _10 = f646_is_light();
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
            _11 = f647_try_reserve(_13, _15, _17, _18, _4, 1usize);
            return _11;
        }
    }
    _25 = _3;
    _20 = _0;
    _22 = _1;
    _24 = _2;
    _6 = f648_try_shift(_20, _22, _24, _25, _4, _5);
    return _6;
}

/// `std::collections::btree_map::block::impl-Block-K-V::slots_mut_by<std::string::String, u64>`
#[inline(always)]
pub unsafe fn f548_slots_mut_by(mut _0: *mut u8, mut _1: usize, mut _2: usize, mut _3: usize) -> T96_generated_5515cc7a453fbe40 {
    let mut _4: T96_generated_5515cc7a453fbe40;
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
    let mut _25: T4_RefSlice;
    let mut _26: T4_RefSlice;
    let mut _27: *mut u8;
    let mut _28: T4_RefSlice;
    let mut _29: T4_RefSlice;
    let mut _30: *mut u8;
    let mut _31: *mut u8;
    let mut _33: usize;
    _11 = size_of::<[T126_Slot; 0]>();
    _12 = size_of::<[T181_Slot; 0]>();
    _13 = rt::non_null(_0.cast::<*mut u8>().read());
    _5 = _13;
    _14 = align_of::<T12_String>();
    _15 = align_of::<u64>();
    _6 = f384_alignment(_14, _15);
    _17 = _5.addr();
    _16 = f385_usable(_17, _2, _6);
    _7 = _5.with_addr(_16);
    _18 = size_of::<T12_String>();
    _19 = size_of::<u64>();
    _20 = align_of::<u64>();
    _8 = f386_distance_by(_3, _1, _2, _18, _19, _20);
    _21 = _7;
    _24 = _7;
    _23 = _24.addr();
    _22 = rt::Int::add(_23, _8);
    _9 = _21.with_addr(_22);
    _10 = rt::Int::sub(_2, _1);
    _27 = _7;
    _26 = f322_from_raw_parts_mut(_27, _10);
    _33 = _26.f1;
    _31 = _26.f0;
    _25 = T4_RefSlice { f0: rt::non_null_field(_31), f1: _33 };
    _30 = _9;
    _29 = f649_from_raw_parts_mut(_30, _10);
    _33 = _29.f1;
    _31 = _29.f0;
    _28 = T4_RefSlice { f0: rt::non_null_field(_31), f1: _33 };
    _4 = T96_generated_5515cc7a453fbe40 { f0: _25, f1: _28 };
    return _4;
}

/// `core::slot::impl-Slot-T::put<u64>`
#[inline]
pub unsafe fn f549_put(mut _0: *mut u8, mut _1: u64) -> () {
    let mut _2: *mut u8;
    let mut _3: ();
    _2 = _0;
    _2.cast::<u64>().write(_1);
    _3 = ();
    return ();
}

/// `std::collections::btree_map::by_key::impl-RawMap-K-V::get_by<std::string::String, boy_core::anarchy::Player, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<std::string::String, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<std::string::String, impl std::string::impl-Ord-for-String>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<std::string::String, impl std::string::impl-Ord-for-String>>>`
#[inline]
pub unsafe fn f551_get_by(mut _0: *mut u8, mut _1: T30_Block) -> T92_Option {
    let mut _2: T92_Option;
    let mut _3: *mut u8;
    let mut _4: usize;
    _3 = _0;
    _4 = _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().read();
    _2 = f650_look_up(_3, _4, _1);
    return _2;
}

/// `std::collections::btree_map::block::impl-Block-K-V-2::slots<std::string::String, boy_core::anarchy::Player>`
#[inline(always)]
pub unsafe fn f552_slots(mut _0: *mut u8, mut _1: usize, mut _2: usize, mut _3: usize) -> T96_generated_5515cc7a453fbe40 {
    let mut _4: T96_generated_5515cc7a453fbe40;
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
    let mut _25: T4_RefSlice;
    let mut _26: T4_RefSlice;
    let mut _27: *mut u8;
    let mut _28: T4_RefSlice;
    let mut _29: T4_RefSlice;
    let mut _30: *mut u8;
    let mut _31: *mut u8;
    let mut _33: usize;
    _11 = size_of::<T126_Slot>();
    _12 = size_of::<T178_Slot>();
    _13 = rt::non_null(_0.cast::<*mut u8>().read());
    _5 = _13;
    _14 = align_of::<T12_String>();
    _15 = align_of::<T61_Player>();
    _6 = f384_alignment(_14, _15);
    _17 = _5.addr();
    _16 = f385_usable(_17, _2, _6);
    _7 = _5.with_addr(_16);
    _18 = size_of::<T12_String>();
    _19 = size_of::<T61_Player>();
    _20 = align_of::<T61_Player>();
    _8 = f386_distance_by(_3, _1, _2, _18, _19, _20);
    _21 = _7;
    _24 = _7;
    _23 = _24.addr();
    _22 = rt::Int::add(_23, _8);
    _9 = _21.with_addr(_22);
    _10 = rt::Int::sub(_2, _1);
    _27 = _7;
    _26 = f377_from_raw_parts(_27, _10);
    _33 = _26.f1;
    _31 = _26.f0;
    _25 = T4_RefSlice { f0: rt::non_null_field(_31), f1: _33 };
    _30 = _9;
    _29 = f377_from_raw_parts(_30, _10);
    _33 = _29.f1;
    _31 = _29.f0;
    _28 = T4_RefSlice { f0: rt::non_null_field(_31), f1: _33 };
    _4 = T96_generated_5515cc7a453fbe40 { f0: _25, f1: _28 };
    return _4;
}

#[cfg(target_pointer_width = "32")]
pub use self::f456_split_at as f553_split_at;
#[cfg(target_pointer_width = "64")]
/// `core::slice::impl-RefSlice-a-T::split_at<core::slot::Slot<std::string::String>>`
/// `core::slice::impl-MutSlice-a-T::split_at_mut<core::slot::Slot<std::string::String>>`
#[inline]
pub unsafe fn f553_split_at(mut _0: T4_RefSlice, mut _1: usize) -> T96_generated_5515cc7a453fbe40 {
    let mut _2: T96_generated_5515cc7a453fbe40;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: T4_RefSlice;
    let mut _7: T4_RefSlice;
    let mut _8: T4_RefSlice;
    let mut _9: T4_RefSlice;
    let mut _10: *mut u8;
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _14: usize;
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = f653_element(_3, _1);
    _7 = T4_RefSlice { f0: rt::non_null_field(_3), f1: _1 };
    _14 = _7.f1;
    _12 = _7.f0;
    _6 = T4_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
    _10 = _5;
    _11 = rt::Int::sub(_4, _1);
    _9 = T4_RefSlice { f0: rt::non_null_field(_10), f1: _11 };
    _14 = _9.f1;
    _12 = _9.f0;
    _8 = T4_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
    _2 = T96_generated_5515cc7a453fbe40 { f0: _6, f1: _8 };
    return _2;
}

/// `core::slice::slots::values<std::string::String>`
#[inline]
pub unsafe fn f554_values(mut _0: T4_RefSlice) -> T4_RefSlice {
    let mut _1: T4_RefSlice;
    let mut _2: T4_RefSlice;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: T4_RefSlice;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _10: usize;
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = size_of::<T126_Slot>();
    _7 = _3;
    _6 = T4_RefSlice { f0: rt::non_null_field(_7), f1: _4 };
    _10 = _6.f1;
    _8 = _6.f0;
    _2 = T4_RefSlice { f0: rt::non_null_field(_8), f1: _10 };
    _10 = _2.f1;
    _8 = _2.f0;
    _1 = T4_RefSlice { f0: rt::non_null_field(_8), f1: _10 };
    return _1;
}

/// `core::slice::element<std::string::String>`
#[inline]
pub unsafe fn f555_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: *mut u8;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T12_String>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _8 = _3.with_addr(_4);
    _2 = _8;
    return _2;
}

/// `core::slice::impl-RefSlice-a-T::split_at<core::slot::Slot<boy_core::anarchy::Player>>`
/// `core::slice::impl-MutSlice-a-T::split_at_mut<core::slot::Slot<boy_core::anarchy::Player>>`
#[inline]
pub unsafe fn f556_split_at(mut _0: T4_RefSlice, mut _1: usize) -> T96_generated_5515cc7a453fbe40 {
    let mut _2: T96_generated_5515cc7a453fbe40;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: T4_RefSlice;
    let mut _7: T4_RefSlice;
    let mut _8: T4_RefSlice;
    let mut _9: T4_RefSlice;
    let mut _10: *mut u8;
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _14: usize;
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = f654_element(_3, _1);
    _7 = T4_RefSlice { f0: rt::non_null_field(_3), f1: _1 };
    _14 = _7.f1;
    _12 = _7.f0;
    _6 = T4_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
    _10 = _5;
    _11 = rt::Int::sub(_4, _1);
    _9 = T4_RefSlice { f0: rt::non_null_field(_10), f1: _11 };
    _14 = _9.f1;
    _12 = _9.f0;
    _8 = T4_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
    _2 = T96_generated_5515cc7a453fbe40 { f0: _6, f1: _8 };
    return _2;
}

/// `core::slice::slots::values<boy_core::anarchy::Player>`
#[inline]
pub unsafe fn f557_values(mut _0: T4_RefSlice) -> T4_RefSlice {
    let mut _1: T4_RefSlice;
    let mut _2: T4_RefSlice;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: T4_RefSlice;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _10: usize;
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = size_of::<T178_Slot>();
    _7 = _3;
    _6 = T4_RefSlice { f0: rt::non_null_field(_7), f1: _4 };
    _10 = _6.f1;
    _8 = _6.f0;
    _2 = T4_RefSlice { f0: rt::non_null_field(_8), f1: _10 };
    _10 = _2.f1;
    _8 = _2.f0;
    _1 = T4_RefSlice { f0: rt::non_null_field(_8), f1: _10 };
    return _1;
}

/// `alloc::alloc::max_count<u8>`
#[inline]
pub unsafe fn f558_max_count() -> usize {
    let mut _0: usize;
    let mut _1: usize;
    let mut _2: usize;
    let mut _3: usize;
    let mut _4: bool;
    _3 = !0usize;
    _1 = rt::Int::shr(_3, 1i32 as u64);
    _2 = size_of::<u8>();
    _4 = _2 == 0usize;
    if _4 {
        _0 = _1;
    } else {
        _0 = rt::Int::div(_1, _2);
    }
    return _0;
}

/// `alloc::vec::buffer::larger_capacity`
pub unsafe fn f559_larger_capacity(mut _0: usize, mut _1: usize, mut _2: usize, mut _3: usize) -> usize {
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: T197_Option;
    let mut _7: T140_generated_7f443bcd057b90f4;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: usize;
    let mut _14: u32;
    'b0: {
        'b1: {
            _6 = f655_checked_add(_0, _2);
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
        _7 = f307_out_of_memory();
        rt::unreachable();
    }
    _9 = f656_saturating_add(_1, _1);
    _8 = f216_max(_5, _9);
    _10 = f215_least_capacity(_3);
    _4 = f216_max(_8, _10);
    return _4;
}

/// `alloc::vec::buffer::grow_to<u8, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f560_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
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
    _5 = size_of::<u8>();
    _6 = align_of::<u8>();
    {
        let mut storage = core::mem::MaybeUninit::<T10_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T10_Global>().read();
        _7.cast::<T10_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f217_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T10_Global>().read();
        _0.cast::<T10_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `core::slice::from_raw_parts_mut<std::collections::btree_map::node::Node<std::string::String, boy_core::input::Change>>`
/// `core::slice::from_raw_parts_mut<std::collections::btree_map::node::Node<std::string::String, boy_core::anarchy::Player>>`
/// `core::slice::from_raw_parts_mut<std::collections::btree_map::node::Node<std::string::String, u64>>`
#[inline]
pub unsafe fn f561_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T4_RefSlice {
    let mut _2: T4_RefSlice;
    let mut _3: T4_RefSlice;
    let mut _4: usize;
    let mut _5: T4_RefSlice;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _9: usize;
    _4 = size_of::<[T28_Node; 0]>();
    _6 = _0;
    _5 = T4_RefSlice { f0: rt::non_null_field(_6), f1: _1 };
    _9 = _5.f1;
    _7 = _5.f0;
    _3 = T4_RefSlice { f0: rt::non_null_field(_7), f1: _9 };
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T4_RefSlice { f0: rt::non_null_field(_7), f1: _9 };
    return _2;
}

/// `core::slot::impl-Slot-T-2::take<boy_core::anarchy::Player>`
#[inline]
pub unsafe fn f564_take(mut _0: *mut u8) -> T61_Player {
    let mut _1: T61_Player;
    let mut _2: *mut u8;
    _2 = _0;
    _1 = _2.cast::<T61_Player>().read();
    return _1;
}

/// `std::collections::btree_map::block::impl-Block-K-V::shortcut<std::string::String, boy_core::anarchy::Player>`
#[inline(always)]
pub unsafe fn f566_shortcut(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> usize {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    _4 = size_of::<T12_String>();
    _5 = size_of::<T61_Player>();
    _6 = align_of::<T61_Player>();
    _3 = f388_shortcut(_1, _2, _4, _5, _6);
    return _3;
}

/// `std::collections::btree_map::block::impl-Block-K-V::slots_mut<std::string::String, boy_core::anarchy::Player>`
#[inline(always)]
pub unsafe fn f570_slots_mut(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> T96_generated_5515cc7a453fbe40 {
    let mut _3: T96_generated_5515cc7a453fbe40;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    _5 = _0;
    _4 = f566_shortcut(_5, _1, _2);
    _6 = _0;
    _3 = f534_slots_mut_by(_6, _1, _2, _4);
    return _3;
}

/// `std::collections::btree_map::block::impl-Block-K-V::free<std::string::String, boy_core::anarchy::Player>`
#[inline]
pub unsafe fn f572_free(mut _0: T30_Block, mut _1: usize, mut _2: usize) -> () {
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
    _8 = size_of::<T126_Slot>();
    _9 = size_of::<T178_Slot>();
    _4 = _3;
    _11 = _4.addr();
    _13 = size_of::<T12_String>();
    _12 = rt::Int::mul(_1, _13);
    _10 = rt::Int::sub(_11, _12);
    _5 = _4.with_addr(_10);
    _14 = size_of::<T12_String>();
    _15 = size_of::<T61_Player>();
    _16 = align_of::<T61_Player>();
    _6 = f526_block_size(_2, _14, _15, _16);
    _18 = align_of::<T12_String>();
    _19 = align_of::<T61_Player>();
    _17 = f384_alignment(_18, _19);
    _20 = f527_deallocate_bytes(_5, _6, _17);
    return ();
}

/// `core::slot::impl-Slot-T-2::take<u64>`
#[inline]
pub unsafe fn f576_take(mut _0: *mut u8) -> u64 {
    let mut _1: u64;
    let mut _2: *mut u8;
    _2 = _0;
    _1 = _2.cast::<u64>().read();
    return _1;
}

/// `std::collections::btree_map::block::impl-Block-K-V::shortcut<std::string::String, u64>`
#[inline(always)]
pub unsafe fn f578_shortcut(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> usize {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    _4 = size_of::<T12_String>();
    _5 = size_of::<u64>();
    _6 = align_of::<u64>();
    _3 = f388_shortcut(_1, _2, _4, _5, _6);
    return _3;
}

/// `std::collections::btree_map::block::impl-Block-K-V::slots_mut<std::string::String, u64>`
#[inline(always)]
pub unsafe fn f581_slots_mut(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> T96_generated_5515cc7a453fbe40 {
    let mut _3: T96_generated_5515cc7a453fbe40;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    _5 = _0;
    _4 = f578_shortcut(_5, _1, _2);
    _6 = _0;
    _3 = f548_slots_mut_by(_6, _1, _2, _4);
    return _3;
}

/// `std::collections::btree_map::block::impl-Block-K-V::free<std::string::String, u64>`
#[inline]
pub unsafe fn f583_free(mut _0: T30_Block, mut _1: usize, mut _2: usize) -> () {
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
    _8 = size_of::<T126_Slot>();
    _9 = size_of::<T181_Slot>();
    _4 = _3;
    _11 = _4.addr();
    _13 = size_of::<T12_String>();
    _12 = rt::Int::mul(_1, _13);
    _10 = rt::Int::sub(_11, _12);
    _5 = _4.with_addr(_10);
    _14 = size_of::<T12_String>();
    _15 = size_of::<u64>();
    _16 = align_of::<u64>();
    _6 = f526_block_size(_2, _14, _15, _16);
    _18 = align_of::<T12_String>();
    _19 = align_of::<u64>();
    _17 = f384_alignment(_18, _19);
    _20 = f527_deallocate_bytes(_5, _6, _17);
    return ();
}

/// `core::cmp::blocks::may_have<u8, impl core::cmp::scalars::impl-InLanes-for-u8>`
#[inline]
pub unsafe fn f586_may_have(mut _0: T4_RefSlice, mut _1: *mut u8, mut _2: usize) -> bool {
    let mut _3: bool;
    let mut _4: u64;
    let mut _5: u64;
    let mut _6: u64;
    let mut _7: T4_RefSlice;
    let mut _8: usize;
    let mut _9: u64;
    let mut _10: T4_RefSlice;
    let mut _11: usize;
    let mut _12: u64;
    let mut _13: T4_RefSlice;
    let mut _14: usize;
    let mut _15: u64;
    let mut _16: T4_RefSlice;
    let mut _17: u64;
    let mut _18: *mut u8;
    let mut _20: usize;
    _20 = _0.f1;
    _18 = _0.f0;
    _7 = T4_RefSlice { f0: rt::non_null_field(_18), f1: _20 };
    _8 = rt::Int::sub(_2, 96usize);
    _6 = f657_marks_of_two(_7, _1, _8);
    _20 = _0.f1;
    _18 = _0.f0;
    _10 = T4_RefSlice { f0: rt::non_null_field(_18), f1: _20 };
    _11 = rt::Int::sub(_2, 64usize);
    _9 = f657_marks_of_two(_10, _1, _11);
    _4 = _6 | _9;
    _20 = _0.f1;
    _18 = _0.f0;
    _13 = T4_RefSlice { f0: rt::non_null_field(_18), f1: _20 };
    _14 = rt::Int::sub(_2, 32usize);
    _12 = f657_marks_of_two(_13, _1, _14);
    _20 = _0.f1;
    _18 = _0.f0;
    _16 = T4_RefSlice { f0: rt::non_null_field(_18), f1: _20 };
    _15 = f657_marks_of_two(_16, _1, _2);
    _5 = _12 | _15;
    _17 = _4 | _5;
    _3 = _17 != 0u64;
    return _3;
}

/// `core::cmp::scalars::impl-InLanes-for-u8::marks_of_step`
#[inline]
pub unsafe fn f587_marks_of_step(mut _0: T4_RefSlice, mut _1: *mut u8, mut _2: usize) -> u64 {
    let mut _3: u64;
    let mut _4: V199;
    let mut _5: V200;
    let mut _6: [u8; 16];
    let mut _7: T4_RefSlice;
    let mut _8: T4_RefSlice;
    let mut _9: T4_RefSlice;
    let mut _10: T95_generated_5515cc7a453fbe40;
    let mut _11: usize;
    let mut _12: V199;
    let mut _13: V199;
    let mut _14: u8;
    let mut _15: *mut u8;
    let mut _17: usize;
    _17 = _0.f1;
    _15 = _0.f0;
    _9 = T4_RefSlice { f0: rt::non_null_field(_15), f1: _17 };
    _11 = rt::Int::sub(_2, 16usize);
    _10 = T95_generated_5515cc7a453fbe40 { f0: _11, f1: _2 };
    _8 = f658_index(_10, _9);
    _17 = _8.f1;
    _15 = _8.f0;
    _7 = T4_RefSlice { f0: rt::non_null_field(_15), f1: _17 };
    _6 = f659_read_array(_7);
    _4 = V199(_6);
    _12 = _4;
    _14 = _1.read();
    _13 = V199(core::array::from_fn(|i| { _14 }));
    _5 = V200(simd::zip(SET, simd::Op::Eq, _12.0, _13.0, |a, b| if { a == b } { !(0 as i8) } else { 0 }));
    _3 = simd::bitmask(SET, _5.0, |it| it.leading_zeros() == 0);
    return _3;
}

/// `heap::alloc::impl-Allocator-for-Heap::deallocate`
pub unsafe fn f589_deallocate(_: *mut u8, a: *mut u8, b: usize, c: usize) {
    rt::deallocate(a, b, c)
}

/// `std::collections::btree_map::node::impl-Node-K-V-2::merge_children<std::string::String, boy_core::input::Change, impl std::string::String::impl-Drop, impl boy_core::input::Change::impl-Drop>`
pub unsafe fn f591_merge_children(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: T18_generated_5515cc7a453fbe40;
    let mut _3: T28_Node;
    let mut _4: *mut u8;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: T160_Location;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: ();
    _4 = _0;
    _2 = f660_remove_seldom(_4, _1);
    _7 = rt::Int::add(_1, 1usize);
    _6 = _0.wrapping_add(const { rt::pick(12, 16) });
    _8 = T160_Location::v0();
    _3 = f431_remove(_6, _7, _8);
    _10 = _0.wrapping_add(const { rt::pick(12, 16) });
    _9 = f289_at_mut(_10, _1);
    _11 = _9;
    _12 = f661_merge(_11, _2, _3);
    return ();
}

/// `alloc::vec::editing::impl-Vec-T-A::swap_remove::string-0`
pub static S11_string_0: rt::Static<[u8; 19]> = rt::Static::new(unsafe { *b"index out of bounds" });

/// `alloc::vec::impl-Vec-T-A::remove_last<std::collections::btree_map::node::Node<std::string::String, boy_core::input::Change>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::impl-Vec-T-A::remove_last<std::collections::btree_map::node::Node<std::string::String, u64>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::impl-Vec-T-A::remove_last<std::collections::btree_map::node::Node<std::string::String, boy_core::anarchy::Player>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f592_remove_last(mut _0: *mut u8) -> T28_Node {
    let mut _1: T28_Node;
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
    _7 = f381_slot(_8, _9);
    _6 = _7;
    _1 = _6.cast::<T28_Node>().read();
    return _1;
}

/// `alloc::vec::impl-Vec-T-A::replace<std::collections::btree_map::node::Node<std::string::String, boy_core::input::Change>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::impl-Vec-T-A::replace<std::collections::btree_map::node::Node<std::string::String, u64>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::impl-Vec-T-A::replace<std::collections::btree_map::node::Node<std::string::String, boy_core::anarchy::Player>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f593_replace(mut _0: *mut u8, mut _1: usize, mut _2: T28_Node) -> T28_Node {
    let mut _3: T28_Node;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T28_Node;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: ();
    _5 = _0;
    _4 = _5;
    _8 = rt::non_null(_4.cast::<*mut u8>().read());
    _6 = f381_slot(_8, _1);
    _9 = _6;
    _7 = _9.cast::<T28_Node>().read();
    _6.cast::<T28_Node>().write(_2);
    _10 = ();
    _3 = _7;
    return _3;
}

/// `std::collections::btree_map::block::padding`
#[inline(always)]
pub unsafe fn f594_padding(mut _0: usize, mut _1: usize, mut _2: usize) -> usize {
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

/// `std::collections::btree_map::by_key::impl-RawMap-K-V::hold_by<std::string::String, boy_core::input::Change, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<std::string::String, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<std::string::String, impl std::string::impl-Ord-for-String>>>`
#[inline]
pub unsafe fn f595_hold_by(mut _0: *mut u8, mut _1: T90_Box, mut _2: *mut u8) -> T139_Option {
    let mut _3: T139_Option;
    let mut _4: *mut u8;
    let mut _5: T165_Result;
    let mut _6: T73_Position;
    let mut _7: usize;
    let mut _8: T166_generated_6fd323230fcf4bdc;
    let mut _9: *mut u8;
    let mut _10: T33_Trend;
    let mut _11: usize;
    let mut _12: T73_Position;
    let mut _13: T139_Option;
    let mut _14: T135_generated_5515cc7a453fbe40;
    let mut _15: *mut u8;
    let mut _19: u32;
    _9 = _0;
    _10 = f220_NO_TREND();
    _11 = _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().read();
    _8 = f662_find_mut(_9, _10, _11, _1);
    _4 = _8.f0;
    _5 = _8.f1;
    _6 = _8.f2;
    _12 = _6;
    _2.cast::<T73_Position>().write(_12);
    'b0: {
        'b1: {
            _19 = rt::Enum::variant_of(&_5);
            match _19 as u32 {
                0 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _7 = rt::field::<_, usize>(&_5, 0, const { rt::pick(4, 8) });
            break 'b0;
        }
        _13 = T139_Option::v0();
        return _13;
    }
    _15 = _4;
    _14 = f505_hold(_15, _7);
    _3 = T139_Option::v1(_14);
    return _3;
}

/// `std::collections::btree_map::node::impl-Node-K-V::split<std::string::String, boy_core::input::Change>`
pub unsafe fn f596_split(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> T188_Option {
    let mut _3: T188_Option;
    let mut _4: usize;
    let mut _5: T29_Row;
    let mut _6: T8_Vec;
    let mut _7: T18_generated_5515cc7a453fbe40;
    let mut _8: bool;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _11: T188_Option;
    let mut _13: *mut u8;
    let mut _14: usize;
    let mut _15: *mut u8;
    let mut _16: usize;
    let mut _17: T17_Option;
    let mut _18: *mut u8;
    let mut _19: T189_generated_5515cc7a453fbe40;
    let mut _20: T18_generated_5515cc7a453fbe40;
    let mut _21: T28_Node;
    _10 = _0;
    _9 = f201_len(_10);
    _8 = _9 <= _1;
    if _8 {
        _11 = T188_Option::v0();
        return _11;
    }
    _4 = rt::Int::add(_2, 1usize);
    _14 = f663_room_after(_2);
    _13 = _0;
    _5 = f664_split_off(_13, _4, _14);
    _15 = _0.wrapping_add(const { rt::pick(12, 16) });
    _16 = rt::Int::add(63usize, 2usize);
    _6 = f665_tail(_15, _4, _16);
    _18 = _0;
    _17 = f666_pop_last(_18);
    _7 = f432_unwrap_unchecked(_17);
    _20 = _7;
    _21 = T28_Node { f0: _5, f1: _6 };
    _19 = T189_generated_5515cc7a453fbe40 { f0: _20, f1: _21 };
    _3 = T188_Option::v1(_19);
    return _3;
}

/// `alloc::vec::editing::impl-Vec-T-A::insert<std::collections::btree_map::node::Node<std::string::String, boy_core::input::Change>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::editing::impl-Vec-T-A::insert<std::collections::btree_map::node::Node<std::string::String, boy_core::anarchy::Player>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::editing::impl-Vec-T-A::insert<std::collections::btree_map::node::Node<std::string::String, u64>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f597_insert(mut _0: *mut u8, mut _1: usize, mut _2: T28_Node, mut _3: T160_Location) -> () {
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: T3_RefStr;
    let mut _8: *mut u8;
    let mut _9: T4_RefSlice;
    let mut _10: T140_generated_7f443bcd057b90f4;
    let mut _11: *mut u8;
    let mut _12: ();
    let mut _15: usize;
    _6 = _0;
    _5 = f102_len(_6);
    _4 = _5 < _1;
    if _4 {
        _8 = S12_string_0.get();
        _15 = 19usize;
        _9 = T4_RefSlice { f0: rt::non_null_field(_8), f1: _15 };
        _7 = T3_RefStr { f0: _9 };
        _10 = f523_abort(_7, _3);
        rt::unreachable();
    }
    _11 = _0;
    _12 = f667_insert_at(_11, _1, _2);
    return ();
}

/// `std::collections::btree_map::position::impl-Node-K-V::child<std::string::String, boy_core::input::Change>`
/// `std::collections::btree_map::position::impl-Node-K-V::child<std::string::String, boy_core::anarchy::Player>`
/// `std::collections::btree_map::position::impl-Node-K-V::child<std::string::String, u64>`
#[inline]
pub unsafe fn f598_child(mut _0: *mut u8, mut _1: T99_Duration, mut _2: usize) -> T190_Option {
    let mut _3: T190_Option;
    let mut _4: bool;
    let mut _5: bool;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: u32;
    let mut _9: T190_Option;
    let mut _10: T167_generated_5515cc7a453fbe40;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: T99_Duration;
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _7 = _0.wrapping_add(const { rt::pick(12, 16) });
                    _6 = f102_len(_7);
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
            _9 = T190_Option::v0();
            return _9;
        }
    }
    _12 = _0.wrapping_add(const { rt::pick(12, 16) });
    _11 = f289_at_mut(_12, _2);
    _13 = f357_to_child(_1, _2);
    _10 = T167_generated_5515cc7a453fbe40 { f0: rt::non_null_field(_11), f1: _13 };
    _3 = T190_Option::v1(_10);
    return _3;
}

/// `alloc::vec::buffer::grow_to<std::collections::btree_map::node::Node<std::string::String, boy_core::input::Change>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::buffer::grow_to<std::collections::btree_map::node::Node<std::string::String, boy_core::anarchy::Player>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::buffer::grow_to<std::collections::btree_map::node::Node<std::string::String, u64>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f599_grow_to(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: usize) -> *mut u8 {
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
    _5 = size_of::<T28_Node>();
    _6 = align_of::<T28_Node>();
    {
        let mut storage = core::mem::MaybeUninit::<T10_Global>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        _9 = _0;
        _10 = _9.cast::<T10_Global>().read();
        _7.cast::<T10_Global>().write(_10);
        _11 = _7;
        _12 = _1;
        _8 = f217_resize_or_abort(_11, _12, _2, _3, _5, _6);
        _14 = _7.cast::<T10_Global>().read();
        _0.cast::<T10_Global>().write(_14);
        _13 = ();
        _4 = _8;
    }
    return _4;
}

/// `std::collections::focus::impl-Unshared-a-K::new<std::string::String>`
#[inline(always)]
pub unsafe fn f601_new(mut _0: *mut u8) -> T30_Block {
    let mut _1: T30_Block;
    let mut _2: *mut u8;
    _2 = _0;
    _1 = T30_Block { f0: rt::non_null_field(_2) };
    return _1;
}

/// `core::mem::size_of<std::string::String>`
#[inline]
pub unsafe fn f602_size_of() -> usize {
    let mut _0: usize;
    _0 = size_of::<T12_String>();
    return _0;
}

/// `core::mem::size_of<boy_core::input::Change>`
#[inline]
pub unsafe fn f603_size_of() -> usize {
    let mut _0: usize;
    _0 = size_of::<T19_Change>();
    return _0;
}

/// `std::collections::btree_map::room::try_make_room<std::string::String, boy_core::input::Change>`
#[inline(never)]
pub unsafe fn f604_try_make_room(mut _0: *mut u8, mut _1: *mut u8, mut _2: *mut u8, mut _3: *mut u8, mut _4: usize, mut _5: usize, mut _6: T1_Wake) -> bool {
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: *mut u8;
    let mut _12: u16;
    let mut _13: bool;
    let mut _14: bool;
    let mut _15: T201_generated_2ddfb47c19085556;
    let mut _16: u16;
    let mut _17: usize;
    let mut _18: usize;
    let mut _19: *mut u8;
    let mut _20: bool;
    let mut _21: T202_generated_5515cc7a453fbe40;
    let mut _22: T30_Block;
    let mut _23: T30_Block;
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
    _8 = f668_size_of();
    'b0: {
        'b1: {
            {
                let mut storage = core::mem::MaybeUninit::<T201_generated_2ddfb47c19085556>::uninit();
                _11 = (&raw mut storage).cast::<u8>();
                _12 = _2.cast::<u16>().read();
                _15 = T201_generated_2ddfb47c19085556 { f0: _12, f1: _5, f2: _6 };
                _11.cast::<T201_generated_2ddfb47c19085556>().write(_15);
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
                _51 = <T1_Wake as rt::Enum>::variant(_11.wrapping_add(const { rt::pick(8, 16) }), true);
                match _51 as u32 {
                    0 => {
                    }
                    _ => {
                        break 'b1;
                    }
                }
                {
                    let mut storage = core::mem::MaybeUninit::<T30_Block>::uninit();
                    _19 = (&raw mut storage).cast::<u8>();
                    _47 = false;
                    _18 = f669_step_for(1usize, _8);
                    _21 = f670_try_new(_18);
                    _22 = _21.f0;
                    _19.cast::<T30_Block>().write(_22);
                    _47 = true;
                    _20 = _21.f1;
                    if _20 {
                        _23 = _19.cast::<T30_Block>().read();
                        _47 = false;
                        _48 = _0;
                        _52 = f88_drop(_48);
                        _48.cast::<T30_Block>().write(_23);
                        _24 = rt::exact!(_18, usize, u16);
                        _2.cast::<u16>().write(_24);
                        _27 = _0;
                        _26 = f295_shortcut(_27, 0usize, _18);
                        _25 = rt::exact!(_26, usize, u16);
                        _3.cast::<u16>().write(_25);
                    }
                    _28 = _20;
                    if _47 {
                        _48 = _19;
                        _52 = f88_drop(_48);
                    }
                    _47 = false;
                    return _28;
                }
            }
        }
    }
    _29 = rt::Int::add(_4, _5);
    _30 = _2.cast::<u16>().read();
    _9 = f671_capacity_for(_29, _30, _8);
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
    _35 = f672_relocate(_37, _38, _39, _10, _9, _4);
    _34 = !_35;
    if _34 {
        return false;
    }
    _42 = rt::exact!(_10, usize, u16);
    _1.cast::<u16>().write(_42);
    _43 = rt::exact!(_9, usize, u16);
    _2.cast::<u16>().write(_43);
    _46 = _0;
    _45 = f295_shortcut(_46, _10, _9);
    _44 = rt::exact!(_45, usize, u16);
    _3.cast::<u16>().write(_44);
    _7 = true;
    return _7;
}

/// `std::collections::btree_map::room::opens_front<std::string::String, boy_core::input::Change>`
#[inline(always)]
pub unsafe fn f605_opens_front(mut _0: usize, mut _1: usize, mut _2: usize, mut _3: usize) -> bool {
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
    _5 = f673_is_heavy();
    if _5 {
        'b0: {
            'b1: {
                _10 = f498_wrapping_add(_2, _3);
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
        _15 = f498_wrapping_add(_1, 1usize);
        _14 = f674_is_near_front(_0, _15);
        return _14;
    }
    'b4: {
        'b5: {
            _16 = f607_is_two_sided(_1);
            if _16 {
            } else {
                break 'b5;
            }
            _20 = f498_wrapping_add(_2, _3);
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
    _4 = f674_is_near_front(_0, _1);
    return _4;
}

/// `std::collections::btree_map::room::open_front<std::string::String, boy_core::input::Change>`
#[inline(always)]
pub unsafe fn f606_open_front(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: *mut u8, mut _4: usize, mut _5: usize) -> () {
    let mut _6: T4_RefSlice;
    let mut _7: T4_RefSlice;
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
    let mut _23: T96_generated_5515cc7a453fbe40;
    let mut _25: *mut u8;
    let mut _26: usize;
    let mut _27: usize;
    let mut _28: u16;
    let mut _29: u16;
    let mut _31: T4_RefSlice;
    let mut _32: T4_RefSlice;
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
    _15 = f294_move_start(_11, _12, _14);
    _20 = _0;
    _22 = _1.cast::<u16>().read();
    _21 = _22 as usize;
    _19 = f295_shortcut(_20, _21, _2);
    _18 = rt::exact!(_19, usize, u16);
    _3.cast::<u16>().write(_18);
    _28 = _1.cast::<u16>().read();
    _26 = _28 as usize;
    _29 = _3.cast::<u16>().read();
    _27 = _29 as usize;
    _25 = _0;
    _23 = f292_slots_mut_by(_25, _26, _2, _27);
    _6 = _23.f0;
    _7 = _23.f1;
    _36 = _7.f1;
    _34 = _7.f0;
    _32 = T4_RefSlice { f0: rt::non_null_field(_34), f1: _36 };
    _36 = _6.f1;
    _34 = _6.f0;
    _31 = T4_RefSlice { f0: rt::non_null_field(_34), f1: _36 };
    _33 = f675_lower(_31, _32, 0usize, 0usize, _5);
    return ();
}

/// `std::collections::btree_map::room::is_two_sided<std::string::String, boy_core::input::Change>`
#[inline(always)]
pub unsafe fn f607_is_two_sided(mut _0: usize) -> bool {
    let mut _1: bool;
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: bool;
    let mut _6: bool;
    _2 = f673_is_heavy();
    if _2 {
        _3 = _0 > 4usize;
        return _3;
    }
    'b0: {
        'b1: {
            _6 = f506_is_light();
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

/// `std::collections::btree_map::shifting::open<std::string::String, boy_core::input::Change>`
#[inline(always)]
pub unsafe fn f608_open(mut _0: T4_RefSlice, mut _1: T4_RefSlice, mut _2: usize, mut _3: usize) -> () {
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: T4_RefSlice;
    let mut _11: T4_RefSlice;
    let mut _12: ();
    let mut _13: T4_RefSlice;
    let mut _14: ();
    let mut _15: bool;
    let mut _17: T4_RefSlice;
    let mut _18: T4_RefSlice;
    let mut _19: ();
    let mut _20: *mut u8;
    let mut _22: usize;
    _4 = f506_is_light();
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
            _10 = T4_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
            _9 = f97_len(_10);
            _8 = rt::Int::sub(_9, _2);
            _7 = _8 > 16usize;
            if _7 {
            } else {
                break 'b1;
            }
            _22 = _0.f1;
            _20 = _0.f0;
            _11 = T4_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
            _12 = f677_raise_chunks(_11, _2);
            _22 = _1.f1;
            _20 = _1.f0;
            _13 = T4_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
            _14 = f678_raise_chunks(_13, _2);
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
    _18 = T4_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
    _22 = _0.f1;
    _20 = _0.f0;
    _17 = T4_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
    _19 = f679_raise(_17, _18, _5, _2, _3);
    return ();
}

/// `global::extern-reallocate`
#[inline(always)]
pub unsafe fn f609_extern_reallocate(mut _0: *mut u8, mut _1: usize, mut _2: usize, mut _3: usize) -> T141_Result {
    let mut _4: T141_Result;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    _6 = S9_HEAP.get();
    _5 = _6;
    _4 = f680_reallocate(_5, _0, _1, _2, _3);
    return _4;
}

/// `std::collections::btree_map::block::impl-Block-K-V-2::slots<std::string::String, u64>`
#[inline(always)]
pub unsafe fn f610_slots(mut _0: *mut u8, mut _1: usize, mut _2: usize, mut _3: usize) -> T96_generated_5515cc7a453fbe40 {
    let mut _4: T96_generated_5515cc7a453fbe40;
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
    let mut _25: T4_RefSlice;
    let mut _26: T4_RefSlice;
    let mut _27: *mut u8;
    let mut _28: T4_RefSlice;
    let mut _29: T4_RefSlice;
    let mut _30: *mut u8;
    let mut _31: *mut u8;
    let mut _33: usize;
    _11 = size_of::<T126_Slot>();
    _12 = size_of::<T181_Slot>();
    _13 = rt::non_null(_0.cast::<*mut u8>().read());
    _5 = _13;
    _14 = align_of::<T12_String>();
    _15 = align_of::<u64>();
    _6 = f384_alignment(_14, _15);
    _17 = _5.addr();
    _16 = f385_usable(_17, _2, _6);
    _7 = _5.with_addr(_16);
    _18 = size_of::<T12_String>();
    _19 = size_of::<u64>();
    _20 = align_of::<u64>();
    _8 = f386_distance_by(_3, _1, _2, _18, _19, _20);
    _21 = _7;
    _24 = _7;
    _23 = _24.addr();
    _22 = rt::Int::add(_23, _8);
    _9 = _21.with_addr(_22);
    _10 = rt::Int::sub(_2, _1);
    _27 = _7;
    _26 = f377_from_raw_parts(_27, _10);
    _33 = _26.f1;
    _31 = _26.f0;
    _25 = T4_RefSlice { f0: rt::non_null_field(_31), f1: _33 };
    _30 = _9;
    _29 = f377_from_raw_parts(_30, _10);
    _33 = _29.f1;
    _31 = _29.f0;
    _28 = T4_RefSlice { f0: rt::non_null_field(_31), f1: _33 };
    _4 = T96_generated_5515cc7a453fbe40 { f0: _25, f1: _28 };
    return _4;
}

/// `core::slice::impl-RefSlice-a-T::split_at<core::slot::Slot<u64>>`
/// `core::slice::impl-MutSlice-a-T::split_at_mut<core::slot::Slot<u64>>`
#[inline]
pub unsafe fn f611_split_at(mut _0: T4_RefSlice, mut _1: usize) -> T96_generated_5515cc7a453fbe40 {
    let mut _2: T96_generated_5515cc7a453fbe40;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: T4_RefSlice;
    let mut _7: T4_RefSlice;
    let mut _8: T4_RefSlice;
    let mut _9: T4_RefSlice;
    let mut _10: *mut u8;
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _14: usize;
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = f682_element(_3, _1);
    _7 = T4_RefSlice { f0: rt::non_null_field(_3), f1: _1 };
    _14 = _7.f1;
    _12 = _7.f0;
    _6 = T4_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
    _10 = _5;
    _11 = rt::Int::sub(_4, _1);
    _9 = T4_RefSlice { f0: rt::non_null_field(_10), f1: _11 };
    _14 = _9.f1;
    _12 = _9.f0;
    _8 = T4_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
    _2 = T96_generated_5515cc7a453fbe40 { f0: _6, f1: _8 };
    return _2;
}

/// `core::slice::slots::values<u64>`
#[inline]
pub unsafe fn f612_values(mut _0: T4_RefSlice) -> T4_RefSlice {
    let mut _1: T4_RefSlice;
    let mut _2: T4_RefSlice;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: T4_RefSlice;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _10: usize;
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = size_of::<T181_Slot>();
    _7 = _3;
    _6 = T4_RefSlice { f0: rt::non_null_field(_7), f1: _4 };
    _10 = _6.f1;
    _8 = _6.f0;
    _2 = T4_RefSlice { f0: rt::non_null_field(_8), f1: _10 };
    _10 = _2.f1;
    _8 = _2.f0;
    _1 = T4_RefSlice { f0: rt::non_null_field(_8), f1: _10 };
    return _1;
}

/// `std::collections::btree_map::search::search_along<std::string::String, u64, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<std::string::String, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<std::string::String, impl std::string::impl-Ord-for-String>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<std::string::String, impl std::string::impl-Ord-for-String>>>`
#[inline(always)]
pub unsafe fn f613_search_along(mut _0: *mut u8, mut _1: T33_Trend, mut _2: usize, mut _3: T30_Block) -> T165_Result {
    let mut _4: T165_Result;
    let mut _5: T4_RefSlice;
    let mut _6: T4_RefSlice;
    let mut _7: *mut u8;
    let mut _9: usize;
    _6 = f512_keys(_0);
    _9 = _6.f1;
    _7 = _6.f0;
    _5 = T4_RefSlice { f0: rt::non_null_field(_7), f1: _9 };
    _4 = f683_follow(_5, _1, _2, _3);
    return _4;
}

/// `std::collections::btree_map::room::close<std::string::String, u64>`
#[inline]
pub unsafe fn f614_close(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: *mut u8, mut _4: usize, mut _5: usize) -> () {
    let mut _6: usize;
    let mut _7: T4_RefSlice;
    let mut _8: T4_RefSlice;
    let mut _9: u16;
    let mut _10: T96_generated_5515cc7a453fbe40;
    let mut _12: *mut u8;
    let mut _13: usize;
    let mut _14: u16;
    let mut _15: bool;
    let mut _16: bool;
    let mut _17: usize;
    let mut _19: T4_RefSlice;
    let mut _20: T4_RefSlice;
    let mut _21: ();
    let mut _23: T4_RefSlice;
    let mut _24: T4_RefSlice;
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
    _10 = f548_slots_mut_by(_12, _6, _2, _13);
    _7 = _10.f0;
    _8 = _10.f1;
    _17 = rt::Int::add(_4, 1usize);
    _16 = f684_is_near_front(_5, _17);
    _15 = !_16;
    if _15 {
        _38 = _8.f1;
        _36 = _8.f0;
        _20 = T4_RefSlice { f0: rt::non_null_field(_36), f1: _38 };
        _38 = _7.f1;
        _36 = _7.f0;
        _19 = T4_RefSlice { f0: rt::non_null_field(_36), f1: _38 };
        _21 = f685_close(_19, _20, _5, _4);
        return ();
    }
    _38 = _8.f1;
    _36 = _8.f0;
    _24 = T4_RefSlice { f0: rt::non_null_field(_36), f1: _38 };
    _38 = _7.f1;
    _36 = _7.f0;
    _23 = T4_RefSlice { f0: rt::non_null_field(_36), f1: _38 };
    _25 = f686_raise(_23, _24, 0usize, 0usize, _5);
    _28 = rt::Int::add(_6, 1usize);
    _27 = _0;
    _29 = f294_move_start(_27, _6, _28);
    _30 = _1.cast::<u16>().read();
    _31 = rt::Int::add(_30, 1u16);
    _1.cast::<u16>().write(_31);
    _34 = _0;
    _35 = rt::Int::add(_6, 1usize);
    _33 = f578_shortcut(_34, _35, _2);
    _32 = rt::exact!(_33, usize, u16);
    _3.cast::<u16>().write(_32);
    return ();
}

/// `std::collections::btree_map::editing::impl-Node-K-V::remove_at<std::string::String, u64, impl std::string::String::impl-Drop, impl core::ops::impl-Drop-for-T<u64>>`
pub unsafe fn f615_remove_at(mut _0: *mut u8, mut _1: T73_Position) -> T145_generated_5515cc7a453fbe40 {
    let mut _2: T145_generated_5515cc7a453fbe40;
    let mut _3: usize;
    let mut _4: T73_Position;
    let mut _5: usize;
    let mut _6: T145_generated_5515cc7a453fbe40;
    let mut _7: T155_generated_5515cc7a453fbe40;
    let mut _8: bool;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _11: T140_generated_7f443bcd057b90f4;
    let mut _12: bool;
    let mut _13: u64;
    let mut _14: T145_generated_5515cc7a453fbe40;
    let mut _15: *mut u8;
    let mut _16: T4_RefSlice;
    let mut _17: *mut u8;
    let mut _18: T4_RefSlice;
    let mut _19: *mut u8;
    let mut _20: *mut u8;
    let mut _21: ();
    let mut _22: T145_generated_5515cc7a453fbe40;
    let mut _23: bool;
    let mut _24: T140_generated_7f443bcd057b90f4;
    let mut _25: *mut u8;
    let mut _26: *mut u8;
    let mut _27: *mut u8;
    let mut _28: ();
    let mut _29: *mut u8;
    let mut _31: usize;
    _7 = f393_split(_1);
    _3 = _7.f0;
    _4 = _7.f1;
    _10 = _0;
    _9 = f201_len(_10);
    _8 = _3 <= _9;
    if _8 {
    } else {
        _11 = f687_abort();
        rt::unreachable();
    }
    _13 = _4.f0;
    _12 = _13 != 0u64;
    if _12 {
        _17 = _0.wrapping_add(const { rt::pick(12, 16) });
        _16 = f688_as_mut_slice(_17);
        _31 = _16.f1;
        _29 = _16.f0;
        _18 = T4_RefSlice { f0: rt::non_null_field(_29), f1: _31 };
        _15 = f689_checked_index_mut(_18, _3);
        _19 = _15;
        _14 = f615_remove_at(_19, _4);
        _20 = _0;
        _21 = f690_mend(_20, _3);
        _22 = _14;
        return _22;
    }
    _23 = 0usize < _3;
    if _23 {
    } else {
        _24 = f687_abort();
        rt::unreachable();
    }
    _5 = rt::Int::sub(_3, 1usize);
    _25 = _0;
    _26 = _0.wrapping_add(const { rt::pick(12, 16) });
    _6 = f691_take_own(_25, _26, _5);
    _27 = _0;
    _28 = f690_mend(_27, _5);
    _2 = _6;
    return _2;
}

/// `std::collections::btree_map::raw::lose_one<std::string::String, u64, impl std::string::String::impl-Drop, impl core::ops::impl-Drop-for-T<u64>>`
#[inline]
pub unsafe fn f616_lose_one(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _2: bool;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    _3 = _0;
    _2 = f692_shrink(_3);
    _5 = _1.cast::<usize>().read();
    _4 = f203_one_fewer(_5);
    _1.cast::<usize>().write(_4);
    return ();
}

/// `core::mem::swapping::swap_values<std::collections::btree_map::row::Row<std::string::String, boy_core::input::Change>>`
pub unsafe fn f617_swap_values(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _2: T29_Row;
    let mut _3: *mut u8;
    let mut _4: T29_Row;
    let mut _5: *mut u8;
    let mut _6: ();
    let mut _7: ();
    _3 = _0;
    _2 = _3.cast::<T29_Row>().read();
    _5 = _1;
    _4 = _5.cast::<T29_Row>().read();
    _0.cast::<T29_Row>().write(_4);
    _6 = ();
    _1.cast::<T29_Row>().write(_2);
    _7 = ();
    return ();
}

/// `core::panicking::aborting_caller`
#[inline]
pub unsafe fn f618_aborting_caller(mut _0: T160_Location) -> T160_Location {
    let mut _1: T160_Location;
    _1 = _0;
    return _1;
}

/// `core::panicking::impl-Location::text`
pub unsafe fn f619_text(mut _0: *mut u8) -> T196_LocationText {
    let mut _1: T196_LocationText;
    let mut _2: *mut u8;
    let mut _3: usize;
    let mut _4: T203_generated_5515cc7a453fbe40;
    let mut _5: [u8; 277];
    let mut _6: [u8; 277];
    let mut _7: *mut u8;
    let mut _8: u64;
    let mut _9: *mut u8;
    let mut _10: T4_RefSlice;
    let mut _11: T4_RefSlice;
    let mut _12: [u8; 256];
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    let mut _15: T96_generated_5515cc7a453fbe40;
    let mut _16: T4_RefSlice;
    let mut _17: T96_generated_5515cc7a453fbe40;
    let mut _18: usize;
    let mut _19: usize;
    let mut _20: u8;
    let mut _21: usize;
    let mut _22: T4_RefSlice;
    let mut _23: *mut u8;
    let mut _24: *mut u8;
    let mut _25: usize;
    let mut _26: T4_RefSlice;
    let mut _27: usize;
    let mut _28: T4_RefSlice;
    let mut _29: *mut u8;
    let mut _30: *mut u8;
    let mut _31: usize;
    let mut _32: u64;
    let mut _33: u64;
    let mut _34: usize;
    let mut _35: T4_RefSlice;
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
        _4 = T203_generated_5515cc7a453fbe40 { f0: _5, f1: 0usize };
        _6 = _4.f0;
        _2.cast::<[u8; 277]>().write(_6);
        _3 = _4.f1;
        'b0: {
            'b1: {
                _45 = <T160_Location as rt::Enum>::variant(_0, true);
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
                    _12 = f693_bytes_of(_7);
                    _9.cast::<[u8; 256]>().write(_12);
                    _14 = _9;
                    _13 = _14;
                    _44 = 256usize;
                    _10 = T4_RefSlice { f0: rt::non_null_field(_13), f1: _44 };
                    _17 = f99_split_at(_10, 1usize);
                    _16 = _17.f1;
                    _19 = 0usize;
                    _48 = _9.wrapping_add(_19);
                    _20 = _48.read();
                    _18 = _20 as usize;
                    _15 = f99_split_at(_16, _18);
                    _11 = _15.f0;
                    _24 = _2;
                    _23 = _24;
                    _44 = 277usize;
                    _22 = T4_RefSlice { f0: rt::non_null_field(_23), f1: _44 };
                    _25 = _3;
                    _44 = _11.f1;
                    _42 = _11.f0;
                    _26 = T4_RefSlice { f0: rt::non_null_field(_42), f1: _44 };
                    _21 = f694_append(_22, _25, _26);
                    _3 = _21;
                    _30 = _2;
                    _29 = _30;
                    _44 = 277usize;
                    _28 = T4_RefSlice { f0: rt::non_null_field(_29), f1: _44 };
                    _31 = _3;
                    _33 = rt::Int::shr(_8, 32i32 as u64);
                    _32 = rt::Int::add(_33, 1u64);
                    _27 = f695_append_number(_28, _31, _32);
                    _3 = _27;
                    _37 = _2;
                    _36 = _37;
                    _44 = 277usize;
                    _35 = T4_RefSlice { f0: rt::non_null_field(_36), f1: _44 };
                    _38 = _3;
                    _40 = _8 & 4294967295u64;
                    _39 = rt::Int::add(_40, 1u64);
                    _34 = f695_append_number(_35, _38, _39);
                    _3 = _34;
                }
                break 'b0;
            }
        }
        _41 = _2.cast::<[u8; 277]>().read();
        _1 = T196_LocationText { f0: _41, f1: _3 };
    }
    return _1;
}

/// `core::panicking::impl-LocationText::as_bytes`
pub unsafe fn f620_as_bytes(mut _0: *mut u8) -> T4_RefSlice {
    let mut _1: T4_RefSlice;
    let mut _2: T4_RefSlice;
    let mut _3: T4_RefSlice;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: T4_RefSlice;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: T4_RefSlice;
    let mut _11: *mut u8;
    let mut _12: T4_RefSlice;
    let mut _13: usize;
    let mut _14: T96_generated_5515cc7a453fbe40;
    let mut _15: T4_RefSlice;
    let mut _16: *mut u8;
    let mut _18: usize;
    _5 = _0.wrapping_add(const { rt::pick(4, 8) });
    _4 = _5;
    _18 = 277usize;
    _3 = T4_RefSlice { f0: rt::non_null_field(_4), f1: _18 };
    _8 = _0.cast::<usize>().read();
    _9 = f97_len(_3);
    _7 = _8 <= _9;
    if _7 {
        {
            let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
            _11 = (&raw mut storage).cast::<u8>();
            _12 = _3;
            _13 = _0.cast::<usize>().read();
            _14 = f99_split_at(_12, _13);
            _11.cast::<T96_generated_5515cc7a453fbe40>().write(_14);
            _18 = _11.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
            _16 = rt::non_null(_11.cast::<*mut u8>().read());
            _10 = T4_RefSlice { f0: rt::non_null_field(_16), f1: _18 };
        }
        _18 = _10.f1;
        _16 = _10.f0;
        _6 = T4_RefSlice { f0: rt::non_null_field(_16), f1: _18 };
    } else {
        _18 = _3.f1;
        _16 = _3.f0;
        _15 = T4_RefSlice { f0: rt::non_null_field(_16), f1: _18 };
        _18 = _15.f1;
        _16 = _15.f0;
        _6 = T4_RefSlice { f0: rt::non_null_field(_16), f1: _18 };
    }
    _18 = _6.f1;
    _16 = _6.f0;
    _2 = T4_RefSlice { f0: rt::non_null_field(_16), f1: _18 };
    _18 = _2.f1;
    _16 = _2.f0;
    _1 = T4_RefSlice { f0: rt::non_null_field(_16), f1: _18 };
    return _1;
}

/// `core::panicking::abort_at`
#[inline(never)]
pub unsafe fn f621_abort_at(mut _0: T3_RefStr, mut _1: T4_RefSlice) -> T140_generated_7f443bcd057b90f4 {
    let mut _2: T140_generated_7f443bcd057b90f4;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: T4_RefSlice;
    let mut _6: [u8; 1024];
    let mut _7: T4_RefSlice;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T4_RefSlice;
    let mut _11: T4_RefSlice;
    let mut _12: T3_RefStr;
    let mut _13: *mut u8;
    let mut _14: T4_RefSlice;
    let mut _15: bool;
    let mut _16: usize;
    let mut _17: usize;
    let mut _18: T4_RefSlice;
    let mut _19: *mut u8;
    let mut _20: *mut u8;
    let mut _21: usize;
    let mut _22: T4_RefSlice;
    let mut _23: T4_RefSlice;
    let mut _24: T3_RefStr;
    let mut _25: *mut u8;
    let mut _26: T4_RefSlice;
    let mut _27: usize;
    let mut _28: T4_RefSlice;
    let mut _29: *mut u8;
    let mut _30: *mut u8;
    let mut _31: usize;
    let mut _32: T4_RefSlice;
    let mut _33: T4_RefSlice;
    let mut _34: T3_RefStr;
    let mut _35: *mut u8;
    let mut _36: T4_RefSlice;
    let mut _37: usize;
    let mut _38: T4_RefSlice;
    let mut _39: *mut u8;
    let mut _40: *mut u8;
    let mut _41: usize;
    let mut _42: T4_RefSlice;
    let mut _43: usize;
    let mut _44: T4_RefSlice;
    let mut _45: *mut u8;
    let mut _46: *mut u8;
    let mut _47: usize;
    let mut _48: T4_RefSlice;
    let mut _49: T4_RefSlice;
    let mut _50: T3_RefStr;
    let mut _51: *mut u8;
    let mut _52: T4_RefSlice;
    let mut _53: usize;
    let mut _54: T4_RefSlice;
    let mut _55: *mut u8;
    let mut _56: *mut u8;
    let mut _57: usize;
    let mut _58: T4_RefSlice;
    let mut _59: T4_RefSlice;
    let mut _60: usize;
    let mut _61: T4_RefSlice;
    let mut _62: *mut u8;
    let mut _63: *mut u8;
    let mut _64: usize;
    let mut _65: T4_RefSlice;
    let mut _66: T4_RefSlice;
    let mut _67: T3_RefStr;
    let mut _68: *mut u8;
    let mut _69: T4_RefSlice;
    let mut _70: *mut u8;
    let mut _71: *mut u8;
    let mut _72: bool;
    let mut _73: bool;
    let mut _74: usize;
    let mut _75: usize;
    let mut _76: T4_RefSlice;
    let mut _77: *mut u8;
    let mut _78: T140_generated_7f443bcd057b90f4;
    let mut _79: T96_generated_5515cc7a453fbe40;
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
        _7 = T4_RefSlice { f0: rt::non_null_field(_8), f1: _82 };
        _13 = S13_string_0.get();
        _82 = 8usize;
        _14 = T4_RefSlice { f0: rt::non_null_field(_13), f1: _82 };
        _12 = T3_RefStr { f0: _14 };
        _11 = f41_as_bytes(_12);
        _82 = _11.f1;
        _80 = _11.f0;
        _10 = T4_RefSlice { f0: rt::non_null_field(_80), f1: _82 };
        _4 = f694_append(_7, 0usize, _10);
        _16 = f97_len(_1);
        _15 = _16 == 0usize;
        if _15 {
            _20 = _3;
            _19 = _20;
            _82 = 1024usize;
            _18 = T4_RefSlice { f0: rt::non_null_field(_19), f1: _82 };
            _21 = _4;
            _25 = S14_string_1.get();
            _82 = 2usize;
            _26 = T4_RefSlice { f0: rt::non_null_field(_25), f1: _82 };
            _24 = T3_RefStr { f0: _26 };
            _23 = f41_as_bytes(_24);
            _82 = _23.f1;
            _80 = _23.f0;
            _22 = T4_RefSlice { f0: rt::non_null_field(_80), f1: _82 };
            _17 = f694_append(_18, _21, _22);
            _4 = _17;
        } else {
            _30 = _3;
            _29 = _30;
            _82 = 1024usize;
            _28 = T4_RefSlice { f0: rt::non_null_field(_29), f1: _82 };
            _31 = _4;
            _35 = S15_string_2.get();
            _82 = 4usize;
            _36 = T4_RefSlice { f0: rt::non_null_field(_35), f1: _82 };
            _34 = T3_RefStr { f0: _36 };
            _33 = f41_as_bytes(_34);
            _82 = _33.f1;
            _80 = _33.f0;
            _32 = T4_RefSlice { f0: rt::non_null_field(_80), f1: _82 };
            _27 = f694_append(_28, _31, _32);
            _4 = _27;
            _40 = _3;
            _39 = _40;
            _82 = 1024usize;
            _38 = T4_RefSlice { f0: rt::non_null_field(_39), f1: _82 };
            _41 = _4;
            _82 = _1.f1;
            _80 = _1.f0;
            _42 = T4_RefSlice { f0: rt::non_null_field(_80), f1: _82 };
            _37 = f694_append(_38, _41, _42);
            _4 = _37;
            _46 = _3;
            _45 = _46;
            _82 = 1024usize;
            _44 = T4_RefSlice { f0: rt::non_null_field(_45), f1: _82 };
            _47 = _4;
            _51 = S16_string_3.get();
            _82 = 2usize;
            _52 = T4_RefSlice { f0: rt::non_null_field(_51), f1: _82 };
            _50 = T3_RefStr { f0: _52 };
            _49 = f41_as_bytes(_50);
            _82 = _49.f1;
            _80 = _49.f0;
            _48 = T4_RefSlice { f0: rt::non_null_field(_80), f1: _82 };
            _43 = f694_append(_44, _47, _48);
            _4 = _43;
        }
        _56 = _3;
        _55 = _56;
        _82 = 1024usize;
        _54 = T4_RefSlice { f0: rt::non_null_field(_55), f1: _82 };
        _57 = _4;
        _59 = f41_as_bytes(_0);
        _82 = _59.f1;
        _80 = _59.f0;
        _58 = T4_RefSlice { f0: rt::non_null_field(_80), f1: _82 };
        _53 = f694_append(_54, _57, _58);
        _4 = _53;
        _63 = _3;
        _62 = _63;
        _82 = 1024usize;
        _61 = T4_RefSlice { f0: rt::non_null_field(_62), f1: _82 };
        _64 = _4;
        _68 = S17_string_4.get();
        _82 = 1usize;
        _69 = T4_RefSlice { f0: rt::non_null_field(_68), f1: _82 };
        _67 = T3_RefStr { f0: _69 };
        _66 = f41_as_bytes(_67);
        _82 = _66.f1;
        _80 = _66.f0;
        _65 = T4_RefSlice { f0: rt::non_null_field(_80), f1: _82 };
        _60 = f694_append(_61, _64, _65);
        _4 = _60;
        _71 = _3;
        _70 = _71;
        _82 = 1024usize;
        _5 = T4_RefSlice { f0: rt::non_null_field(_70), f1: _82 };
        'b0: {
            'b1: {
                _72 = 0usize < _4;
                if _72 {
                } else {
                    break 'b1;
                }
                _74 = _4;
                _75 = f97_len(_5);
                _73 = _74 <= _75;
                if _73 {
                } else {
                    break 'b1;
                }
                {
                    let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
                    _77 = (&raw mut storage).cast::<u8>();
                    _79 = f99_split_at(_5, _4);
                    _77.cast::<T96_generated_5515cc7a453fbe40>().write(_79);
                    _82 = _77.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                    _80 = rt::non_null(_77.cast::<*mut u8>().read());
                    _76 = T4_RefSlice { f0: rt::non_null_field(_80), f1: _82 };
                    _78 = f696_report(_76);
                }
                rt::unreachable();
            }
        }
        _2 = f687_abort();
    }
    return _2;
}

/// `core::ptr::copy<std::collections::btree_map::node::Node<std::string::String, boy_core::input::Change>>`
/// `core::ptr::copy<std::collections::btree_map::node::Node<std::string::String, boy_core::anarchy::Player>>`
/// `core::ptr::copy<std::collections::btree_map::node::Node<std::string::String, u64>>`
pub unsafe fn f622_copy(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: ();
    _4 = size_of::<T28_Node>();
    _3 = rt::Int::mul(_2, _4);
    _5 = rt::copy_bytes(_0, _1, _3);
    return ();
}

/// `std::collections::btree_map::search::search_along<std::string::String, boy_core::anarchy::Player, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<std::string::String, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<std::string::String, impl std::string::impl-Ord-for-String>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<std::string::String, impl std::string::impl-Ord-for-String>>>`
#[inline(always)]
pub unsafe fn f623_search_along(mut _0: *mut u8, mut _1: T33_Trend, mut _2: usize, mut _3: T30_Block) -> T165_Result {
    let mut _4: T165_Result;
    let mut _5: T4_RefSlice;
    let mut _6: T4_RefSlice;
    let mut _7: *mut u8;
    let mut _9: usize;
    _6 = f455_keys(_0);
    _9 = _6.f1;
    _7 = _6.f0;
    _5 = T4_RefSlice { f0: rt::non_null_field(_7), f1: _9 };
    _4 = f683_follow(_5, _1, _2, _3);
    return _4;
}

/// `std::collections::btree_map::room::close<std::string::String, boy_core::anarchy::Player>`
#[inline]
pub unsafe fn f624_close(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: *mut u8, mut _4: usize, mut _5: usize) -> () {
    let mut _6: usize;
    let mut _7: T4_RefSlice;
    let mut _8: T4_RefSlice;
    let mut _9: u16;
    let mut _10: T96_generated_5515cc7a453fbe40;
    let mut _12: *mut u8;
    let mut _13: usize;
    let mut _14: u16;
    let mut _15: bool;
    let mut _16: bool;
    let mut _17: usize;
    let mut _19: T4_RefSlice;
    let mut _20: T4_RefSlice;
    let mut _21: ();
    let mut _23: T4_RefSlice;
    let mut _24: T4_RefSlice;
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
    _10 = f534_slots_mut_by(_12, _6, _2, _13);
    _7 = _10.f0;
    _8 = _10.f1;
    _17 = rt::Int::add(_4, 1usize);
    _16 = f697_is_near_front(_5, _17);
    _15 = !_16;
    if _15 {
        _38 = _8.f1;
        _36 = _8.f0;
        _20 = T4_RefSlice { f0: rt::non_null_field(_36), f1: _38 };
        _38 = _7.f1;
        _36 = _7.f0;
        _19 = T4_RefSlice { f0: rt::non_null_field(_36), f1: _38 };
        _21 = f698_close(_19, _20, _5, _4);
        return ();
    }
    _38 = _8.f1;
    _36 = _8.f0;
    _24 = T4_RefSlice { f0: rt::non_null_field(_36), f1: _38 };
    _38 = _7.f1;
    _36 = _7.f0;
    _23 = T4_RefSlice { f0: rt::non_null_field(_36), f1: _38 };
    _25 = f699_raise(_23, _24, 0usize, 0usize, _5);
    _28 = rt::Int::add(_6, 1usize);
    _27 = _0;
    _29 = f294_move_start(_27, _6, _28);
    _30 = _1.cast::<u16>().read();
    _31 = rt::Int::add(_30, 1u16);
    _1.cast::<u16>().write(_31);
    _34 = _0;
    _35 = rt::Int::add(_6, 1usize);
    _33 = f566_shortcut(_34, _35, _2);
    _32 = rt::exact!(_33, usize, u16);
    _3.cast::<u16>().write(_32);
    return ();
}

/// `std::collections::btree_map::editing::impl-Node-K-V::remove_at<std::string::String, boy_core::anarchy::Player, impl std::string::String::impl-Drop, impl boy_core::anarchy::Player::impl-Drop>`
pub unsafe fn f625_remove_at(mut _0: *mut u8, mut _1: T73_Position) -> T60_generated_5515cc7a453fbe40 {
    let mut _2: T60_generated_5515cc7a453fbe40;
    let mut _3: usize;
    let mut _4: T73_Position;
    let mut _5: usize;
    let mut _6: T60_generated_5515cc7a453fbe40;
    let mut _7: T155_generated_5515cc7a453fbe40;
    let mut _8: bool;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _11: T140_generated_7f443bcd057b90f4;
    let mut _12: bool;
    let mut _13: u64;
    let mut _14: T60_generated_5515cc7a453fbe40;
    let mut _15: *mut u8;
    let mut _16: T4_RefSlice;
    let mut _17: *mut u8;
    let mut _18: T4_RefSlice;
    let mut _19: *mut u8;
    let mut _20: *mut u8;
    let mut _21: ();
    let mut _22: T60_generated_5515cc7a453fbe40;
    let mut _23: bool;
    let mut _24: T140_generated_7f443bcd057b90f4;
    let mut _25: *mut u8;
    let mut _26: *mut u8;
    let mut _27: *mut u8;
    let mut _28: ();
    let mut _29: *mut u8;
    let mut _31: usize;
    _7 = f393_split(_1);
    _3 = _7.f0;
    _4 = _7.f1;
    _10 = _0;
    _9 = f201_len(_10);
    _8 = _3 <= _9;
    if _8 {
    } else {
        _11 = f687_abort();
        rt::unreachable();
    }
    _13 = _4.f0;
    _12 = _13 != 0u64;
    if _12 {
        _17 = _0.wrapping_add(const { rt::pick(12, 16) });
        _16 = f688_as_mut_slice(_17);
        _31 = _16.f1;
        _29 = _16.f0;
        _18 = T4_RefSlice { f0: rt::non_null_field(_29), f1: _31 };
        _15 = f689_checked_index_mut(_18, _3);
        _19 = _15;
        _14 = f625_remove_at(_19, _4);
        _20 = _0;
        _21 = f702_mend(_20, _3);
        _22 = _14;
        return _22;
    }
    _23 = 0usize < _3;
    if _23 {
    } else {
        _24 = f687_abort();
        rt::unreachable();
    }
    _5 = rt::Int::sub(_3, 1usize);
    _25 = _0;
    _26 = _0.wrapping_add(const { rt::pick(12, 16) });
    _6 = f703_take_own(_25, _26, _5);
    _27 = _0;
    _28 = f702_mend(_27, _5);
    _2 = _6;
    return _2;
}

/// `std::collections::btree_map::raw::lose_one<std::string::String, boy_core::anarchy::Player, impl std::string::String::impl-Drop, impl boy_core::anarchy::Player::impl-Drop>`
#[inline]
pub unsafe fn f626_lose_one(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _2: bool;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    _3 = _0;
    _2 = f704_shrink(_3);
    _5 = _1.cast::<usize>().read();
    _4 = f203_one_fewer(_5);
    _1.cast::<usize>().write(_4);
    return ();
}

/// `std::collections::btree_map::search::follow<std::string::String, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<std::string::String, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<std::string::String, impl std::string::impl-Ord-for-String>>>`
#[inline(always)]
pub unsafe fn f627_follow(mut _0: T4_RefSlice, mut _1: T33_Trend, mut _2: usize, mut _3: T90_Box) -> T165_Result {
    let mut _4: T165_Result;
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: u16;
    let mut _10: u16;
    let mut _11: usize;
    let mut _12: bool;
    let mut _13: u16;
    let mut _14: T205_Ordering;
    let mut _15: T4_RefSlice;
    let mut _17: bool;
    let mut _18: T165_Result;
    let mut _19: T165_Result;
    let mut _21: bool;
    let mut _22: usize;
    let mut _23: T165_Result;
    let mut _24: T4_RefSlice;
    let mut _25: *mut u8;
    let mut _27: usize;
    let mut _28: u32;
    _5 = f97_len(_0);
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
            _15 = T4_RefSlice { f0: rt::non_null_field(_25), f1: _27 };
            _14 = f705_probe(_15, _11, _3);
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
                            _18 = T165_Result::v1(0usize);
                            return _18;
                        }
                    }
                    1 => {
                        'b6: {
                            _19 = T165_Result::v0(_11);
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
                            _23 = T165_Result::v1(_5);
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
    _24 = T4_RefSlice { f0: rt::non_null_field(_25), f1: _27 };
    _4 = f706_search(_24, _2, _3);
    return _4;
}

/// `core::slice::from_raw_parts_mut<core::slot::Slot<boy_core::anarchy::Player>>`
#[inline]
pub unsafe fn f628_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T4_RefSlice {
    let mut _2: T4_RefSlice;
    let mut _3: T4_RefSlice;
    let mut _4: usize;
    let mut _5: T4_RefSlice;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _9: usize;
    _4 = size_of::<[T178_Slot; 0]>();
    _6 = _0;
    _5 = T4_RefSlice { f0: rt::non_null_field(_6), f1: _1 };
    _9 = _5.f1;
    _7 = _5.f0;
    _3 = T4_RefSlice { f0: rt::non_null_field(_7), f1: _9 };
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T4_RefSlice { f0: rt::non_null_field(_7), f1: _9 };
    return _2;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::insert_seldom<std::string::String, boy_core::anarchy::Player>`
#[inline(never)]
pub unsafe fn f629_insert_seldom(mut _0: *mut u8, mut _1: usize, mut _2: T60_generated_5515cc7a453fbe40) -> () {
    let mut _3: T12_String;
    let mut _4: T61_Player;
    let mut _5: *mut u8;
    let mut _6: ();
    _3 = _2.f0;
    _4 = _2.f1;
    _5 = _0;
    _6 = f443_insert(_5, _1, _3, _4);
    return ();
}

/// `std::collections::btree_map::node::impl-Node-K-V::split_child<std::string::String, boy_core::anarchy::Player>`
pub unsafe fn f630_split_child(mut _0: *mut u8, mut _1: usize, mut _2: usize, mut _3: usize) -> bool {
    let mut _4: bool;
    let mut _5: T60_generated_5515cc7a453fbe40;
    let mut _6: T28_Node;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: T206_Option;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _15: *mut u8;
    let mut _16: usize;
    let mut _17: T28_Node;
    let mut _18: ();
    let mut _19: T160_Location;
    let mut _23: u32;
    'b0: {
        'b1: {
            {
                let mut storage = core::mem::MaybeUninit::<T206_Option>::uninit();
                _7 = (&raw mut storage).cast::<u8>();
                _9 = _0.wrapping_add(const { rt::pick(12, 16) });
                _8 = f289_at_mut(_9, _1);
                _10 = _8;
                _11 = f707_split(_10, _2, _3);
                _7.cast::<T206_Option>().write(_11);
                _23 = <T206_Option as rt::Enum>::variant(_7, true);
                match _23 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b1;
                    }
                }
                _5 = _7.cast::<T60_generated_5515cc7a453fbe40>().read();
                _6 = _7.wrapping_add(const { rt::pick_layout(176, 192, 208) }).cast::<T28_Node>().read();
            }
            break 'b0;
        }
        return false;
    }
    _12 = _0;
    _13 = f629_insert_seldom(_12, _1, _5);
    _16 = rt::Int::add(_1, 1usize);
    _17 = _6;
    _15 = _0.wrapping_add(const { rt::pick(12, 16) });
    _19 = T160_Location::v0();
    _18 = f597_insert(_15, _16, _17, _19);
    _4 = true;
    return _4;
}

/// `std::collections::btree_map::shifting::is_light<std::string::String, boy_core::anarchy::Player>`
#[inline(always)]
pub unsafe fn f635_is_light() -> bool {
    let mut _0: bool;
    let mut _1: usize;
    let mut _2: usize;
    let mut _3: usize;
    _2 = f602_size_of();
    _3 = f711_size_of();
    _1 = f498_wrapping_add(_2, _3);
    _0 = _1 <= 16usize;
    return _0;
}

/// `std::collections::btree_map::room::try_reserve<std::string::String, boy_core::anarchy::Player>`
#[inline(always)]
pub unsafe fn f636_try_reserve(mut _0: *mut u8, mut _1: *mut u8, mut _2: *mut u8, mut _3: *mut u8, mut _4: usize, mut _5: usize) -> bool {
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
    let mut _22: T1_Wake;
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
    _22 = T1_Wake::v0();
    _15 = _0;
    _17 = _1;
    _19 = _2;
    _21 = _3;
    _6 = f712_try_make_room(_15, _17, _19, _21, _4, _5, _22);
    return _6;
}

/// `std::collections::btree_map::room::try_shift<std::string::String, boy_core::anarchy::Player>`
#[inline(always)]
pub unsafe fn f637_try_shift(mut _0: *mut u8, mut _1: *mut u8, mut _2: *mut u8, mut _3: *mut u8, mut _4: usize, mut _5: usize) -> bool {
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: T4_RefSlice;
    let mut _10: T4_RefSlice;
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
    let mut _27: T1_Wake;
    let mut _29: *mut u8;
    let mut _31: *mut u8;
    let mut _32: usize;
    let mut _33: *mut u8;
    let mut _34: ();
    let mut _35: u16;
    let mut _36: bool;
    let mut _37: T1_Wake;
    let mut _38: bool;
    let mut _39: bool;
    let mut _40: bool;
    let mut _42: *mut u8;
    let mut _44: *mut u8;
    let mut _46: *mut u8;
    let mut _47: *mut u8;
    let mut _48: T1_Wake;
    let mut _49: T96_generated_5515cc7a453fbe40;
    let mut _51: *mut u8;
    let mut _52: usize;
    let mut _53: usize;
    let mut _54: usize;
    let mut _55: u16;
    let mut _56: u16;
    let mut _57: u16;
    let mut _59: T4_RefSlice;
    let mut _60: T4_RefSlice;
    let mut _61: ();
    let mut _62: *mut u8;
    let mut _64: usize;
    _11 = _1.cast::<u16>().read();
    _7 = _11 as usize;
    _14 = _2.cast::<u16>().read();
    _13 = _14 as usize;
    _12 = rt::Int::sub(_13, _7);
    _8 = rt::Int::sub(_12, _4);
    _15 = f713_opens_front(_5, _4, _7, _8);
    if _15 {
        'b0: {
            'b1: {
                _16 = _7 == 0usize;
                if _16 {
                } else {
                    break 'b1;
                }
                _27 = T1_Wake::v1();
                _20 = _0;
                _22 = _1;
                _24 = _2;
                _26 = _3;
                _18 = f712_try_make_room(_20, _22, _24, _26, _4, 1usize, _27);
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
        _34 = f714_open_front(_29, _31, _32, _33, _4, _5);
        return true;
    }
    _36 = _8 == 0usize;
    if _36 {
        _38 = f715_is_two_sided(_4);
        if _38 {
            _37 = T1_Wake::v2();
        } else {
            _37 = T1_Wake::v0();
        }
        _47 = _3;
        _48 = _37;
        _42 = _0;
        _44 = _1;
        _46 = _2;
        _40 = f712_try_make_room(_42, _44, _46, _47, _4, 1usize, _48);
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
    _49 = f534_slots_mut_by(_51, _52, _53, _54);
    _9 = _49.f0;
    _10 = _49.f1;
    _64 = _10.f1;
    _62 = _10.f0;
    _60 = T4_RefSlice { f0: rt::non_null_field(_62), f1: _64 };
    _64 = _9.f1;
    _62 = _9.f0;
    _59 = T4_RefSlice { f0: rt::non_null_field(_62), f1: _64 };
    _61 = f716_open(_59, _60, _5, _4);
    _6 = true;
    return _6;
}

/// `std::collections::btree_map::raw::impl-RawMap-K-V-2::hold<std::string::String, u64, impl std::string::impl-Ord-for-String>`
#[inline]
pub unsafe fn f638_hold(mut _0: *mut u8, mut _1: *mut u8, mut _2: *mut u8) -> T139_Option {
    let mut _3: T139_Option;
    let mut _5: *mut u8;
    let mut _6: T90_Box;
    let mut _7: T10_Global;
    let mut _8: *mut u8;
    _7 = T10_Global {  };
    _6 = T90_Box { f0: rt::non_null_field(_1), f1: _7 };
    _8 = _2;
    _5 = _0;
    _3 = f717_hold_by(_5, _6, _8);
    return _3;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::insert_seldom<std::string::String, u64>`
#[inline(never)]
pub unsafe fn f639_insert_seldom(mut _0: *mut u8, mut _1: usize, mut _2: T145_generated_5515cc7a453fbe40) -> () {
    let mut _3: T12_String;
    let mut _4: u64;
    let mut _5: *mut u8;
    let mut _6: ();
    _3 = _2.f0;
    _4 = _2.f1;
    _5 = _0;
    _6 = f448_insert(_5, _1, _3, _4);
    return ();
}

/// `std::collections::btree_map::node::impl-Node-K-V::split_child<std::string::String, u64>`
pub unsafe fn f640_split_child(mut _0: *mut u8, mut _1: usize, mut _2: usize, mut _3: usize) -> bool {
    let mut _4: bool;
    let mut _5: T145_generated_5515cc7a453fbe40;
    let mut _6: T28_Node;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: T208_Option;
    let mut _12: *mut u8;
    let mut _13: ();
    let mut _15: *mut u8;
    let mut _16: usize;
    let mut _17: T28_Node;
    let mut _18: ();
    let mut _19: T160_Location;
    let mut _23: u32;
    'b0: {
        'b1: {
            {
                let mut storage = core::mem::MaybeUninit::<T208_Option>::uninit();
                _7 = (&raw mut storage).cast::<u8>();
                _9 = _0.wrapping_add(const { rt::pick(12, 16) });
                _8 = f289_at_mut(_9, _1);
                _10 = _8;
                _11 = f718_split(_10, _2, _3);
                _7.cast::<T208_Option>().write(_11);
                _23 = <T208_Option as rt::Enum>::variant(_7, true);
                match _23 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b1;
                    }
                }
                _5 = _7.cast::<T145_generated_5515cc7a453fbe40>().read();
                _6 = _7.wrapping_add(const { rt::pick_layout(20, 24, 32) }).cast::<T28_Node>().read();
            }
            break 'b0;
        }
        return false;
    }
    _12 = _0;
    _13 = f639_insert_seldom(_12, _1, _5);
    _16 = rt::Int::add(_1, 1usize);
    _17 = _6;
    _15 = _0.wrapping_add(const { rt::pick(12, 16) });
    _19 = T160_Location::v0();
    _18 = f597_insert(_15, _16, _17, _19);
    _4 = true;
    return _4;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::hold<std::string::String, u64>`
#[inline(always)]
pub unsafe fn f645_hold(mut _0: *mut u8, mut _1: usize) -> T135_generated_5515cc7a453fbe40 {
    let mut _2: T135_generated_5515cc7a453fbe40;
    let mut _3: T4_RefSlice;
    let mut _4: T4_RefSlice;
    let mut _5: T96_generated_5515cc7a453fbe40;
    let mut _7: *mut u8;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: u16;
    let mut _12: u16;
    let mut _13: u16;
    let mut _14: T30_Block;
    let mut _15: *mut u8;
    let mut _16: usize;
    let mut _17: *mut u8;
    let mut _18: *mut u8;
    let mut _19: usize;
    let mut _20: *mut u8;
    let mut _21: *mut u8;
    let mut _23: usize;
    let mut _27: *mut u8;
    _11 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _8 = _11 as usize;
    _12 = _0.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _9 = _12 as usize;
    _13 = _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _10 = _13 as usize;
    _7 = _0;
    _5 = f548_slots_mut_by(_7, _8, _9, _10);
    _3 = _5.f0;
    _4 = _5.f1;
    _16 = _1;
    _23 = _3.f1;
    _21 = _3.f0;
    _23 = rt::Int::sub(_23, _16);
    _23 = rt::Int::sub(_23, 1usize);
    _27 = _21.cast::<T126_Slot>().wrapping_add(_16).cast::<u8>();
    _17 = _27;
    _15 = f405_get(_17);
    _14 = f601_new(_15);
    _19 = _1;
    _23 = _4.f1;
    _21 = _4.f0;
    _23 = rt::Int::sub(_23, _19);
    _23 = rt::Int::sub(_23, 1usize);
    _27 = _21.cast::<T181_Slot>().wrapping_add(_19).cast::<u8>();
    _20 = _27;
    _18 = f405_get(_20);
    _2 = T135_generated_5515cc7a453fbe40 { f0: _14, f1: rt::non_null_field(_18) };
    return _2;
}

/// `std::collections::btree_map::shifting::is_light<std::string::String, u64>`
#[inline(always)]
pub unsafe fn f646_is_light() -> bool {
    let mut _0: bool;
    let mut _1: usize;
    let mut _2: usize;
    let mut _3: usize;
    _2 = f602_size_of();
    _3 = f722_size_of();
    _1 = f498_wrapping_add(_2, _3);
    _0 = _1 <= 16usize;
    return _0;
}

/// `std::collections::btree_map::room::try_reserve<std::string::String, u64>`
#[inline(always)]
pub unsafe fn f647_try_reserve(mut _0: *mut u8, mut _1: *mut u8, mut _2: *mut u8, mut _3: *mut u8, mut _4: usize, mut _5: usize) -> bool {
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
    let mut _22: T1_Wake;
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
    _22 = T1_Wake::v0();
    _15 = _0;
    _17 = _1;
    _19 = _2;
    _21 = _3;
    _6 = f723_try_make_room(_15, _17, _19, _21, _4, _5, _22);
    return _6;
}

/// `std::collections::btree_map::room::try_shift<std::string::String, u64>`
#[inline(always)]
pub unsafe fn f648_try_shift(mut _0: *mut u8, mut _1: *mut u8, mut _2: *mut u8, mut _3: *mut u8, mut _4: usize, mut _5: usize) -> bool {
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: T4_RefSlice;
    let mut _10: T4_RefSlice;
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
    let mut _27: T1_Wake;
    let mut _29: *mut u8;
    let mut _31: *mut u8;
    let mut _32: usize;
    let mut _33: *mut u8;
    let mut _34: ();
    let mut _35: u16;
    let mut _36: bool;
    let mut _37: T1_Wake;
    let mut _38: bool;
    let mut _39: bool;
    let mut _40: bool;
    let mut _42: *mut u8;
    let mut _44: *mut u8;
    let mut _46: *mut u8;
    let mut _47: *mut u8;
    let mut _48: T1_Wake;
    let mut _49: T96_generated_5515cc7a453fbe40;
    let mut _51: *mut u8;
    let mut _52: usize;
    let mut _53: usize;
    let mut _54: usize;
    let mut _55: u16;
    let mut _56: u16;
    let mut _57: u16;
    let mut _59: T4_RefSlice;
    let mut _60: T4_RefSlice;
    let mut _61: ();
    let mut _62: *mut u8;
    let mut _64: usize;
    _11 = _1.cast::<u16>().read();
    _7 = _11 as usize;
    _14 = _2.cast::<u16>().read();
    _13 = _14 as usize;
    _12 = rt::Int::sub(_13, _7);
    _8 = rt::Int::sub(_12, _4);
    _15 = f724_opens_front(_5, _4, _7, _8);
    if _15 {
        'b0: {
            'b1: {
                _16 = _7 == 0usize;
                if _16 {
                } else {
                    break 'b1;
                }
                _27 = T1_Wake::v1();
                _20 = _0;
                _22 = _1;
                _24 = _2;
                _26 = _3;
                _18 = f723_try_make_room(_20, _22, _24, _26, _4, 1usize, _27);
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
        _34 = f725_open_front(_29, _31, _32, _33, _4, _5);
        return true;
    }
    _36 = _8 == 0usize;
    if _36 {
        _38 = f726_is_two_sided(_4);
        if _38 {
            _37 = T1_Wake::v2();
        } else {
            _37 = T1_Wake::v0();
        }
        _47 = _3;
        _48 = _37;
        _42 = _0;
        _44 = _1;
        _46 = _2;
        _40 = f723_try_make_room(_42, _44, _46, _47, _4, 1usize, _48);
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
    _49 = f548_slots_mut_by(_51, _52, _53, _54);
    _9 = _49.f0;
    _10 = _49.f1;
    _64 = _10.f1;
    _62 = _10.f0;
    _60 = T4_RefSlice { f0: rt::non_null_field(_62), f1: _64 };
    _64 = _9.f1;
    _62 = _9.f0;
    _59 = T4_RefSlice { f0: rt::non_null_field(_62), f1: _64 };
    _61 = f727_open(_59, _60, _5, _4);
    _6 = true;
    return _6;
}

/// `core::slice::from_raw_parts_mut<core::slot::Slot<u64>>`
#[inline]
pub unsafe fn f649_from_raw_parts_mut(mut _0: *mut u8, mut _1: usize) -> T4_RefSlice {
    let mut _2: T4_RefSlice;
    let mut _3: T4_RefSlice;
    let mut _4: usize;
    let mut _5: T4_RefSlice;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _9: usize;
    _4 = size_of::<[T181_Slot; 0]>();
    _6 = _0;
    _5 = T4_RefSlice { f0: rt::non_null_field(_6), f1: _1 };
    _9 = _5.f1;
    _7 = _5.f0;
    _3 = T4_RefSlice { f0: rt::non_null_field(_7), f1: _9 };
    _9 = _3.f1;
    _7 = _3.f0;
    _2 = T4_RefSlice { f0: rt::non_null_field(_7), f1: _9 };
    return _2;
}

/// `std::collections::btree_map::by_key::look_up<std::string::String, boy_core::anarchy::Player, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<std::string::String, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<std::string::String, impl std::string::impl-Ord-for-String>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<std::string::String, impl std::string::impl-Ord-for-String>>>`
#[inline(always)]
pub unsafe fn f650_look_up(mut _0: *mut u8, mut _1: usize, mut _2: T30_Block) -> T92_Option {
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: T165_Result;
    let mut _7: *mut u8;
    let mut _8: usize;
    let mut _9: T92_Option;
    let mut _10: T93_generated_5515cc7a453fbe40;
    let mut _11: *mut u8;
    let mut _12: usize;
    let mut _13: bool;
    let mut _14: usize;
    let mut _15: *mut u8;
    let mut _16: T92_Option;
    let mut _17: *mut u8;
    let mut _18: *mut u8;
    let mut _22: u32;
    _4 = _0;
    'b0: {
        'l1: loop {
            _7 = _4;
            _6 = f728_search_by(_7, _1, _2);
            _22 = rt::Enum::variant_of(&_6);
            match _22 as u32 {
                0 => {
                    _8 = rt::field::<_, usize>(&_6, 0, const { rt::pick(4, 8) });
                    _11 = _4;
                    _10 = f729_at(_11, _8);
                    _9 = T92_Option::v1(_10);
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
            _14 = f102_len(_15);
            _13 = _14 == 0usize;
            if _13 {
                _16 = T92_Option::v0();
                return _16;
            }
            _18 = _4.wrapping_add(const { rt::pick(12, 16) });
            _17 = f289_at_mut(_18, _5);
            _4 = _17;
        }
    }
    rt::unreachable()
}

#[cfg(target_pointer_width = "32")]
pub use self::f555_element as f653_element;
#[cfg(target_pointer_width = "64")]
/// `core::slice::element<core::slot::Slot<std::string::String>>`
#[inline]
pub unsafe fn f653_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: *mut u8;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T126_Slot>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _8 = _3.with_addr(_4);
    _2 = _8;
    return _2;
}

/// `core::slice::element<core::slot::Slot<boy_core::anarchy::Player>>`
#[inline]
pub unsafe fn f654_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: *mut u8;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T178_Slot>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _8 = _3.with_addr(_4);
    _2 = _8;
    return _2;
}

/// `core::num::unsigned::arithmetic::impl-usize::checked_add`
#[inline]
pub unsafe fn f655_checked_add(mut _0: usize, mut _1: usize) -> T197_Option {
    let mut _2: T197_Option;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: usize;
    _4 = !_0;
    _3 = _1 > _4;
    if _3 {
        _2 = T197_Option::v0();
    } else {
        _5 = rt::Int::add(_0, _1);
        _2 = T197_Option::v1(_5);
    }
    return _2;
}

/// `core::num::unsigned::arithmetic::impl-usize::saturating_add`
#[inline]
pub unsafe fn f656_saturating_add(mut _0: usize, mut _1: usize) -> usize {
    let mut _2: usize;
    _2 = _0.saturating_add(_1);
    return _2;
}

/// `core::cmp::scalars::impl-InLanes-for-u8::marks_of_two`
#[inline]
pub unsafe fn f657_marks_of_two(mut _0: T4_RefSlice, mut _1: *mut u8, mut _2: usize) -> u64 {
    let mut _3: u64;
    let mut _4: V210;
    let mut _5: V211;
    let mut _6: [u8; 32];
    let mut _7: T4_RefSlice;
    let mut _8: T4_RefSlice;
    let mut _9: T4_RefSlice;
    let mut _10: T95_generated_5515cc7a453fbe40;
    let mut _11: usize;
    let mut _12: V210;
    let mut _13: V210;
    let mut _14: u8;
    let mut _15: *mut u8;
    let mut _17: usize;
    _17 = _0.f1;
    _15 = _0.f0;
    _9 = T4_RefSlice { f0: rt::non_null_field(_15), f1: _17 };
    _11 = rt::Int::sub(_2, 32usize);
    _10 = T95_generated_5515cc7a453fbe40 { f0: _11, f1: _2 };
    _8 = f658_index(_10, _9);
    _17 = _8.f1;
    _15 = _8.f0;
    _7 = T4_RefSlice { f0: rt::non_null_field(_15), f1: _17 };
    _6 = f730_read_array(_7);
    _4 = V210(_6);
    _12 = _4;
    _14 = _1.read();
    _13 = V210(core::array::from_fn(|i| { _14 }));
    _5 = V211(simd::zip(SET, simd::Op::Eq, _12.0, _13.0, |a, b| if { a == b } { !(0 as i8) } else { 0 }));
    _3 = simd::bitmask(SET, _5.0, |it| it.leading_zeros() == 0);
    return _3;
}

/// `core::slice::index::impl-SliceIndex-a-T-for-Range-usize::index<u8>`
#[inline]
pub unsafe fn f658_index(mut _0: T95_generated_5515cc7a453fbe40, mut _1: T4_RefSlice) -> T4_RefSlice {
    let mut _2: T4_RefSlice;
    let mut _3: T4_RefSlice;
    let mut _4: T4_RefSlice;
    let mut _5: T4_RefSlice;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: *mut u8;
    let mut _10: usize;
    _10 = _1.f1;
    _8 = _1.f0;
    _5 = T4_RefSlice { f0: rt::non_null_field(_8), f1: _10 };
    _6 = _0.f0;
    _7 = _0.f1;
    _4 = f731_between(_5, _6, _7);
    _10 = _4.f1;
    _8 = _4.f0;
    _3 = T4_RefSlice { f0: rt::non_null_field(_8), f1: _10 };
    _10 = _3.f1;
    _8 = _3.f0;
    _2 = T4_RefSlice { f0: rt::non_null_field(_8), f1: _10 };
    return _2;
}

/// `core::slice::copying::read_array<u8, 16>`
#[inline]
pub unsafe fn f659_read_array(mut _0: T4_RefSlice) -> [u8; 16] {
    let mut _1: [u8; 16];
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: *mut u8;
    let mut _5: T4_RefSlice;
    let mut _6: T4_RefSlice;
    let mut _7: *mut u8;
    let mut _8: T4_RefSlice;
    let mut _9: *mut u8;
    let mut _11: usize;
    _3 = 16usize;
    _2 = _3 == 0usize;
    if _2 {
        _5 = f732_empty_mut();
        _11 = _5.f1;
        _9 = _5.f0;
        _6 = T4_RefSlice { f0: rt::non_null_field(_9), f1: _11 };
        _4 = f733_to_mut_array(_6);
        _1 = _4.cast::<[u8; 16]>().read();
    } else {
        _11 = _0.f1;
        _9 = _0.f0;
        _8 = T4_RefSlice { f0: rt::non_null_field(_9), f1: _11 };
        _7 = f734_to_array(_8);
        _1 = _7.cast::<[u8; 16]>().read();
    }
    return _1;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::remove_seldom<std::string::String, boy_core::input::Change>`
#[inline(never)]
pub unsafe fn f660_remove_seldom(mut _0: *mut u8, mut _1: usize) -> T18_generated_5515cc7a453fbe40 {
    let mut _2: T18_generated_5515cc7a453fbe40;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = f735_remove(_3, _1);
    return _2;
}

/// `std::collections::btree_map::node::impl-Node-K-V-2::merge<std::string::String, boy_core::input::Change, impl std::string::String::impl-Drop, impl boy_core::input::Change::impl-Drop>`
pub unsafe fn f661_merge(mut _0: *mut u8, mut _1: T18_generated_5515cc7a453fbe40, mut _2: T28_Node) -> () {
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T29_Row;
    let mut _6: T8_Vec;
    let mut _8: *mut u8;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _11: T18_generated_5515cc7a453fbe40;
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
        let mut storage = core::mem::MaybeUninit::<T29_Row>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T8_Vec>::uninit();
            _4 = (&raw mut storage).cast::<u8>();
            _5 = _2.f0;
            _3.cast::<T29_Row>().write(_5);
            _6 = _2.f1;
            _4.cast::<T8_Vec>().write(_6);
            _10 = _0;
            _9 = f201_len(_10);
            _11 = _1;
            _8 = _0;
            _12 = f497_insert_seldom(_8, _9, _11);
            _15 = _3;
            _14 = _0;
            _16 = f736_append(_14, _15);
            _19 = _4;
            _18 = _0.wrapping_add(const { rt::pick(12, 16) });
            _20 = f737_append(_18, _19);
            _21 = _4;
            _25 = f470_drop(_21);
            _21 = _3;
            _25 = f335_drop(_21);
        }
    }
    return ();
}

/// `std::collections::btree_map::by_key::find_mut<std::string::String, boy_core::input::Change, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<std::string::String, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<std::string::String, impl std::string::impl-Ord-for-String>>>`
#[inline(always)]
pub unsafe fn f662_find_mut(mut _0: *mut u8, mut _1: T33_Trend, mut _2: usize, mut _3: T90_Box) -> T166_generated_6fd323230fcf4bdc {
    let mut _5: *mut u8;
    let mut _6: T99_Duration;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _11: T165_Result;
    let mut _12: *mut u8;
    let mut _13: usize;
    let mut _14: T166_generated_6fd323230fcf4bdc;
    let mut _15: *mut u8;
    let mut _16: T165_Result;
    let mut _17: T73_Position;
    let mut _18: T99_Duration;
    let mut _19: usize;
    let mut _20: usize;
    let mut _21: T166_generated_6fd323230fcf4bdc;
    let mut _22: *mut u8;
    let mut _23: T165_Result;
    let mut _24: T73_Position;
    let mut _25: *mut u8;
    let mut _26: *mut u8;
    let mut _27: T99_Duration;
    let mut _31: u32;
    _5 = _0;
    _6 = f350_root();
    'b0: {
        'l1: loop {
            _10 = _5.wrapping_add(const { rt::pick(12, 16) });
            _9 = f102_len(_10);
            _7 = _9 == 0usize;
            _12 = _5;
            _11 = f738_search_along(_12, _1, _2, _3);
            _31 = rt::Enum::variant_of(&_11);
            match _31 as u32 {
                0 => {
                    _13 = rt::field::<_, usize>(&_11, 0, const { rt::pick(4, 8) });
                    _15 = _5;
                    _16 = T165_Result::v0(_13);
                    _18 = _6;
                    _19 = rt::Int::add(_13, 1usize);
                    _17 = f458_after(_18, _19);
                    _14 = T166_generated_6fd323230fcf4bdc { f0: rt::non_null_field(_15), f1: _16, f2: _17, f3: _7 };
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
                _23 = T165_Result::v1(_8);
                _24 = f458_after(_6, _8);
                _21 = T166_generated_6fd323230fcf4bdc { f0: rt::non_null_field(_22), f1: _23, f2: _24, f3: true };
                return _21;
            }
            _26 = _5.wrapping_add(const { rt::pick(12, 16) });
            _25 = f289_at_mut(_26, _8);
            _5 = _25;
            _27 = f357_to_child(_6, _8);
            _6 = _27;
        }
    }
    rt::unreachable()
}

/// `std::collections::btree_map::node::room_after`
#[inline]
pub unsafe fn f663_room_after(mut _0: usize) -> usize {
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

/// `std::collections::btree_map::row::impl-Row-K-V-2::split_off<std::string::String, boy_core::input::Change>`
pub unsafe fn f664_split_off(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> T29_Row {
    let mut _3: T29_Row;
    let mut _4: *mut u8;
    let mut _5: T29_Row;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: ();
    {
        let mut storage = core::mem::MaybeUninit::<T29_Row>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _5 = f739_with_capacity(_2);
        _4.cast::<T29_Row>().write(_5);
        _8 = _4;
        _7 = _0;
        _9 = f740_move_tail(_7, _1, _8);
        _3 = _4.cast::<T29_Row>().read();
    }
    return _3;
}

/// `std::collections::btree_map::node::tail<std::collections::btree_map::node::Node<std::string::String, boy_core::input::Change>>`
/// `std::collections::btree_map::node::tail<std::collections::btree_map::node::Node<std::string::String, boy_core::anarchy::Player>>`
/// `std::collections::btree_map::node::tail<std::collections::btree_map::node::Node<std::string::String, u64>>`
pub unsafe fn f665_tail(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> T8_Vec {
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
        _6 = f102_len(_7);
        _5 = _6 <= _1;
        if _5 {
            _8 = f312_new();
            return _8;
        }
        _9 = f741_with_capacity(_2);
        _4.cast::<T8_Vec>().write(_9);
        _12 = _4;
        _11 = _0;
        _13 = f742_move_tail(_11, _1, _12);
        _3 = _4.cast::<T8_Vec>().read();
    }
    return _3;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::pop_last<std::string::String, boy_core::input::Change>`
#[inline]
pub unsafe fn f666_pop_last(mut _0: *mut u8) -> T17_Option {
    let mut _1: T17_Option;
    let mut _2: usize;
    let mut _3: T4_RefSlice;
    let mut _4: T4_RefSlice;
    let mut _5: bool;
    let mut _6: u16;
    let mut _7: T17_Option;
    let mut _8: u16;
    let mut _9: u16;
    let mut _10: u16;
    let mut _11: T96_generated_5515cc7a453fbe40;
    let mut _13: *mut u8;
    let mut _14: usize;
    let mut _15: usize;
    let mut _16: usize;
    let mut _17: u16;
    let mut _18: u16;
    let mut _19: u16;
    let mut _20: T18_generated_5515cc7a453fbe40;
    let mut _21: T12_String;
    let mut _22: usize;
    let mut _23: *mut u8;
    let mut _24: T19_Change;
    let mut _25: usize;
    let mut _26: *mut u8;
    let mut _27: *mut u8;
    let mut _29: usize;
    let mut _33: *mut u8;
    _6 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
    _5 = _6 == 0u16;
    if _5 {
        _7 = T17_Option::v0();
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
    _11 = f292_slots_mut_by(_13, _14, _15, _16);
    _3 = _11.f0;
    _4 = _11.f1;
    _22 = _2;
    _29 = _3.f1;
    _27 = _3.f0;
    _29 = rt::Int::sub(_29, _22);
    _29 = rt::Int::sub(_29, 1usize);
    _33 = _27.cast::<T126_Slot>().wrapping_add(_22).cast::<u8>();
    _23 = _33;
    _21 = f233_take(_23);
    _25 = _2;
    _29 = _4.f1;
    _27 = _4.f0;
    _29 = rt::Int::sub(_29, _25);
    _29 = rt::Int::sub(_29, 1usize);
    _33 = _27.cast::<T132_Slot>().wrapping_add(_25).cast::<u8>();
    _26 = _33;
    _24 = f293_take(_26);
    _20 = T18_generated_5515cc7a453fbe40 { f0: _21, f1: _24 };
    _1 = T17_Option::v1(_20);
    return _1;
}

/// `alloc::vec::editing::impl-Vec-T-A::insert::string-0`
pub static S12_string_0: rt::Static<[u8; 19]> = rt::Static::new(unsafe { *b"index out of bounds" });

/// `alloc::vec::shifting::impl-Vec-T-A::insert_at<std::collections::btree_map::node::Node<std::string::String, boy_core::input::Change>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::shifting::impl-Vec-T-A::insert_at<std::collections::btree_map::node::Node<std::string::String, boy_core::anarchy::Player>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::shifting::impl-Vec-T-A::insert_at<std::collections::btree_map::node::Node<std::string::String, u64>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f667_insert_at(mut _0: *mut u8, mut _1: usize, mut _2: T28_Node) -> () {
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
    _8 = f743_make_room(_3, _7, 1usize);
    _5 = _3.wrapping_add(const { rt::pick(8, 16) }).cast::<usize>().read();
    _9 = rt::non_null(_3.cast::<*mut u8>().read());
    _6 = f381_slot(_9, _1);
    _10 = _6;
    _12 = rt::non_null(_3.cast::<*mut u8>().read());
    _13 = rt::Int::add(_1, 1usize);
    _11 = f381_slot(_12, _13);
    _14 = rt::Int::sub(_5, _1);
    _15 = f622_copy(_10, _11, _14);
    _6.cast::<T28_Node>().write(_2);
    _16 = ();
    _17 = rt::Int::add(_5, 1usize);
    _3.wrapping_add(const { rt::pick(8, 16) }).cast::<usize>().write(_17);
    return ();
}

/// `core::mem::size_of<generated_5515cc7a453fbe40<std::string::String, boy_core::input::Change>>`
#[inline]
pub unsafe fn f668_size_of() -> usize {
    let mut _0: usize;
    _0 = size_of::<T18_generated_5515cc7a453fbe40>();
    return _0;
}

/// `std::collections::btree_map::room::step_for`
#[inline]
pub unsafe fn f669_step_for(mut _0: usize, mut _1: usize) -> usize {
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
            _2 = f744_rounded(_0, 16usize);
            break 'b0;
        }
    }
    return _2;
}

/// `std::collections::btree_map::block::impl-Block-K-V::try_new<std::string::String, boy_core::input::Change>`
#[inline]
pub unsafe fn f670_try_new(mut _0: usize) -> T202_generated_5515cc7a453fbe40 {
    let mut _1: T202_generated_5515cc7a453fbe40;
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
    let mut _12: T202_generated_5515cc7a453fbe40;
    let mut _13: T30_Block;
    let mut _14: usize;
    let mut _15: usize;
    let mut _16: usize;
    let mut _17: usize;
    let mut _18: usize;
    let mut _19: usize;
    let mut _20: bool;
    let mut _21: usize;
    let mut _22: *mut u8;
    let mut _23: T202_generated_5515cc7a453fbe40;
    let mut _24: T30_Block;
    let mut _25: T30_Block;
    _5 = size_of::<T126_Slot>();
    _6 = size_of::<T132_Slot>();
    _9 = size_of::<T12_String>();
    _10 = size_of::<T19_Change>();
    _11 = align_of::<T19_Change>();
    _8 = f745_is_possible(_0, _9, _10, _11);
    _7 = !_8;
    if _7 {
        _13 = f331_empty();
        _12 = T202_generated_5515cc7a453fbe40 { f0: _13, f1: false };
        return _12;
    }
    _14 = size_of::<T12_String>();
    _15 = size_of::<T19_Change>();
    _16 = align_of::<T19_Change>();
    _2 = f526_block_size(_0, _14, _15, _16);
    _18 = align_of::<T12_String>();
    _19 = align_of::<T19_Change>();
    _17 = f384_alignment(_18, _19);
    _3 = f746_try_allocate_bytes(_2, _17);
    _22 = _3;
    _21 = _22.addr();
    _20 = _21 == 0usize;
    if _20 {
        _24 = f331_empty();
        _23 = T202_generated_5515cc7a453fbe40 { f0: _24, f1: false };
        return _23;
    }
    _4 = _3;
    _25 = T30_Block { f0: rt::non_null_field(_4) };
    _1 = T202_generated_5515cc7a453fbe40 { f0: _25, f1: true };
    return _1;
}

/// `std::collections::btree_map::room::capacity_for`
#[inline]
pub unsafe fn f671_capacity_for(mut _0: usize, mut _1: u16, mut _2: usize) -> usize {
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
    _3 = f669_step_for(_0, _2);
    return _3;
}

/// `std::collections::btree_map::room::relocate<std::string::String, boy_core::input::Change>`
#[inline(always)]
pub unsafe fn f672_relocate(mut _0: *mut u8, mut _1: usize, mut _2: usize, mut _3: usize, mut _4: usize, mut _5: usize) -> bool {
    let mut _6: bool;
    let mut _7: *mut u8;
    let mut _8: bool;
    let mut _9: *mut u8;
    let mut _10: bool;
    let mut _11: *mut u8;
    let mut _12: ();
    let mut _13: bool;
    let mut _14: usize;
    let mut _15: T202_generated_5515cc7a453fbe40;
    let mut _16: T30_Block;
    let mut _17: bool;
    let mut _18: *mut u8;
    let mut _19: T30_Block;
    let mut _20: T30_Block;
    let mut _21: *mut u8;
    let mut _22: ();
    let mut _23: bool;
    let mut _24: T4_RefSlice;
    let mut _25: T4_RefSlice;
    let mut _26: T4_RefSlice;
    let mut _27: T4_RefSlice;
    let mut _28: T96_generated_5515cc7a453fbe40;
    let mut _29: *mut u8;
    let mut _30: T96_generated_5515cc7a453fbe40;
    let mut _31: *mut u8;
    let mut _33: T4_RefSlice;
    let mut _34: T4_RefSlice;
    let mut _35: ();
    let mut _37: T4_RefSlice;
    let mut _38: T4_RefSlice;
    let mut _39: ();
    let mut _40: ();
    let mut _41: T30_Block;
    let mut _42: *mut u8;
    let mut _44: usize;
    let mut _46: ();
    {
        let mut storage = core::mem::MaybeUninit::<T30_Block>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T30_Block>::uninit();
            _9 = (&raw mut storage).cast::<u8>();
            _10 = _4 == _2;
            if _10 {
                _11 = _0;
                _12 = f747_slide(_11, _1, _3, _2, _5);
                return true;
            }
            _14 = 65535u16 as usize;
            _13 = _4 > _14;
            if _13 {
                return false;
            }
            _15 = f670_try_new(_4);
            _16 = _15.f0;
            _7.cast::<T30_Block>().write(_16);
            _8 = _15.f1;
            _17 = !_8;
            if _17 {
                _42 = _7;
                _46 = f88_drop(_42);
                return false;
            }
            _18 = _0;
            _19 = _7.cast::<T30_Block>().read();
            _20 = f332_replace(_18, _19);
            _9.cast::<T30_Block>().write(_20);
            _21 = _0;
            _22 = f294_move_start(_21, 0usize, _3);
            _23 = _5 > 0usize;
            if _23 {
                _29 = _9;
                _28 = f330_slots_mut(_29, _1, _2);
                _24 = _28.f0;
                _25 = _28.f1;
                _31 = _0;
                _30 = f330_slots_mut(_31, _3, _4);
                _26 = _30.f0;
                _27 = _30.f1;
                _44 = _26.f1;
                _42 = _26.f0;
                _34 = T4_RefSlice { f0: rt::non_null_field(_42), f1: _44 };
                _44 = _24.f1;
                _42 = _24.f0;
                _33 = T4_RefSlice { f0: rt::non_null_field(_42), f1: _44 };
                _35 = f748_transfer(_33, 0usize, _34, 0usize, _5);
                _44 = _27.f1;
                _42 = _27.f0;
                _38 = T4_RefSlice { f0: rt::non_null_field(_42), f1: _44 };
                _44 = _25.f1;
                _42 = _25.f0;
                _37 = T4_RefSlice { f0: rt::non_null_field(_42), f1: _44 };
                _39 = f749_transfer(_37, 0usize, _38, 0usize, _5);
            }
            _41 = _9.cast::<T30_Block>().read();
            _40 = f436_free(_41, _1, _2);
            _6 = true;
        }
    }
    return _6;
}

/// `std::collections::btree_map::room::is_heavy<std::string::String, boy_core::input::Change>`
#[inline(always)]
pub unsafe fn f673_is_heavy() -> bool {
    let mut _0: bool;
    let mut _1: usize;
    _1 = f668_size_of();
    _0 = _1 > 128usize;
    return _0;
}

/// `std::collections::btree_map::room::is_near_front<std::string::String, boy_core::input::Change>`
#[inline(always)]
pub unsafe fn f674_is_near_front(mut _0: usize, mut _1: usize) -> bool {
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: bool;
    _3 = f607_is_two_sided(_1);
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

/// `std::collections::btree_map::shifting::lower<std::string::String, boy_core::input::Change>`
#[inline(always)]
pub unsafe fn f675_lower(mut _0: T4_RefSlice, mut _1: T4_RefSlice, mut _2: usize, mut _3: usize, mut _4: usize) -> () {
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: bool;
    let mut _12: T4_RefSlice;
    let mut _13: usize;
    let mut _14: ();
    let mut _16: T4_RefSlice;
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
                _12 = T4_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
                _14 = f750_carry(_12, _7, _13, false);
                _17 = _5;
                _21 = _1.f1;
                _19 = _1.f0;
                _16 = T4_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
                _18 = f751_carry(_16, _7, _17, false);
                _5 = rt::Int::add(_5, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `std::collections::btree_map::shifting::raise_chunks<std::string::String>`
#[inline(never)]
pub unsafe fn f677_raise_chunks(mut _0: T4_RefSlice, mut _1: usize) -> () {
    let mut _2: usize;
    let mut _3: [T126_Slot; 16];
    let mut _4: T4_RefSlice;
    let mut _5: T4_RefSlice;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: [T126_Slot; 16];
    let mut _10: T4_RefSlice;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: bool;
    let mut _15: T4_RefSlice;
    let mut _16: ();
    let mut _18: T4_RefSlice;
    let mut _19: usize;
    let mut _20: [T126_Slot; 16];
    let mut _21: ();
    let mut _22: *mut u8;
    let mut _24: usize;
    _24 = _0.f1;
    _22 = _0.f0;
    _4 = T4_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _2 = f97_len(_4);
    _24 = _0.f1;
    _22 = _0.f0;
    _5 = T4_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _3 = f752_take(_5, _1);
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
                _10 = T4_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
                _8 = f752_take(_10, _11);
                _24 = _0.f1;
                _22 = _0.f0;
                _15 = T4_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
                _16 = f753_put(_15, _2, _8);
            } else {
                break 'b0;
            }
        }
    }
    _19 = rt::Int::add(_1, 1usize);
    _20 = _3;
    _24 = _0.f1;
    _22 = _0.f0;
    _18 = T4_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _21 = f753_put(_18, _19, _20);
    return ();
}

/// `std::collections::btree_map::shifting::raise_chunks<boy_core::input::Change>`
#[inline(never)]
pub unsafe fn f678_raise_chunks(mut _0: T4_RefSlice, mut _1: usize) -> () {
    let mut _2: usize;
    let mut _3: [T132_Slot; 16];
    let mut _4: T4_RefSlice;
    let mut _5: T4_RefSlice;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: [T132_Slot; 16];
    let mut _10: T4_RefSlice;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: bool;
    let mut _15: T4_RefSlice;
    let mut _16: ();
    let mut _18: T4_RefSlice;
    let mut _19: usize;
    let mut _20: [T132_Slot; 16];
    let mut _21: ();
    let mut _22: *mut u8;
    let mut _24: usize;
    _24 = _0.f1;
    _22 = _0.f0;
    _4 = T4_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _2 = f97_len(_4);
    _24 = _0.f1;
    _22 = _0.f0;
    _5 = T4_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _3 = f755_take(_5, _1);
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
                _10 = T4_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
                _8 = f755_take(_10, _11);
                _24 = _0.f1;
                _22 = _0.f0;
                _15 = T4_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
                _16 = f756_put(_15, _2, _8);
            } else {
                break 'b0;
            }
        }
    }
    _19 = rt::Int::add(_1, 1usize);
    _20 = _3;
    _24 = _0.f1;
    _22 = _0.f0;
    _18 = T4_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _21 = f756_put(_18, _19, _20);
    return ();
}

/// `std::collections::btree_map::shifting::raise<std::string::String, boy_core::input::Change>`
#[inline(always)]
pub unsafe fn f679_raise(mut _0: T4_RefSlice, mut _1: T4_RefSlice, mut _2: usize, mut _3: usize, mut _4: usize) -> () {
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: bool;
    let mut _12: T4_RefSlice;
    let mut _13: usize;
    let mut _14: ();
    let mut _16: T4_RefSlice;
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
                _12 = T4_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
                _14 = f750_carry(_12, _7, _13, true);
                _17 = _5;
                _21 = _1.f1;
                _19 = _1.f0;
                _16 = T4_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
                _18 = f751_carry(_16, _7, _17, true);
                _5 = rt::Int::sub(_5, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `heap::alloc::impl-Allocator-for-Heap::reallocate`
pub unsafe fn f680_reallocate(_: *mut u8, a: *mut u8, b: usize, c: usize, d: usize, ) -> T141_Result {
    let block = rt::reallocate(a, b, c, d);
    if block.is_null() { T141_Result::v1(rt::zeroed()) } else { T141_Result::v0(block) }
}

/// `core::slice::element<core::slot::Slot<u64>>`
#[inline]
pub unsafe fn f682_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: *mut u8;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T181_Slot>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _8 = _3.with_addr(_4);
    _2 = _8;
    return _2;
}

/// `std::collections::btree_map::search::follow<std::string::String, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<std::string::String, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<std::string::String, impl std::string::impl-Ord-for-String>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<std::string::String, impl std::string::impl-Ord-for-String>>>`
#[inline(always)]
pub unsafe fn f683_follow(mut _0: T4_RefSlice, mut _1: T33_Trend, mut _2: usize, mut _3: T30_Block) -> T165_Result {
    let mut _4: T165_Result;
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: u16;
    let mut _10: u16;
    let mut _11: usize;
    let mut _12: bool;
    let mut _13: u16;
    let mut _14: T205_Ordering;
    let mut _15: T4_RefSlice;
    let mut _17: bool;
    let mut _18: T165_Result;
    let mut _19: T165_Result;
    let mut _21: bool;
    let mut _22: usize;
    let mut _23: T165_Result;
    let mut _24: T4_RefSlice;
    let mut _25: *mut u8;
    let mut _27: usize;
    let mut _28: u32;
    _5 = f97_len(_0);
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
            _15 = T4_RefSlice { f0: rt::non_null_field(_25), f1: _27 };
            _14 = f757_probe(_15, _11, _3);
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
                            _18 = T165_Result::v1(0usize);
                            return _18;
                        }
                    }
                    1 => {
                        'b6: {
                            _19 = T165_Result::v0(_11);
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
                            _23 = T165_Result::v1(_5);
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
    _24 = T4_RefSlice { f0: rt::non_null_field(_25), f1: _27 };
    _4 = f758_search(_24, _2, _3);
    return _4;
}

/// `std::collections::btree_map::room::is_near_front<std::string::String, u64>`
#[inline(always)]
pub unsafe fn f684_is_near_front(mut _0: usize, mut _1: usize) -> bool {
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: bool;
    _3 = f726_is_two_sided(_1);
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

/// `std::collections::btree_map::shifting::close<std::string::String, u64>`
#[inline(always)]
pub unsafe fn f685_close(mut _0: T4_RefSlice, mut _1: T4_RefSlice, mut _2: usize, mut _3: usize) -> () {
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: bool;
    let mut _10: bool;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: T4_RefSlice;
    let mut _14: T4_RefSlice;
    let mut _15: ();
    let mut _16: T4_RefSlice;
    let mut _17: ();
    let mut _18: bool;
    let mut _20: T4_RefSlice;
    let mut _21: T4_RefSlice;
    let mut _22: ();
    let mut _23: *mut u8;
    let mut _25: usize;
    'b0: {
        'b1: {
            _6 = f646_is_light();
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
            _13 = T4_RefSlice { f0: rt::non_null_field(_23), f1: _25 };
            _12 = f97_len(_13);
            _11 = rt::Int::sub(_12, _2);
            _10 = _11 > 16usize;
            if _10 {
            } else {
                break 'b5;
            }
            _25 = _0.f1;
            _23 = _0.f0;
            _14 = T4_RefSlice { f0: rt::non_null_field(_23), f1: _25 };
            _15 = f759_lower_chunks(_14, _2);
            _25 = _1.f1;
            _23 = _1.f0;
            _16 = T4_RefSlice { f0: rt::non_null_field(_23), f1: _25 };
            _17 = f760_lower_chunks(_16, _2);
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
    _21 = T4_RefSlice { f0: rt::non_null_field(_23), f1: _25 };
    _25 = _0.f1;
    _23 = _0.f0;
    _20 = T4_RefSlice { f0: rt::non_null_field(_23), f1: _25 };
    _22 = f761_lower(_20, _21, _5, _2, _3);
    return ();
}

/// `std::collections::btree_map::shifting::raise<std::string::String, u64>`
#[inline(always)]
pub unsafe fn f686_raise(mut _0: T4_RefSlice, mut _1: T4_RefSlice, mut _2: usize, mut _3: usize, mut _4: usize) -> () {
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: bool;
    let mut _12: T4_RefSlice;
    let mut _13: usize;
    let mut _14: ();
    let mut _16: T4_RefSlice;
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
                _12 = T4_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
                _14 = f750_carry(_12, _7, _13, true);
                _17 = _5;
                _21 = _1.f1;
                _19 = _1.f0;
                _16 = T4_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
                _18 = f762_carry(_16, _7, _17, true);
                _5 = rt::Int::sub(_5, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `core::process::abort`
pub unsafe fn f687_abort() -> T140_generated_7f443bcd057b90f4 {
    rt::abort();
}

/// `alloc::vec::impl-Vec-T-A-2::as_mut_slice<std::collections::btree_map::node::Node<std::string::String, u64>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::impl-Vec-T-A-2::as_mut_slice<std::collections::btree_map::node::Node<std::string::String, boy_core::anarchy::Player>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f688_as_mut_slice(mut _0: *mut u8) -> T4_RefSlice {
    let mut _1: T4_RefSlice;
    let mut _2: T4_RefSlice;
    let mut _3: T4_RefSlice;
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _7: usize;
    _4 = _0;
    _3 = f467_deref_mut(_4);
    _7 = _3.f1;
    _5 = _3.f0;
    _2 = T4_RefSlice { f0: rt::non_null_field(_5), f1: _7 };
    _7 = _2.f1;
    _5 = _2.f0;
    _1 = T4_RefSlice { f0: rt::non_null_field(_5), f1: _7 };
    return _1;
}

/// `core::slice::checked_index_mut<std::collections::btree_map::node::Node<std::string::String, u64>>`
/// `core::slice::checked_index_mut<std::collections::btree_map::node::Node<std::string::String, boy_core::anarchy::Player>>`
#[inline]
pub unsafe fn f689_checked_index_mut(mut _0: T4_RefSlice, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: T4_RefSlice;
    let mut _6: T3_RefStr;
    let mut _7: *mut u8;
    let mut _8: T4_RefSlice;
    let mut _9: T140_generated_7f443bcd057b90f4;
    let mut _10: T160_Location;
    let mut _11: T4_RefSlice;
    let mut _12: *mut u8;
    let mut _14: usize;
    _14 = _0.f1;
    _12 = _0.f0;
    _5 = T4_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
    _4 = f97_len(_5);
    _3 = _1 >= _4;
    if _3 {
        _7 = S18_string_0.get();
        _14 = 19usize;
        _8 = T4_RefSlice { f0: rt::non_null_field(_7), f1: _14 };
        _6 = T3_RefStr { f0: _8 };
        _10 = T160_Location::v0();
        _9 = f523_abort(_6, _10);
        rt::unreachable();
    }
    _14 = _0.f1;
    _12 = _0.f0;
    _11 = T4_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
    _2 = f763_index_mut(_11, _1);
    return _2;
}

/// `std::collections::btree_map::node::impl-Node-K-V-2::mend<std::string::String, u64, impl std::string::String::impl-Drop, impl core::ops::impl-Drop-for-T<u64>>`
#[inline]
pub unsafe fn f690_mend(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: bool;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: *mut u8;
    _3 = _0;
    _2 = f489_is_sparse(_3, _1);
    if _2 {
        _5 = _0;
        _4 = f765_refill(_5, _1);
    }
    return ();
}

/// `std::collections::btree_map::node::take_own<std::string::String, u64, impl std::string::String::impl-Drop, impl core::ops::impl-Drop-for-T<u64>>`
pub unsafe fn f691_take_own(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> T145_generated_5515cc7a453fbe40 {
    let mut _3: T145_generated_5515cc7a453fbe40;
    let mut _4: T145_generated_5515cc7a453fbe40;
    let mut _5: bool;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: T145_generated_5515cc7a453fbe40;
    let mut _9: *mut u8;
    let mut _10: T146_Option;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    _7 = _1;
    _6 = f102_len(_7);
    _5 = _6 == 0usize;
    if _5 {
        _9 = _0;
        _8 = f766_remove_seldom(_9, _2);
        return _8;
    }
    _12 = _1;
    _11 = f289_at_mut(_12, _2);
    _13 = _11;
    _10 = f767_pop_last(_13);
    _4 = f768_unwrap_unchecked(_10);
    _14 = _0;
    _3 = f769_replace(_14, _2, _4);
    return _3;
}

/// `std::collections::btree_map::node::impl-Node-K-V-2::shrink<std::string::String, u64, impl std::string::String::impl-Drop, impl core::ops::impl-Drop-for-T<u64>>`
#[inline]
pub unsafe fn f692_shrink(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: T28_Node;
    let mut _9: *mut u8;
    let mut _10: T160_Location;
    let mut _11: *mut u8;
    let mut _15: ();
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _5 = _0;
                    _4 = f201_len(_5);
                    _2 = _4 > 0usize;
                    if _2 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _7 = _0.wrapping_add(const { rt::pick(12, 16) });
                _6 = f102_len(_7);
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
    _10 = T160_Location::v0();
    _8 = f491_swap_remove(_9, 0usize, _10);
    _11 = _0;
    _15 = f375_drop(_11);
    _11.cast::<T28_Node>().write(_8);
    _1 = true;
    return _1;
}

/// `core::panicking::bytes_of`
pub unsafe fn f693_bytes_of(mut _0: *mut u8) -> [u8; 256] {
    let mut _1: [u8; 256];
    let mut _2: *mut u8;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: T213_generated_2ddfb47c19085556;
    let mut _6: [u8; 256];
    let mut _7: [u8; 256];
    let mut _8: bool;
    let mut _9: usize;
    let mut _10: T4_RefSlice;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: usize;
    let mut _14: T4_RefSlice;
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
        _5 = T213_generated_2ddfb47c19085556 { f0: _6, f1: 0usize, f2: 0usize };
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
                        _10 = T4_RefSlice { f0: rt::non_null_field(_11), f1: _23 };
                        _13 = _3;
                        _18 = _4;
                        _27 = _0.cast::<u64>().wrapping_add(_18).cast::<u8>();
                        _19 = _27.cast::<u64>().read();
                        _20 = f771_to_le_bytes(_19);
                        _17.cast::<[u8; 8]>().write(_20);
                        _16 = _17;
                        _15 = _16;
                        _23 = 8usize;
                        _14 = T4_RefSlice { f0: rt::non_null_field(_15), f1: _23 };
                        _9 = f694_append(_10, _13, _14);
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

/// `core::panicking::append`
pub unsafe fn f694_append(mut _0: T4_RefSlice, mut _1: usize, mut _2: T4_RefSlice) -> usize {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: bool;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: T4_RefSlice;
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
                    _8 = f97_len(_2);
                    _5 = _7 < _8;
                    if _5 {
                    } else {
                        break 'b3;
                    }
                    _9 = _1;
                    _17 = _0.f1;
                    _15 = _0.f0;
                    _11 = T4_RefSlice { f0: rt::non_null_field(_15), f1: _17 };
                    _10 = f97_len(_11);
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
pub unsafe fn f695_append_number(mut _0: T4_RefSlice, mut _1: usize, mut _2: u64) -> usize {
    let mut _3: usize;
    let mut _4: *mut u8;
    let mut _5: usize;
    let mut _6: T4_RefSlice;
    let mut _7: T214_generated_5515cc7a453fbe40;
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
    let mut _20: T4_RefSlice;
    let mut _21: T4_RefSlice;
    let mut _22: *mut u8;
    let mut _23: T4_RefSlice;
    let mut _24: usize;
    let mut _25: T96_generated_5515cc7a453fbe40;
    let mut _26: *mut u8;
    let mut _28: usize;
    let mut _32: *mut u8;
    {
        let mut storage = core::mem::MaybeUninit::<[u8; 11]>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _8 = [58u8; 11];
        _7 = T214_generated_5515cc7a453fbe40 { f0: _8, f1: 11usize };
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
        _6 = T4_RefSlice { f0: rt::non_null_field(_17), f1: _28 };
        {
            let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
            _22 = (&raw mut storage).cast::<u8>();
            _23 = _6;
            _24 = rt::Int::sub(_5, 1usize);
            _25 = f99_split_at(_23, _24);
            _22.cast::<T96_generated_5515cc7a453fbe40>().write(_25);
            _28 = _22.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
            _26 = rt::non_null(_22.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
            _21 = T4_RefSlice { f0: rt::non_null_field(_26), f1: _28 };
            _28 = _0.f1;
            _26 = _0.f0;
            _20 = T4_RefSlice { f0: rt::non_null_field(_26), f1: _28 };
            _3 = f694_append(_20, _1, _21);
        }
    }
    return _3;
}

/// `core::panicking::abort_at::string-0`
pub static S13_string_0: rt::Static<[u8; 8]> = rt::Static::new(unsafe { *b"panicked" });

/// `core::panicking::abort_at::string-1`
pub static S14_string_1: rt::Static<[u8; 2]> = rt::Static::new(unsafe { *b": " });

/// `core::panicking::abort_at::string-2`
pub static S15_string_2: rt::Static<[u8; 4]> = rt::Static::new(unsafe { *b" at " });

/// `core::panicking::abort_at::string-3`
pub static S16_string_3: rt::Static<[u8; 2]> = rt::Static::new(unsafe { *b":\n" });

/// `core::panicking::abort_at::string-4`
pub static S17_string_4: rt::Static<[u8; 1]> = rt::Static::new(unsafe { *b"\n" });

/// `core::panicking::report`
pub unsafe fn f696_report(mut _0: T4_RefSlice) -> T140_generated_7f443bcd057b90f4 {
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

/// `std::collections::btree_map::room::is_near_front<std::string::String, boy_core::anarchy::Player>`
#[inline(always)]
pub unsafe fn f697_is_near_front(mut _0: usize, mut _1: usize) -> bool {
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: bool;
    _3 = f715_is_two_sided(_1);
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

/// `std::collections::btree_map::shifting::close<std::string::String, boy_core::anarchy::Player>`
#[inline(always)]
pub unsafe fn f698_close(mut _0: T4_RefSlice, mut _1: T4_RefSlice, mut _2: usize, mut _3: usize) -> () {
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: bool;
    let mut _10: bool;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: T4_RefSlice;
    let mut _14: T4_RefSlice;
    let mut _15: ();
    let mut _16: T4_RefSlice;
    let mut _17: ();
    let mut _18: bool;
    let mut _20: T4_RefSlice;
    let mut _21: T4_RefSlice;
    let mut _22: ();
    let mut _23: *mut u8;
    let mut _25: usize;
    'b0: {
        'b1: {
            _6 = f635_is_light();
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
            _13 = T4_RefSlice { f0: rt::non_null_field(_23), f1: _25 };
            _12 = f97_len(_13);
            _11 = rt::Int::sub(_12, _2);
            _10 = _11 > 16usize;
            if _10 {
            } else {
                break 'b5;
            }
            _25 = _0.f1;
            _23 = _0.f0;
            _14 = T4_RefSlice { f0: rt::non_null_field(_23), f1: _25 };
            _15 = f759_lower_chunks(_14, _2);
            _25 = _1.f1;
            _23 = _1.f0;
            _16 = T4_RefSlice { f0: rt::non_null_field(_23), f1: _25 };
            _17 = f772_lower_chunks(_16, _2);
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
    _21 = T4_RefSlice { f0: rt::non_null_field(_23), f1: _25 };
    _25 = _0.f1;
    _23 = _0.f0;
    _20 = T4_RefSlice { f0: rt::non_null_field(_23), f1: _25 };
    _22 = f773_lower(_20, _21, _5, _2, _3);
    return ();
}

/// `std::collections::btree_map::shifting::raise<std::string::String, boy_core::anarchy::Player>`
#[inline(always)]
pub unsafe fn f699_raise(mut _0: T4_RefSlice, mut _1: T4_RefSlice, mut _2: usize, mut _3: usize, mut _4: usize) -> () {
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: bool;
    let mut _12: T4_RefSlice;
    let mut _13: usize;
    let mut _14: ();
    let mut _16: T4_RefSlice;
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
                _12 = T4_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
                _14 = f750_carry(_12, _7, _13, true);
                _17 = _5;
                _21 = _1.f1;
                _19 = _1.f0;
                _16 = T4_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
                _18 = f774_carry(_16, _7, _17, true);
                _5 = rt::Int::sub(_5, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `std::collections::btree_map::node::impl-Node-K-V-2::mend<std::string::String, boy_core::anarchy::Player, impl std::string::String::impl-Drop, impl boy_core::anarchy::Player::impl-Drop>`
#[inline]
pub unsafe fn f702_mend(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: bool;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: *mut u8;
    _3 = _0;
    _2 = f489_is_sparse(_3, _1);
    if _2 {
        _5 = _0;
        _4 = f777_refill(_5, _1);
    }
    return ();
}

/// `std::collections::btree_map::node::take_own<std::string::String, boy_core::anarchy::Player, impl std::string::String::impl-Drop, impl boy_core::anarchy::Player::impl-Drop>`
pub unsafe fn f703_take_own(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> T60_generated_5515cc7a453fbe40 {
    let mut _3: T60_generated_5515cc7a453fbe40;
    let mut _4: T60_generated_5515cc7a453fbe40;
    let mut _5: bool;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: T60_generated_5515cc7a453fbe40;
    let mut _9: *mut u8;
    let mut _10: T148_Option;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    _7 = _1;
    _6 = f102_len(_7);
    _5 = _6 == 0usize;
    if _5 {
        _9 = _0;
        _8 = f778_remove_seldom(_9, _2);
        return _8;
    }
    _12 = _1;
    _11 = f289_at_mut(_12, _2);
    _13 = _11;
    _10 = f779_pop_last(_13);
    _4 = f780_unwrap_unchecked(_10);
    _14 = _0;
    _3 = f781_replace(_14, _2, _4);
    return _3;
}

/// `std::collections::btree_map::node::impl-Node-K-V-2::shrink<std::string::String, boy_core::anarchy::Player, impl std::string::String::impl-Drop, impl boy_core::anarchy::Player::impl-Drop>`
#[inline]
pub unsafe fn f704_shrink(mut _0: *mut u8) -> bool {
    let mut _1: bool;
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: T28_Node;
    let mut _9: *mut u8;
    let mut _10: T160_Location;
    let mut _11: *mut u8;
    let mut _15: ();
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _5 = _0;
                    _4 = f201_len(_5);
                    _2 = _4 > 0usize;
                    if _2 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _7 = _0.wrapping_add(const { rt::pick(12, 16) });
                _6 = f102_len(_7);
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
    _10 = T160_Location::v0();
    _8 = f491_swap_remove(_9, 0usize, _10);
    _11 = _0;
    _15 = f372_drop(_11);
    _11.cast::<T28_Node>().write(_8);
    _1 = true;
    return _1;
}

/// `std::collections::btree_map::search::probe<std::string::String, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<std::string::String, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<std::string::String, impl std::string::impl-Ord-for-String>>>`
#[inline(always)]
pub unsafe fn f705_probe(mut _0: T4_RefSlice, mut _1: usize, mut _2: T90_Box) -> T205_Ordering {
    let mut _3: T205_Ordering;
    let mut _4: T90_Box;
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
    _13 = _7.cast::<T12_String>().wrapping_add(_6).cast::<u8>();
    _5 = _13;
    _3 = f783_against(_4, _5);
    return _3;
}

/// `std::collections::btree_map::search::search<std::string::String, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<std::string::String, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<std::string::String, impl std::string::impl-Ord-for-String>>>`
#[inline(always)]
pub unsafe fn f706_search(mut _0: T4_RefSlice, mut _1: usize, mut _2: T90_Box) -> T165_Result {
    let mut _3: T165_Result;
    let mut _4: bool;
    let mut _5: T165_Result;
    let mut _6: T4_RefSlice;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: bool;
    let mut _10: usize;
    let mut _11: T165_Result;
    let mut _12: T4_RefSlice;
    let mut _13: bool;
    let mut _14: bool;
    let mut _15: bool;
    let mut _16: usize;
    let mut _17: T205_Ordering;
    let mut _18: T4_RefSlice;
    let mut _19: *mut u8;
    let mut _20: T4_RefSlice;
    let mut _21: T215_Result;
    let mut _22: usize;
    let mut _23: T165_Result;
    let mut _24: usize;
    let mut _25: T165_Result;
    let mut _26: T4_RefSlice;
    let mut _27: *mut u8;
    let mut _29: usize;
    let mut _30: u32;
    _4 = f784_is_like_number();
    if _4 {
        _29 = _0.f1;
        _27 = _0.f0;
        _6 = T4_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _5 = f785_narrow(_6, _2);
        return _5;
    }
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _7 = f786_is_like_text();
                    if _7 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _10 = f97_len(_0);
                _8 = _10 >= 16usize;
                if _8 {
                } else {
                    break 'b1;
                }
                _9 = f787_is_spread(_1);
                if _9 {
                } else {
                    break 'b1;
                }
            }
            _29 = _0.f1;
            _27 = _0.f0;
            _12 = T4_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
            _11 = f788_scan(_12, _2);
            return _11;
        }
    }
    'b4: {
        'b5: {
            _13 = f789_is_plain();
            if _13 {
            } else {
                break 'b5;
            }
            _16 = f97_len(_0);
            _14 = _16 >= 16usize;
            if _14 {
            } else {
                break 'b5;
            }
            _29 = _0.f1;
            _27 = _0.f0;
            _18 = T4_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
            _17 = f705_probe(_18, 3usize, _2);
            _15 = f790_is_lt(_17);
            if _15 {
            } else {
                break 'b5;
            }
            {
                let mut storage = core::mem::MaybeUninit::<T215_Result>::uninit();
                _19 = (&raw mut storage).cast::<u8>();
                _29 = _0.f1;
                _27 = _0.f0;
                _20 = T4_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
                _21 = f791_stride(_20, 0usize, 3usize, 0usize, _2);
                _19.cast::<T215_Result>().write(_21);
                _30 = <T215_Result as rt::Enum>::variant(_19, true);
                match _30 as u32 {
                    0 => {
                        _22 = _19.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                        _23 = T165_Result::v0(_22);
                        return _23;
                    }
                    1 => {
                        _24 = _19.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                        _25 = T165_Result::v1(_24);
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
    _26 = T4_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _3 = f792_halve(_26, _2);
    return _3;
}

/// `std::collections::btree_map::node::impl-Node-K-V::split<std::string::String, boy_core::anarchy::Player>`
pub unsafe fn f707_split(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> T206_Option {
    let mut _3: T206_Option;
    let mut _4: usize;
    let mut _5: T29_Row;
    let mut _6: T8_Vec;
    let mut _7: T60_generated_5515cc7a453fbe40;
    let mut _8: bool;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _11: T206_Option;
    let mut _13: *mut u8;
    let mut _14: usize;
    let mut _15: *mut u8;
    let mut _16: usize;
    let mut _17: T148_Option;
    let mut _18: *mut u8;
    let mut _19: T207_generated_5515cc7a453fbe40;
    let mut _20: T60_generated_5515cc7a453fbe40;
    let mut _21: T28_Node;
    _10 = _0;
    _9 = f201_len(_10);
    _8 = _9 <= _1;
    if _8 {
        _11 = T206_Option::v0();
        return _11;
    }
    _4 = rt::Int::add(_2, 1usize);
    _14 = f663_room_after(_2);
    _13 = _0;
    _5 = f793_split_off(_13, _4, _14);
    _15 = _0.wrapping_add(const { rt::pick(12, 16) });
    _16 = rt::Int::add(63usize, 2usize);
    _6 = f665_tail(_15, _4, _16);
    _18 = _0;
    _17 = f795_pop_last(_18);
    _7 = f780_unwrap_unchecked(_17);
    _20 = _7;
    _21 = T28_Node { f0: _5, f1: _6 };
    _19 = T207_generated_5515cc7a453fbe40 { f0: _20, f1: _21 };
    _3 = T206_Option::v1(_19);
    return _3;
}

/// `core::mem::size_of<boy_core::anarchy::Player>`
#[inline]
pub unsafe fn f711_size_of() -> usize {
    let mut _0: usize;
    _0 = size_of::<T61_Player>();
    return _0;
}

/// `std::collections::btree_map::room::try_make_room<std::string::String, boy_core::anarchy::Player>`
#[inline(never)]
pub unsafe fn f712_try_make_room(mut _0: *mut u8, mut _1: *mut u8, mut _2: *mut u8, mut _3: *mut u8, mut _4: usize, mut _5: usize, mut _6: T1_Wake) -> bool {
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: *mut u8;
    let mut _12: u16;
    let mut _13: bool;
    let mut _14: bool;
    let mut _15: T201_generated_2ddfb47c19085556;
    let mut _16: u16;
    let mut _17: usize;
    let mut _18: usize;
    let mut _19: *mut u8;
    let mut _20: bool;
    let mut _21: T202_generated_5515cc7a453fbe40;
    let mut _22: T30_Block;
    let mut _23: T30_Block;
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
    _8 = f797_size_of();
    'b0: {
        'b1: {
            {
                let mut storage = core::mem::MaybeUninit::<T201_generated_2ddfb47c19085556>::uninit();
                _11 = (&raw mut storage).cast::<u8>();
                _12 = _2.cast::<u16>().read();
                _15 = T201_generated_2ddfb47c19085556 { f0: _12, f1: _5, f2: _6 };
                _11.cast::<T201_generated_2ddfb47c19085556>().write(_15);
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
                _51 = <T1_Wake as rt::Enum>::variant(_11.wrapping_add(const { rt::pick(8, 16) }), true);
                match _51 as u32 {
                    0 => {
                    }
                    _ => {
                        break 'b1;
                    }
                }
                {
                    let mut storage = core::mem::MaybeUninit::<T30_Block>::uninit();
                    _19 = (&raw mut storage).cast::<u8>();
                    _47 = false;
                    _18 = f669_step_for(1usize, _8);
                    _21 = f798_try_new(_18);
                    _22 = _21.f0;
                    _19.cast::<T30_Block>().write(_22);
                    _47 = true;
                    _20 = _21.f1;
                    if _20 {
                        _23 = _19.cast::<T30_Block>().read();
                        _47 = false;
                        _48 = _0;
                        _52 = f88_drop(_48);
                        _48.cast::<T30_Block>().write(_23);
                        _24 = rt::exact!(_18, usize, u16);
                        _2.cast::<u16>().write(_24);
                        _27 = _0;
                        _26 = f566_shortcut(_27, 0usize, _18);
                        _25 = rt::exact!(_26, usize, u16);
                        _3.cast::<u16>().write(_25);
                    }
                    _28 = _20;
                    if _47 {
                        _48 = _19;
                        _52 = f88_drop(_48);
                    }
                    _47 = false;
                    return _28;
                }
            }
        }
    }
    _29 = rt::Int::add(_4, _5);
    _30 = _2.cast::<u16>().read();
    _9 = f671_capacity_for(_29, _30, _8);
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
    _35 = f799_relocate(_37, _38, _39, _10, _9, _4);
    _34 = !_35;
    if _34 {
        return false;
    }
    _42 = rt::exact!(_10, usize, u16);
    _1.cast::<u16>().write(_42);
    _43 = rt::exact!(_9, usize, u16);
    _2.cast::<u16>().write(_43);
    _46 = _0;
    _45 = f566_shortcut(_46, _10, _9);
    _44 = rt::exact!(_45, usize, u16);
    _3.cast::<u16>().write(_44);
    _7 = true;
    return _7;
}

/// `std::collections::btree_map::room::opens_front<std::string::String, boy_core::anarchy::Player>`
#[inline(always)]
pub unsafe fn f713_opens_front(mut _0: usize, mut _1: usize, mut _2: usize, mut _3: usize) -> bool {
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
    _5 = f800_is_heavy();
    if _5 {
        'b0: {
            'b1: {
                _10 = f498_wrapping_add(_2, _3);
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
        _15 = f498_wrapping_add(_1, 1usize);
        _14 = f697_is_near_front(_0, _15);
        return _14;
    }
    'b4: {
        'b5: {
            _16 = f715_is_two_sided(_1);
            if _16 {
            } else {
                break 'b5;
            }
            _20 = f498_wrapping_add(_2, _3);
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
    _4 = f697_is_near_front(_0, _1);
    return _4;
}

/// `std::collections::btree_map::room::open_front<std::string::String, boy_core::anarchy::Player>`
#[inline(always)]
pub unsafe fn f714_open_front(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: *mut u8, mut _4: usize, mut _5: usize) -> () {
    let mut _6: T4_RefSlice;
    let mut _7: T4_RefSlice;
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
    let mut _23: T96_generated_5515cc7a453fbe40;
    let mut _25: *mut u8;
    let mut _26: usize;
    let mut _27: usize;
    let mut _28: u16;
    let mut _29: u16;
    let mut _31: T4_RefSlice;
    let mut _32: T4_RefSlice;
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
    _15 = f294_move_start(_11, _12, _14);
    _20 = _0;
    _22 = _1.cast::<u16>().read();
    _21 = _22 as usize;
    _19 = f566_shortcut(_20, _21, _2);
    _18 = rt::exact!(_19, usize, u16);
    _3.cast::<u16>().write(_18);
    _28 = _1.cast::<u16>().read();
    _26 = _28 as usize;
    _29 = _3.cast::<u16>().read();
    _27 = _29 as usize;
    _25 = _0;
    _23 = f534_slots_mut_by(_25, _26, _2, _27);
    _6 = _23.f0;
    _7 = _23.f1;
    _36 = _7.f1;
    _34 = _7.f0;
    _32 = T4_RefSlice { f0: rt::non_null_field(_34), f1: _36 };
    _36 = _6.f1;
    _34 = _6.f0;
    _31 = T4_RefSlice { f0: rt::non_null_field(_34), f1: _36 };
    _33 = f773_lower(_31, _32, 0usize, 0usize, _5);
    return ();
}

/// `std::collections::btree_map::room::is_two_sided<std::string::String, boy_core::anarchy::Player>`
#[inline(always)]
pub unsafe fn f715_is_two_sided(mut _0: usize) -> bool {
    let mut _1: bool;
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: bool;
    let mut _6: bool;
    _2 = f800_is_heavy();
    if _2 {
        _3 = _0 > 4usize;
        return _3;
    }
    'b0: {
        'b1: {
            _6 = f635_is_light();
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

/// `std::collections::btree_map::shifting::open<std::string::String, boy_core::anarchy::Player>`
#[inline(always)]
pub unsafe fn f716_open(mut _0: T4_RefSlice, mut _1: T4_RefSlice, mut _2: usize, mut _3: usize) -> () {
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: T4_RefSlice;
    let mut _11: T4_RefSlice;
    let mut _12: ();
    let mut _13: T4_RefSlice;
    let mut _14: ();
    let mut _15: bool;
    let mut _17: T4_RefSlice;
    let mut _18: T4_RefSlice;
    let mut _19: ();
    let mut _20: *mut u8;
    let mut _22: usize;
    _4 = f635_is_light();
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
            _10 = T4_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
            _9 = f97_len(_10);
            _8 = rt::Int::sub(_9, _2);
            _7 = _8 > 16usize;
            if _7 {
            } else {
                break 'b1;
            }
            _22 = _0.f1;
            _20 = _0.f0;
            _11 = T4_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
            _12 = f677_raise_chunks(_11, _2);
            _22 = _1.f1;
            _20 = _1.f0;
            _13 = T4_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
            _14 = f801_raise_chunks(_13, _2);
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
    _18 = T4_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
    _22 = _0.f1;
    _20 = _0.f0;
    _17 = T4_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
    _19 = f699_raise(_17, _18, _5, _2, _3);
    return ();
}

/// `std::collections::btree_map::by_key::impl-RawMap-K-V::hold_by<std::string::String, u64, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<std::string::String, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<std::string::String, impl std::string::impl-Ord-for-String>>>`
#[inline]
pub unsafe fn f717_hold_by(mut _0: *mut u8, mut _1: T90_Box, mut _2: *mut u8) -> T139_Option {
    let mut _3: T139_Option;
    let mut _4: *mut u8;
    let mut _5: T165_Result;
    let mut _6: T73_Position;
    let mut _7: usize;
    let mut _8: T166_generated_6fd323230fcf4bdc;
    let mut _9: *mut u8;
    let mut _10: T33_Trend;
    let mut _11: usize;
    let mut _12: T73_Position;
    let mut _13: T139_Option;
    let mut _14: T135_generated_5515cc7a453fbe40;
    let mut _15: *mut u8;
    let mut _19: u32;
    _9 = _0;
    _10 = f220_NO_TREND();
    _11 = _0.wrapping_add(const { rt::pick(24, 40) }).cast::<usize>().read();
    _8 = f802_find_mut(_9, _10, _11, _1);
    _4 = _8.f0;
    _5 = _8.f1;
    _6 = _8.f2;
    _12 = _6;
    _2.cast::<T73_Position>().write(_12);
    'b0: {
        'b1: {
            _19 = rt::Enum::variant_of(&_5);
            match _19 as u32 {
                0 => {
                }
                _ => {
                    break 'b1;
                }
            }
            _7 = rt::field::<_, usize>(&_5, 0, const { rt::pick(4, 8) });
            break 'b0;
        }
        _13 = T139_Option::v0();
        return _13;
    }
    _15 = _4;
    _14 = f645_hold(_15, _7);
    _3 = T139_Option::v1(_14);
    return _3;
}

/// `std::collections::btree_map::node::impl-Node-K-V::split<std::string::String, u64>`
pub unsafe fn f718_split(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> T208_Option {
    let mut _3: T208_Option;
    let mut _4: usize;
    let mut _5: T29_Row;
    let mut _6: T8_Vec;
    let mut _7: T145_generated_5515cc7a453fbe40;
    let mut _8: bool;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _11: T208_Option;
    let mut _13: *mut u8;
    let mut _14: usize;
    let mut _15: *mut u8;
    let mut _16: usize;
    let mut _17: T146_Option;
    let mut _18: *mut u8;
    let mut _19: T209_generated_5515cc7a453fbe40;
    let mut _20: T145_generated_5515cc7a453fbe40;
    let mut _21: T28_Node;
    _10 = _0;
    _9 = f201_len(_10);
    _8 = _9 <= _1;
    if _8 {
        _11 = T208_Option::v0();
        return _11;
    }
    _4 = rt::Int::add(_2, 1usize);
    _14 = f663_room_after(_2);
    _13 = _0;
    _5 = f803_split_off(_13, _4, _14);
    _15 = _0.wrapping_add(const { rt::pick(12, 16) });
    _16 = rt::Int::add(63usize, 2usize);
    _6 = f665_tail(_15, _4, _16);
    _18 = _0;
    _17 = f805_pop_last(_18);
    _7 = f768_unwrap_unchecked(_17);
    _20 = _7;
    _21 = T28_Node { f0: _5, f1: _6 };
    _19 = T209_generated_5515cc7a453fbe40 { f0: _20, f1: _21 };
    _3 = T208_Option::v1(_19);
    return _3;
}

/// `core::mem::size_of<u64>`
#[inline]
pub unsafe fn f722_size_of() -> usize {
    let mut _0: usize;
    _0 = size_of::<u64>();
    return _0;
}

/// `std::collections::btree_map::room::try_make_room<std::string::String, u64>`
#[inline(never)]
pub unsafe fn f723_try_make_room(mut _0: *mut u8, mut _1: *mut u8, mut _2: *mut u8, mut _3: *mut u8, mut _4: usize, mut _5: usize, mut _6: T1_Wake) -> bool {
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: *mut u8;
    let mut _12: u16;
    let mut _13: bool;
    let mut _14: bool;
    let mut _15: T201_generated_2ddfb47c19085556;
    let mut _16: u16;
    let mut _17: usize;
    let mut _18: usize;
    let mut _19: *mut u8;
    let mut _20: bool;
    let mut _21: T202_generated_5515cc7a453fbe40;
    let mut _22: T30_Block;
    let mut _23: T30_Block;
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
    _8 = f807_size_of();
    'b0: {
        'b1: {
            {
                let mut storage = core::mem::MaybeUninit::<T201_generated_2ddfb47c19085556>::uninit();
                _11 = (&raw mut storage).cast::<u8>();
                _12 = _2.cast::<u16>().read();
                _15 = T201_generated_2ddfb47c19085556 { f0: _12, f1: _5, f2: _6 };
                _11.cast::<T201_generated_2ddfb47c19085556>().write(_15);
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
                _51 = <T1_Wake as rt::Enum>::variant(_11.wrapping_add(const { rt::pick(8, 16) }), true);
                match _51 as u32 {
                    0 => {
                    }
                    _ => {
                        break 'b1;
                    }
                }
                {
                    let mut storage = core::mem::MaybeUninit::<T30_Block>::uninit();
                    _19 = (&raw mut storage).cast::<u8>();
                    _47 = false;
                    _18 = f669_step_for(1usize, _8);
                    _21 = f808_try_new(_18);
                    _22 = _21.f0;
                    _19.cast::<T30_Block>().write(_22);
                    _47 = true;
                    _20 = _21.f1;
                    if _20 {
                        _23 = _19.cast::<T30_Block>().read();
                        _47 = false;
                        _48 = _0;
                        _52 = f88_drop(_48);
                        _48.cast::<T30_Block>().write(_23);
                        _24 = rt::exact!(_18, usize, u16);
                        _2.cast::<u16>().write(_24);
                        _27 = _0;
                        _26 = f578_shortcut(_27, 0usize, _18);
                        _25 = rt::exact!(_26, usize, u16);
                        _3.cast::<u16>().write(_25);
                    }
                    _28 = _20;
                    if _47 {
                        _48 = _19;
                        _52 = f88_drop(_48);
                    }
                    _47 = false;
                    return _28;
                }
            }
        }
    }
    _29 = rt::Int::add(_4, _5);
    _30 = _2.cast::<u16>().read();
    _9 = f671_capacity_for(_29, _30, _8);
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
    _35 = f809_relocate(_37, _38, _39, _10, _9, _4);
    _34 = !_35;
    if _34 {
        return false;
    }
    _42 = rt::exact!(_10, usize, u16);
    _1.cast::<u16>().write(_42);
    _43 = rt::exact!(_9, usize, u16);
    _2.cast::<u16>().write(_43);
    _46 = _0;
    _45 = f578_shortcut(_46, _10, _9);
    _44 = rt::exact!(_45, usize, u16);
    _3.cast::<u16>().write(_44);
    _7 = true;
    return _7;
}

/// `std::collections::btree_map::room::opens_front<std::string::String, u64>`
#[inline(always)]
pub unsafe fn f724_opens_front(mut _0: usize, mut _1: usize, mut _2: usize, mut _3: usize) -> bool {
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
    _5 = f810_is_heavy();
    if _5 {
        'b0: {
            'b1: {
                _10 = f498_wrapping_add(_2, _3);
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
        _15 = f498_wrapping_add(_1, 1usize);
        _14 = f684_is_near_front(_0, _15);
        return _14;
    }
    'b4: {
        'b5: {
            _16 = f726_is_two_sided(_1);
            if _16 {
            } else {
                break 'b5;
            }
            _20 = f498_wrapping_add(_2, _3);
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
    _4 = f684_is_near_front(_0, _1);
    return _4;
}

/// `std::collections::btree_map::room::open_front<std::string::String, u64>`
#[inline(always)]
pub unsafe fn f725_open_front(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: *mut u8, mut _4: usize, mut _5: usize) -> () {
    let mut _6: T4_RefSlice;
    let mut _7: T4_RefSlice;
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
    let mut _23: T96_generated_5515cc7a453fbe40;
    let mut _25: *mut u8;
    let mut _26: usize;
    let mut _27: usize;
    let mut _28: u16;
    let mut _29: u16;
    let mut _31: T4_RefSlice;
    let mut _32: T4_RefSlice;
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
    _15 = f294_move_start(_11, _12, _14);
    _20 = _0;
    _22 = _1.cast::<u16>().read();
    _21 = _22 as usize;
    _19 = f578_shortcut(_20, _21, _2);
    _18 = rt::exact!(_19, usize, u16);
    _3.cast::<u16>().write(_18);
    _28 = _1.cast::<u16>().read();
    _26 = _28 as usize;
    _29 = _3.cast::<u16>().read();
    _27 = _29 as usize;
    _25 = _0;
    _23 = f548_slots_mut_by(_25, _26, _2, _27);
    _6 = _23.f0;
    _7 = _23.f1;
    _36 = _7.f1;
    _34 = _7.f0;
    _32 = T4_RefSlice { f0: rt::non_null_field(_34), f1: _36 };
    _36 = _6.f1;
    _34 = _6.f0;
    _31 = T4_RefSlice { f0: rt::non_null_field(_34), f1: _36 };
    _33 = f761_lower(_31, _32, 0usize, 0usize, _5);
    return ();
}

/// `std::collections::btree_map::room::is_two_sided<std::string::String, u64>`
#[inline(always)]
pub unsafe fn f726_is_two_sided(mut _0: usize) -> bool {
    let mut _1: bool;
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: bool;
    let mut _5: bool;
    let mut _6: bool;
    _2 = f810_is_heavy();
    if _2 {
        _3 = _0 > 4usize;
        return _3;
    }
    'b0: {
        'b1: {
            _6 = f646_is_light();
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

/// `std::collections::btree_map::shifting::open<std::string::String, u64>`
#[inline(always)]
pub unsafe fn f727_open(mut _0: T4_RefSlice, mut _1: T4_RefSlice, mut _2: usize, mut _3: usize) -> () {
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: T4_RefSlice;
    let mut _11: T4_RefSlice;
    let mut _12: ();
    let mut _13: T4_RefSlice;
    let mut _14: ();
    let mut _15: bool;
    let mut _17: T4_RefSlice;
    let mut _18: T4_RefSlice;
    let mut _19: ();
    let mut _20: *mut u8;
    let mut _22: usize;
    _4 = f646_is_light();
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
            _10 = T4_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
            _9 = f97_len(_10);
            _8 = rt::Int::sub(_9, _2);
            _7 = _8 > 16usize;
            if _7 {
            } else {
                break 'b1;
            }
            _22 = _0.f1;
            _20 = _0.f0;
            _11 = T4_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
            _12 = f677_raise_chunks(_11, _2);
            _22 = _1.f1;
            _20 = _1.f0;
            _13 = T4_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
            _14 = f811_raise_chunks(_13, _2);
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
    _18 = T4_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
    _22 = _0.f1;
    _20 = _0.f0;
    _17 = T4_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
    _19 = f686_raise(_17, _18, _5, _2, _3);
    return ();
}

/// `std::collections::btree_map::search::search_by<std::string::String, boy_core::anarchy::Player, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<std::string::String, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<std::string::String, impl std::string::impl-Ord-for-String>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<std::string::String, impl std::string::impl-Ord-for-String>>>`
#[inline(always)]
pub unsafe fn f728_search_by(mut _0: *mut u8, mut _1: usize, mut _2: T30_Block) -> T165_Result {
    let mut _3: T165_Result;
    let mut _4: T4_RefSlice;
    let mut _5: T4_RefSlice;
    let mut _6: *mut u8;
    let mut _8: usize;
    _5 = f455_keys(_0);
    _8 = _5.f1;
    _6 = _5.f0;
    _4 = T4_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _3 = f758_search(_4, _1, _2);
    return _3;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::at<std::string::String, boy_core::anarchy::Player>`
#[inline(always)]
pub unsafe fn f729_at(mut _0: *mut u8, mut _1: usize) -> T93_generated_5515cc7a453fbe40 {
    let mut _2: T93_generated_5515cc7a453fbe40;
    let mut _3: T4_RefSlice;
    let mut _4: T4_RefSlice;
    let mut _5: T96_generated_5515cc7a453fbe40;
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
    _5 = f552_slots(_6, _7, _8, _9);
    _3 = _5.f0;
    _4 = _5.f1;
    _15 = _1;
    _21 = _3.f1;
    _19 = _3.f0;
    _21 = rt::Int::sub(_21, _15);
    _21 = rt::Int::sub(_21, 1usize);
    _25 = _19.cast::<T126_Slot>().wrapping_add(_15).cast::<u8>();
    _14 = _25;
    _13 = f405_get(_14);
    _18 = _1;
    _21 = _4.f1;
    _19 = _4.f0;
    _21 = rt::Int::sub(_21, _18);
    _21 = rt::Int::sub(_21, 1usize);
    _25 = _19.cast::<T178_Slot>().wrapping_add(_18).cast::<u8>();
    _17 = _25;
    _16 = f405_get(_17);
    _2 = T93_generated_5515cc7a453fbe40 { f0: rt::non_null_field(_13), f1: rt::non_null_field(_16) };
    return _2;
}

/// `core::slice::copying::read_array<u8, 32>`
#[inline]
pub unsafe fn f730_read_array(mut _0: T4_RefSlice) -> [u8; 32] {
    let mut _1: [u8; 32];
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: *mut u8;
    let mut _5: T4_RefSlice;
    let mut _6: T4_RefSlice;
    let mut _7: *mut u8;
    let mut _8: T4_RefSlice;
    let mut _9: *mut u8;
    let mut _11: usize;
    _3 = 32usize;
    _2 = _3 == 0usize;
    if _2 {
        _5 = f732_empty_mut();
        _11 = _5.f1;
        _9 = _5.f0;
        _6 = T4_RefSlice { f0: rt::non_null_field(_9), f1: _11 };
        _4 = f733_to_mut_array(_6);
        _1 = _4.cast::<[u8; 32]>().read();
    } else {
        _11 = _0.f1;
        _9 = _0.f0;
        _8 = T4_RefSlice { f0: rt::non_null_field(_9), f1: _11 };
        _7 = f814_to_array(_8);
        _1 = _7.cast::<[u8; 32]>().read();
    }
    return _1;
}

/// `core::slice::index::between<u8>`
#[inline]
pub unsafe fn f731_between(mut _0: T4_RefSlice, mut _1: usize, mut _2: usize) -> T4_RefSlice {
    let mut _3: T4_RefSlice;
    let mut _4: T4_RefSlice;
    let mut _5: *mut u8;
    let mut _6: T4_RefSlice;
    let mut _7: T96_generated_5515cc7a453fbe40;
    let mut _8: T96_generated_5515cc7a453fbe40;
    let mut _9: *mut u8;
    let mut _11: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        _7 = f99_split_at(_0, _2);
        _6 = _7.f0;
        _8 = f99_split_at(_6, _1);
        _5.cast::<T96_generated_5515cc7a453fbe40>().write(_8);
        _11 = _5.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
        _9 = rt::non_null(_5.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
        _4 = T4_RefSlice { f0: rt::non_null_field(_9), f1: _11 };
    }
    _11 = _4.f1;
    _9 = _4.f0;
    _3 = T4_RefSlice { f0: rt::non_null_field(_9), f1: _11 };
    return _3;
}

/// `core::slice::views::empty_mut<u8>`
#[inline]
pub unsafe fn f732_empty_mut() -> T4_RefSlice {
    let mut _0: T4_RefSlice;
    let mut _1: T4_RefSlice;
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: T4_RefSlice;
    let mut _6: *mut u8;
    let mut _7: *mut u8;
    let mut _9: usize;
    _3 = core::ptr::without_provenance_mut::<u8>(0usize);
    _4 = align_of::<[u8; 0]>();
    _2 = _3.with_addr(_4);
    _6 = _2;
    _5 = T4_RefSlice { f0: rt::non_null_field(_6), f1: 0usize };
    _9 = _5.f1;
    _7 = _5.f0;
    _1 = T4_RefSlice { f0: rt::non_null_field(_7), f1: _9 };
    _9 = _1.f1;
    _7 = _1.f0;
    _0 = T4_RefSlice { f0: rt::non_null_field(_7), f1: _9 };
    return _0;
}

/// `core::slice::views::to_mut_array<u8, 16>`
/// `core::slice::views::to_mut_array<u8, 32>`
/// `core::slice::views::to_mut_array<core::slot::Slot<std::string::String>, 16>`
/// `core::slice::views::to_mut_array<core::slot::Slot<boy_core::input::Change>, 16>`
/// `core::slice::views::to_mut_array<core::slot::Slot<std::string::String>, 1>`
/// `core::slice::views::to_mut_array<core::slot::Slot<boy_core::input::Change>, 1>`
/// `core::slice::views::to_mut_array<core::slot::Slot<u64>, 16>`
/// `core::slice::views::to_mut_array<core::slot::Slot<u64>, 1>`
/// `core::slice::views::to_mut_array<core::slot::Slot<boy_core::anarchy::Player>, 16>`
/// `core::slice::views::to_mut_array<core::slot::Slot<boy_core::anarchy::Player>, 1>`
#[inline]
pub unsafe fn f733_to_mut_array(mut _0: T4_RefSlice) -> *mut u8 {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    _2 = _0.f0;
    _1 = _2;
    return _1;
}

/// `core::slice::copying::to_array<u8, 16>`
#[inline]
pub unsafe fn f734_to_array(mut _0: T4_RefSlice) -> *mut u8 {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: usize;
    _3 = size_of::<[u8; 16]>();
    _2 = _0.f0;
    _1 = _2;
    return _1;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::remove<std::string::String, boy_core::input::Change>`
#[inline(always)]
pub unsafe fn f735_remove(mut _0: *mut u8, mut _1: usize) -> T18_generated_5515cc7a453fbe40 {
    let mut _2: T18_generated_5515cc7a453fbe40;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: T4_RefSlice;
    let mut _6: T4_RefSlice;
    let mut _7: T12_String;
    let mut _8: T19_Change;
    let mut _9: T95_generated_5515cc7a453fbe40;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: u16;
    let mut _14: u16;
    let mut _15: T96_generated_5515cc7a453fbe40;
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
    _9 = T95_generated_5515cc7a453fbe40 { f0: _10, f1: _11 };
    _3 = _9.f0;
    _4 = _9.f1;
    _20 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _18 = _20 as usize;
    _21 = _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _19 = _21 as usize;
    _17 = _0;
    _15 = f292_slots_mut_by(_17, _18, _3, _19);
    _5 = _15.f0;
    _6 = _15.f1;
    _22 = _1;
    _34 = _5.f1;
    _32 = _5.f0;
    _34 = rt::Int::sub(_34, _22);
    _34 = rt::Int::sub(_34, 1usize);
    _38 = _32.cast::<T126_Slot>().wrapping_add(_22).cast::<u8>();
    _23 = _38;
    _7 = f233_take(_23);
    _24 = _1;
    _34 = _6.f1;
    _32 = _6.f0;
    _34 = rt::Int::sub(_34, _24);
    _34 = rt::Int::sub(_34, 1usize);
    _38 = _32.cast::<T132_Slot>().wrapping_add(_24).cast::<u8>();
    _25 = _38;
    _8 = f293_take(_25);
    _26 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
    _27 = rt::Int::sub(_26, 1u16);
    _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().write(_27);
    _28 = _0;
    _29 = _0.wrapping_add(const { rt::pick(6, 10) });
    _30 = _0.wrapping_add(const { rt::pick(10, 14) });
    _31 = f815_close(_28, _29, _3, _30, _4, _1);
    _2 = T18_generated_5515cc7a453fbe40 { f0: _7, f1: _8 };
    return _2;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::append<std::string::String, boy_core::input::Change>`
pub unsafe fn f736_append(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: ();
    _4 = _0;
    _3 = _1;
    _5 = f740_move_tail(_3, 0usize, _4);
    return ();
}

/// `alloc::vec::editing::impl-Vec-T-A::append<std::collections::btree_map::node::Node<std::string::String, boy_core::input::Change>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::editing::impl-Vec-T-A::append<std::collections::btree_map::node::Node<std::string::String, u64>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::editing::impl-Vec-T-A::append<std::collections::btree_map::node::Node<std::string::String, boy_core::anarchy::Player>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f737_append(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: ();
    _4 = _0;
    _3 = _1;
    _5 = f742_move_tail(_3, 0usize, _4);
    return ();
}

/// `std::collections::btree_map::search::search_along<std::string::String, boy_core::input::Change, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<std::string::String, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<std::string::String, impl std::string::impl-Ord-for-String>>>`
#[inline(always)]
pub unsafe fn f738_search_along(mut _0: *mut u8, mut _1: T33_Trend, mut _2: usize, mut _3: T90_Box) -> T165_Result {
    let mut _4: T165_Result;
    let mut _5: T4_RefSlice;
    let mut _6: T4_RefSlice;
    let mut _7: *mut u8;
    let mut _9: usize;
    _6 = f816_keys(_0);
    _9 = _6.f1;
    _7 = _6.f0;
    _5 = T4_RefSlice { f0: rt::non_null_field(_7), f1: _9 };
    _4 = f627_follow(_5, _1, _2, _3);
    return _4;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::with_capacity<std::string::String, boy_core::input::Change>`
#[inline]
pub unsafe fn f739_with_capacity(mut _0: usize) -> T29_Row {
    let mut _1: T29_Row;
    let mut _2: u16;
    let mut _3: *mut u8;
    let mut _4: T30_Block;
    let mut _5: u16;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: T30_Block;
    {
        let mut storage = core::mem::MaybeUninit::<T30_Block>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        _2 = f817_checked(_0);
        _4 = f818_new(_0);
        _3.cast::<T30_Block>().write(_4);
        _7 = _3;
        _6 = f295_shortcut(_7, 0usize, _0);
        _5 = rt::exact!(_6, usize, u16);
        _8 = _3.cast::<T30_Block>().read();
        _1 = T29_Row { f0: _8, f1: 0u16, f2: 0u16, f3: _2, f4: _5 };
    }
    return _1;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::move_tail<std::string::String, boy_core::input::Change>`
#[inline(never)]
pub unsafe fn f740_move_tail(mut _0: *mut u8, mut _1: usize, mut _2: *mut u8) -> () {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: T4_RefSlice;
    let mut _6: T4_RefSlice;
    let mut _7: T4_RefSlice;
    let mut _8: T4_RefSlice;
    let mut _9: T95_generated_5515cc7a453fbe40;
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
    let mut _20: T96_generated_5515cc7a453fbe40;
    let mut _22: *mut u8;
    let mut _23: usize;
    let mut _24: usize;
    let mut _25: usize;
    let mut _26: u16;
    let mut _27: u16;
    let mut _28: u16;
    let mut _29: T96_generated_5515cc7a453fbe40;
    let mut _31: *mut u8;
    let mut _32: usize;
    let mut _33: usize;
    let mut _34: usize;
    let mut _35: u16;
    let mut _36: u16;
    let mut _37: u16;
    let mut _39: T4_RefSlice;
    let mut _40: T4_RefSlice;
    let mut _41: ();
    let mut _43: T4_RefSlice;
    let mut _44: T4_RefSlice;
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
    _9 = T95_generated_5515cc7a453fbe40 { f0: _10, f1: _12 };
    _3 = _9.f0;
    _4 = _9.f1;
    _15 = _2;
    _16 = _2.wrapping_add(const { rt::pick(6, 10) });
    _17 = _2.wrapping_add(const { rt::pick(8, 12) });
    _18 = _2.wrapping_add(const { rt::pick(10, 14) });
    _19 = f525_reserve(_15, _16, _17, _18, _4, _3);
    _26 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _23 = _26 as usize;
    _27 = _0.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _24 = _27 as usize;
    _28 = _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _25 = _28 as usize;
    _22 = _0;
    _20 = f292_slots_mut_by(_22, _23, _24, _25);
    _5 = _20.f0;
    _6 = _20.f1;
    _35 = _2.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _32 = _35 as usize;
    _36 = _2.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _33 = _36 as usize;
    _37 = _2.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _34 = _37 as usize;
    _31 = _2;
    _29 = f292_slots_mut_by(_31, _32, _33, _34);
    _7 = _29.f0;
    _8 = _29.f1;
    _51 = _7.f1;
    _49 = _7.f0;
    _40 = T4_RefSlice { f0: rt::non_null_field(_49), f1: _51 };
    _51 = _5.f1;
    _49 = _5.f0;
    _39 = T4_RefSlice { f0: rt::non_null_field(_49), f1: _51 };
    _41 = f748_transfer(_39, _1, _40, _4, _3);
    _51 = _8.f1;
    _49 = _8.f0;
    _44 = T4_RefSlice { f0: rt::non_null_field(_49), f1: _51 };
    _51 = _6.f1;
    _49 = _6.f0;
    _43 = T4_RefSlice { f0: rt::non_null_field(_49), f1: _51 };
    _45 = f749_transfer(_43, _1, _44, _4, _3);
    _46 = rt::exact!(_1, usize, u16);
    _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().write(_46);
    _48 = rt::Int::add(_4, _3);
    _47 = rt::exact!(_48, usize, u16);
    _2.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().write(_47);
    return ();
}

/// `alloc::vec::impl-Vec-T::with_capacity<std::collections::btree_map::node::Node<std::string::String, boy_core::input::Change>>`
/// `alloc::vec::impl-Vec-T::with_capacity<std::collections::btree_map::node::Node<std::string::String, boy_core::anarchy::Player>>`
/// `alloc::vec::impl-Vec-T::with_capacity<std::collections::btree_map::node::Node<std::string::String, u64>>`
#[inline]
pub unsafe fn f741_with_capacity(mut _0: usize) -> T8_Vec {
    let mut _1: T8_Vec;
    let mut _2: T9_Header;
    let mut _3: *mut u8;
    let mut _4: T10_Global;
    _3 = f819_allocate(_0);
    _2 = T9_Header { f0: rt::non_null_field(_3), f1: _0, f2: 0usize };
    _4 = T10_Global {  };
    _1 = T8_Vec { f0: _2, f1: _4 };
    return _1;
}

/// `alloc::vec::editing::impl-Vec-T-A::move_tail<std::collections::btree_map::node::Node<std::string::String, boy_core::input::Change>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::editing::impl-Vec-T-A::move_tail<std::collections::btree_map::node::Node<std::string::String, boy_core::anarchy::Player>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::editing::impl-Vec-T-A::move_tail<std::collections::btree_map::node::Node<std::string::String, u64>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f742_move_tail(mut _0: *mut u8, mut _1: usize, mut _2: *mut u8) -> () {
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: ();
    _5 = _2;
    _4 = _0;
    _6 = f820_move_tail_to(_4, _1, _5);
    return ();
}

/// `alloc::vec::buffer::make_room<std::collections::btree_map::node::Node<std::string::String, boy_core::input::Change>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::buffer::make_room<std::collections::btree_map::node::Node<std::string::String, boy_core::anarchy::Player>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::buffer::make_room<std::collections::btree_map::node::Node<std::string::String, u64>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
#[inline]
pub unsafe fn f743_make_room(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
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
        _8 = size_of::<T28_Node>();
        _7 = f559_larger_capacity(_3, _4, _2, _8);
        _10 = rt::non_null(_0.cast::<*mut u8>().read());
        _9 = f599_grow_to(_1, _10, _4, _7);
        _0.cast::<*mut u8>().write(_9);
        _0.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().write(_7);
    }
    return ();
}

/// `std::collections::btree_map::room::rounded`
#[inline(always)]
pub unsafe fn f744_rounded(mut _0: usize, mut _1: usize) -> usize {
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
pub unsafe fn f745_is_possible(mut _0: usize, mut _1: usize, mut _2: usize, mut _3: usize) -> bool {
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: *mut u8;
    let mut _10: T197_Option;
    let mut _11: T197_Option;
    let mut _12: T218_generated_5515cc7a453fbe40;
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
                let mut storage = core::mem::MaybeUninit::<T218_generated_5515cc7a453fbe40>::uninit();
                _9 = (&raw mut storage).cast::<u8>();
                _10 = f821_checked_mul(_0, _1);
                _11 = f821_checked_mul(_0, _2);
                _12 = T218_generated_5515cc7a453fbe40 { f0: _10, f1: _11 };
                _9.cast::<T218_generated_5515cc7a453fbe40>().write(_12);
                _24 = <T197_Option as rt::Enum>::variant(_9, true);
                match _24 as u32 {
                    1 => {
                    }
                    _ => {
                        break 'b1;
                    }
                }
                _24 = <T197_Option as rt::Enum>::variant(_9.wrapping_add(const { rt::pick(8, 16) }), true);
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
    _13 = f492_has_shortcut(_1, _2);
    if _13 {
        _7 = 65535u16 as usize;
    } else {
        _14 = !0usize;
        _7 = rt::Int::div(_14, 2usize);
    }
    _8 = f594_padding(_0, _1, _3);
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
pub unsafe fn f746_try_allocate_bytes(mut _0: usize, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T141_Result;
    let mut _6: *mut u8;
    let mut _10: u32;
    _4 = S8_LEDGER.get();
    _3 = _4;
    _5 = f308_take(_0, _1);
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

/// `std::collections::btree_map::room::slide<std::string::String, boy_core::input::Change>`
#[inline(always)]
pub unsafe fn f747_slide(mut _0: *mut u8, mut _1: usize, mut _2: usize, mut _3: usize, mut _4: usize) -> () {
    let mut _5: T4_RefSlice;
    let mut _6: T4_RefSlice;
    let mut _7: *mut u8;
    let mut _8: ();
    let mut _9: T96_generated_5515cc7a453fbe40;
    let mut _10: *mut u8;
    let mut _11: T4_RefSlice;
    let mut _12: ();
    let mut _13: T4_RefSlice;
    let mut _14: ();
    let mut _15: *mut u8;
    let mut _16: ();
    let mut _17: *mut u8;
    let mut _19: usize;
    _7 = _0;
    _8 = f294_move_start(_7, _1, 0usize);
    _10 = _0;
    _9 = f330_slots_mut(_10, 0usize, _3);
    _5 = _9.f0;
    _6 = _9.f1;
    _19 = _5.f1;
    _17 = _5.f0;
    _11 = T4_RefSlice { f0: rt::non_null_field(_17), f1: _19 };
    _12 = f822_slide_column(_11, _1, _2, _4);
    _19 = _6.f1;
    _17 = _6.f0;
    _13 = T4_RefSlice { f0: rt::non_null_field(_17), f1: _19 };
    _14 = f823_slide_column(_13, _1, _2, _4);
    _15 = _0;
    _16 = f294_move_start(_15, 0usize, _2);
    return ();
}

/// `std::collections::btree_map::room::transfer<std::string::String>`
#[inline(always)]
pub unsafe fn f748_transfer(mut _0: T4_RefSlice, mut _1: usize, mut _2: T4_RefSlice, mut _3: usize, mut _4: usize) -> () {
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T4_RefSlice;
    let mut _8: T4_RefSlice;
    let mut _10: T4_RefSlice;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: T4_RefSlice;
    let mut _14: T4_RefSlice;
    let mut _15: T4_RefSlice;
    let mut _16: ();
    let mut _17: T96_generated_5515cc7a453fbe40;
    let mut _18: T96_generated_5515cc7a453fbe40;
    let mut _19: T96_generated_5515cc7a453fbe40;
    let mut _20: T96_generated_5515cc7a453fbe40;
    let mut _21: *mut u8;
    let mut _23: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
            _6 = (&raw mut storage).cast::<u8>();
            {
                let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
                _11 = (&raw mut storage).cast::<u8>();
                {
                    let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
                    _12 = (&raw mut storage).cast::<u8>();
                    _23 = _2.f1;
                    _21 = _2.f0;
                    _7 = T4_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _17 = f553_split_at(_7, _3);
                    _6.cast::<T96_generated_5515cc7a453fbe40>().write(_17);
                    _23 = _6.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
                    _21 = rt::non_null(_6.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
                    _8 = T4_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _18 = f553_split_at(_8, _4);
                    _5.cast::<T96_generated_5515cc7a453fbe40>().write(_18);
                    _23 = _0.f1;
                    _21 = _0.f0;
                    _13 = T4_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _19 = f553_split_at(_13, _1);
                    _12.cast::<T96_generated_5515cc7a453fbe40>().write(_19);
                    _23 = _12.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
                    _21 = rt::non_null(_12.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
                    _14 = T4_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _20 = f553_split_at(_14, _4);
                    _11.cast::<T96_generated_5515cc7a453fbe40>().write(_20);
                    _23 = _11.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                    _21 = rt::non_null(_11.cast::<*mut u8>().read());
                    _15 = T4_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _23 = _5.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                    _21 = rt::non_null(_5.cast::<*mut u8>().read());
                    _10 = T4_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _16 = f825_move_column(_10, _15);
                }
            }
        }
    }
    return ();
}

/// `std::collections::btree_map::room::transfer<boy_core::input::Change>`
#[inline(always)]
pub unsafe fn f749_transfer(mut _0: T4_RefSlice, mut _1: usize, mut _2: T4_RefSlice, mut _3: usize, mut _4: usize) -> () {
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T4_RefSlice;
    let mut _8: T4_RefSlice;
    let mut _10: T4_RefSlice;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: T4_RefSlice;
    let mut _14: T4_RefSlice;
    let mut _15: T4_RefSlice;
    let mut _16: ();
    let mut _17: T96_generated_5515cc7a453fbe40;
    let mut _18: T96_generated_5515cc7a453fbe40;
    let mut _19: T96_generated_5515cc7a453fbe40;
    let mut _20: T96_generated_5515cc7a453fbe40;
    let mut _21: *mut u8;
    let mut _23: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
            _6 = (&raw mut storage).cast::<u8>();
            {
                let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
                _11 = (&raw mut storage).cast::<u8>();
                {
                    let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
                    _12 = (&raw mut storage).cast::<u8>();
                    _23 = _2.f1;
                    _21 = _2.f0;
                    _7 = T4_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _17 = f826_split_at_mut(_7, _3);
                    _6.cast::<T96_generated_5515cc7a453fbe40>().write(_17);
                    _23 = _6.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
                    _21 = rt::non_null(_6.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
                    _8 = T4_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _18 = f826_split_at_mut(_8, _4);
                    _5.cast::<T96_generated_5515cc7a453fbe40>().write(_18);
                    _23 = _0.f1;
                    _21 = _0.f0;
                    _13 = T4_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _19 = f826_split_at_mut(_13, _1);
                    _12.cast::<T96_generated_5515cc7a453fbe40>().write(_19);
                    _23 = _12.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
                    _21 = rt::non_null(_12.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
                    _14 = T4_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _20 = f826_split_at_mut(_14, _4);
                    _11.cast::<T96_generated_5515cc7a453fbe40>().write(_20);
                    _23 = _11.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                    _21 = rt::non_null(_11.cast::<*mut u8>().read());
                    _15 = T4_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _23 = _5.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                    _21 = rt::non_null(_5.cast::<*mut u8>().read());
                    _10 = T4_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _16 = f827_move_column(_10, _15);
                }
            }
        }
    }
    return ();
}

/// `std::collections::btree_map::shifting::carry<std::string::String>`
#[inline(always)]
pub unsafe fn f750_carry(mut _0: T4_RefSlice, mut _1: usize, mut _2: usize, mut _3: bool) -> () {
    let mut _4: T4_RefSlice;
    let mut _5: T4_RefSlice;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: [T126_Slot; 1];
    let mut _9: T4_RefSlice;
    let mut _10: T4_RefSlice;
    let mut _11: ();
    let mut _12: bool;
    let mut _13: T4_RefSlice;
    let mut _14: T4_RefSlice;
    let mut _15: T96_generated_5515cc7a453fbe40;
    let mut _16: T4_RefSlice;
    let mut _18: T4_RefSlice;
    let mut _19: T4_RefSlice;
    let mut _20: ();
    let mut _21: T96_generated_5515cc7a453fbe40;
    let mut _22: T4_RefSlice;
    let mut _24: T4_RefSlice;
    let mut _25: T4_RefSlice;
    let mut _26: ();
    let mut _27: *mut u8;
    let mut _29: usize;
    _7 = f602_size_of();
    _6 = _7 <= 64usize;
    if _6 {
        _29 = _0.f1;
        _27 = _0.f0;
        _9 = T4_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _8 = f828_take(_9, _1);
        _29 = _0.f1;
        _27 = _0.f0;
        _10 = T4_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _11 = f829_put(_10, _2, _8);
        return ();
    }
    _12 = _1 == _2;
    if _12 {
        return ();
    }
    if _3 {
        _29 = _0.f1;
        _27 = _0.f0;
        _16 = T4_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _15 = f553_split_at(_16, _2);
        _13 = _15.f0;
        _14 = _15.f1;
        _29 = _14.f1;
        _27 = _14.f0;
        _19 = T4_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _29 = _13.f1;
        _27 = _13.f0;
        _18 = T4_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _20 = f830_carry_across(_18, _1, _19, 0usize);
        return ();
    }
    _29 = _0.f1;
    _27 = _0.f0;
    _22 = T4_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _21 = f553_split_at(_22, _1);
    _4 = _21.f0;
    _5 = _21.f1;
    _29 = _4.f1;
    _27 = _4.f0;
    _25 = T4_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _29 = _5.f1;
    _27 = _5.f0;
    _24 = T4_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _26 = f830_carry_across(_24, 0usize, _25, _2);
    return ();
}

/// `std::collections::btree_map::shifting::carry<boy_core::input::Change>`
#[inline(always)]
pub unsafe fn f751_carry(mut _0: T4_RefSlice, mut _1: usize, mut _2: usize, mut _3: bool) -> () {
    let mut _4: T4_RefSlice;
    let mut _5: T4_RefSlice;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: [T132_Slot; 1];
    let mut _9: T4_RefSlice;
    let mut _10: T4_RefSlice;
    let mut _11: ();
    let mut _12: bool;
    let mut _13: T4_RefSlice;
    let mut _14: T4_RefSlice;
    let mut _15: T96_generated_5515cc7a453fbe40;
    let mut _16: T4_RefSlice;
    let mut _18: T4_RefSlice;
    let mut _19: T4_RefSlice;
    let mut _20: ();
    let mut _21: T96_generated_5515cc7a453fbe40;
    let mut _22: T4_RefSlice;
    let mut _24: T4_RefSlice;
    let mut _25: T4_RefSlice;
    let mut _26: ();
    let mut _27: *mut u8;
    let mut _29: usize;
    _7 = f603_size_of();
    _6 = _7 <= 64usize;
    if _6 {
        _29 = _0.f1;
        _27 = _0.f0;
        _9 = T4_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _8 = f831_take(_9, _1);
        _29 = _0.f1;
        _27 = _0.f0;
        _10 = T4_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _11 = f832_put(_10, _2, _8);
        return ();
    }
    _12 = _1 == _2;
    if _12 {
        return ();
    }
    if _3 {
        _29 = _0.f1;
        _27 = _0.f0;
        _16 = T4_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _15 = f826_split_at_mut(_16, _2);
        _13 = _15.f0;
        _14 = _15.f1;
        _29 = _14.f1;
        _27 = _14.f0;
        _19 = T4_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _29 = _13.f1;
        _27 = _13.f0;
        _18 = T4_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _20 = f833_carry_across(_18, _1, _19, 0usize);
        return ();
    }
    _29 = _0.f1;
    _27 = _0.f0;
    _22 = T4_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _21 = f826_split_at_mut(_22, _1);
    _4 = _21.f0;
    _5 = _21.f1;
    _29 = _4.f1;
    _27 = _4.f0;
    _25 = T4_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _29 = _5.f1;
    _27 = _5.f0;
    _24 = T4_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _26 = f833_carry_across(_24, 0usize, _25, _2);
    return ();
}

/// `std::collections::btree_map::shifting::take<std::string::String, 16>`
#[inline(always)]
pub unsafe fn f752_take(mut _0: T4_RefSlice, mut _1: usize) -> [T126_Slot; 16] {
    let mut _2: [T126_Slot; 16];
    let mut _3: *mut u8;
    let mut _4: T4_RefSlice;
    let mut _5: *mut u8;
    let mut _7: usize;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T4_RefSlice { f0: rt::non_null_field(_5), f1: _7 };
    _3 = f834_chunk_at_mut(_4, _1);
    _2 = f835_take_all(_3);
    return _2;
}

/// `std::collections::btree_map::shifting::put<std::string::String, 16>`
#[inline(always)]
pub unsafe fn f753_put(mut _0: T4_RefSlice, mut _1: usize, mut _2: [T126_Slot; 16]) -> () {
    let mut _3: [T126_Slot; 16];
    let mut _4: *mut u8;
    let mut _5: T4_RefSlice;
    let mut _6: *mut u8;
    let mut _8: usize;
    let mut _10: ();
    _3 = _2;
    _8 = _0.f1;
    _6 = _0.f0;
    _5 = T4_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _4 = f834_chunk_at_mut(_5, _1);
    _6 = _4;
    _10 = f836_drop(_6);
    _6.cast::<[T126_Slot; 16]>().write(_3);
    return ();
}

/// `std::collections::btree_map::shifting::take<boy_core::input::Change, 16>`
#[inline(always)]
pub unsafe fn f755_take(mut _0: T4_RefSlice, mut _1: usize) -> [T132_Slot; 16] {
    let mut _2: [T132_Slot; 16];
    let mut _3: *mut u8;
    let mut _4: T4_RefSlice;
    let mut _5: *mut u8;
    let mut _7: usize;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T4_RefSlice { f0: rt::non_null_field(_5), f1: _7 };
    _3 = f837_chunk_at_mut(_4, _1);
    _2 = f838_take_all(_3);
    return _2;
}

/// `std::collections::btree_map::shifting::put<boy_core::input::Change, 16>`
#[inline(always)]
pub unsafe fn f756_put(mut _0: T4_RefSlice, mut _1: usize, mut _2: [T132_Slot; 16]) -> () {
    let mut _3: [T132_Slot; 16];
    let mut _4: *mut u8;
    let mut _5: T4_RefSlice;
    let mut _6: *mut u8;
    let mut _8: usize;
    let mut _10: ();
    _3 = _2;
    _8 = _0.f1;
    _6 = _0.f0;
    _5 = T4_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _4 = f837_chunk_at_mut(_5, _1);
    _6 = _4;
    _10 = f839_drop(_6);
    _6.cast::<[T132_Slot; 16]>().write(_3);
    return ();
}

/// `std::collections::btree_map::search::probe<std::string::String, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<std::string::String, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<std::string::String, impl std::string::impl-Ord-for-String>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<std::string::String, impl std::string::impl-Ord-for-String>>>`
#[inline(always)]
pub unsafe fn f757_probe(mut _0: T4_RefSlice, mut _1: usize, mut _2: T30_Block) -> T205_Ordering {
    let mut _3: T205_Ordering;
    let mut _4: T30_Block;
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
    _13 = _7.cast::<T12_String>().wrapping_add(_6).cast::<u8>();
    _5 = _13;
    _3 = f840_against(_4, _5);
    return _3;
}

/// `std::collections::btree_map::search::search<std::string::String, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<std::string::String, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<std::string::String, impl std::string::impl-Ord-for-String>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<std::string::String, impl std::string::impl-Ord-for-String>>>`
#[inline(always)]
pub unsafe fn f758_search(mut _0: T4_RefSlice, mut _1: usize, mut _2: T30_Block) -> T165_Result {
    let mut _3: T165_Result;
    let mut _4: bool;
    let mut _5: T165_Result;
    let mut _6: T4_RefSlice;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: bool;
    let mut _10: usize;
    let mut _11: T165_Result;
    let mut _12: T4_RefSlice;
    let mut _13: bool;
    let mut _14: bool;
    let mut _15: bool;
    let mut _16: usize;
    let mut _17: T205_Ordering;
    let mut _18: T4_RefSlice;
    let mut _19: *mut u8;
    let mut _20: T4_RefSlice;
    let mut _21: T215_Result;
    let mut _22: usize;
    let mut _23: T165_Result;
    let mut _24: usize;
    let mut _25: T165_Result;
    let mut _26: T4_RefSlice;
    let mut _27: *mut u8;
    let mut _29: usize;
    let mut _30: u32;
    _4 = f784_is_like_number();
    if _4 {
        _29 = _0.f1;
        _27 = _0.f0;
        _6 = T4_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _5 = f841_narrow(_6, _2);
        return _5;
    }
    'b0: {
        'b1: {
            'b2: {
                'b3: {
                    _7 = f786_is_like_text();
                    if _7 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _10 = f97_len(_0);
                _8 = _10 >= 16usize;
                if _8 {
                } else {
                    break 'b1;
                }
                _9 = f787_is_spread(_1);
                if _9 {
                } else {
                    break 'b1;
                }
            }
            _29 = _0.f1;
            _27 = _0.f0;
            _12 = T4_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
            _11 = f842_scan(_12, _2);
            return _11;
        }
    }
    'b4: {
        'b5: {
            _13 = f789_is_plain();
            if _13 {
            } else {
                break 'b5;
            }
            _16 = f97_len(_0);
            _14 = _16 >= 16usize;
            if _14 {
            } else {
                break 'b5;
            }
            _29 = _0.f1;
            _27 = _0.f0;
            _18 = T4_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
            _17 = f757_probe(_18, 3usize, _2);
            _15 = f790_is_lt(_17);
            if _15 {
            } else {
                break 'b5;
            }
            {
                let mut storage = core::mem::MaybeUninit::<T215_Result>::uninit();
                _19 = (&raw mut storage).cast::<u8>();
                _29 = _0.f1;
                _27 = _0.f0;
                _20 = T4_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
                _21 = f843_stride(_20, 0usize, 3usize, 0usize, _2);
                _19.cast::<T215_Result>().write(_21);
                _30 = <T215_Result as rt::Enum>::variant(_19, true);
                match _30 as u32 {
                    0 => {
                        _22 = _19.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                        _23 = T165_Result::v0(_22);
                        return _23;
                    }
                    1 => {
                        _24 = _19.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                        _25 = T165_Result::v1(_24);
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
    _26 = T4_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _3 = f844_halve(_26, _2);
    return _3;
}

/// `std::collections::btree_map::shifting::lower_chunks<std::string::String>`
#[inline(never)]
pub unsafe fn f759_lower_chunks(mut _0: T4_RefSlice, mut _1: usize) -> () {
    let mut _2: usize;
    let mut _3: [T126_Slot; 16];
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: T4_RefSlice;
    let mut _8: T4_RefSlice;
    let mut _9: usize;
    let mut _10: bool;
    let mut _11: [T126_Slot; 16];
    let mut _13: T4_RefSlice;
    let mut _14: usize;
    let mut _15: usize;
    let mut _16: usize;
    let mut _17: bool;
    let mut _18: T4_RefSlice;
    let mut _19: ();
    let mut _20: T4_RefSlice;
    let mut _21: ();
    let mut _22: *mut u8;
    let mut _24: usize;
    _24 = _0.f1;
    _22 = _0.f0;
    _6 = T4_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _5 = f97_len(_6);
    _2 = rt::Int::sub(_5, 1usize);
    _9 = rt::Int::add(_1, 1usize);
    _24 = _0.f1;
    _22 = _0.f0;
    _8 = T4_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _3 = f752_take(_8, _9);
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
                _13 = T4_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
                _11 = f752_take(_13, _14);
                _24 = _0.f1;
                _22 = _0.f0;
                _18 = T4_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
                _19 = f753_put(_18, _4, _11);
                _4 = rt::Int::add(_4, 16usize);
            } else {
                break 'b0;
            }
        }
    }
    _24 = _0.f1;
    _22 = _0.f0;
    _20 = T4_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _21 = f753_put(_20, _1, _3);
    return ();
}

/// `std::collections::btree_map::shifting::lower_chunks<u64>`
#[inline(never)]
pub unsafe fn f760_lower_chunks(mut _0: T4_RefSlice, mut _1: usize) -> () {
    let mut _2: usize;
    let mut _3: [T181_Slot; 16];
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: T4_RefSlice;
    let mut _8: T4_RefSlice;
    let mut _9: usize;
    let mut _10: bool;
    let mut _11: [T181_Slot; 16];
    let mut _13: T4_RefSlice;
    let mut _14: usize;
    let mut _15: usize;
    let mut _16: usize;
    let mut _17: bool;
    let mut _18: T4_RefSlice;
    let mut _19: ();
    let mut _20: T4_RefSlice;
    let mut _21: ();
    let mut _22: *mut u8;
    let mut _24: usize;
    _24 = _0.f1;
    _22 = _0.f0;
    _6 = T4_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _5 = f97_len(_6);
    _2 = rt::Int::sub(_5, 1usize);
    _9 = rt::Int::add(_1, 1usize);
    _24 = _0.f1;
    _22 = _0.f0;
    _8 = T4_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _3 = f846_take(_8, _9);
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
                _13 = T4_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
                _11 = f846_take(_13, _14);
                _24 = _0.f1;
                _22 = _0.f0;
                _18 = T4_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
                _19 = f847_put(_18, _4, _11);
                _4 = rt::Int::add(_4, 16usize);
            } else {
                break 'b0;
            }
        }
    }
    _24 = _0.f1;
    _22 = _0.f0;
    _20 = T4_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _21 = f847_put(_20, _1, _3);
    return ();
}

/// `std::collections::btree_map::shifting::lower<std::string::String, u64>`
#[inline(always)]
pub unsafe fn f761_lower(mut _0: T4_RefSlice, mut _1: T4_RefSlice, mut _2: usize, mut _3: usize, mut _4: usize) -> () {
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: bool;
    let mut _12: T4_RefSlice;
    let mut _13: usize;
    let mut _14: ();
    let mut _16: T4_RefSlice;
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
                _12 = T4_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
                _14 = f750_carry(_12, _7, _13, false);
                _17 = _5;
                _21 = _1.f1;
                _19 = _1.f0;
                _16 = T4_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
                _18 = f762_carry(_16, _7, _17, false);
                _5 = rt::Int::add(_5, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `std::collections::btree_map::shifting::carry<u64>`
#[inline(always)]
pub unsafe fn f762_carry(mut _0: T4_RefSlice, mut _1: usize, mut _2: usize, mut _3: bool) -> () {
    let mut _4: T4_RefSlice;
    let mut _5: T4_RefSlice;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: [T181_Slot; 1];
    let mut _9: T4_RefSlice;
    let mut _10: T4_RefSlice;
    let mut _11: ();
    let mut _12: bool;
    let mut _13: T4_RefSlice;
    let mut _14: T4_RefSlice;
    let mut _15: T96_generated_5515cc7a453fbe40;
    let mut _16: T4_RefSlice;
    let mut _18: T4_RefSlice;
    let mut _19: T4_RefSlice;
    let mut _20: ();
    let mut _21: T96_generated_5515cc7a453fbe40;
    let mut _22: T4_RefSlice;
    let mut _24: T4_RefSlice;
    let mut _25: T4_RefSlice;
    let mut _26: ();
    let mut _27: *mut u8;
    let mut _29: usize;
    _7 = f722_size_of();
    _6 = _7 <= 64usize;
    if _6 {
        _29 = _0.f1;
        _27 = _0.f0;
        _9 = T4_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _8 = f848_take(_9, _1);
        _29 = _0.f1;
        _27 = _0.f0;
        _10 = T4_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _11 = f849_put(_10, _2, _8);
        return ();
    }
    _12 = _1 == _2;
    if _12 {
        return ();
    }
    if _3 {
        _29 = _0.f1;
        _27 = _0.f0;
        _16 = T4_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _15 = f611_split_at(_16, _2);
        _13 = _15.f0;
        _14 = _15.f1;
        _29 = _14.f1;
        _27 = _14.f0;
        _19 = T4_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _29 = _13.f1;
        _27 = _13.f0;
        _18 = T4_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _20 = f851_carry_across(_18, _1, _19, 0usize);
        return ();
    }
    _29 = _0.f1;
    _27 = _0.f0;
    _22 = T4_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _21 = f611_split_at(_22, _1);
    _4 = _21.f0;
    _5 = _21.f1;
    _29 = _4.f1;
    _27 = _4.f0;
    _25 = T4_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _29 = _5.f1;
    _27 = _5.f0;
    _24 = T4_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _26 = f851_carry_across(_24, 0usize, _25, _2);
    return ();
}

/// `core::slice::checked_index_mut::string-0`
pub static S18_string_0: rt::Static<[u8; 19]> = rt::Static::new(unsafe { *b"index out of bounds" });

/// `core::slice::impl-MutSlice-a-T-3::index_mut<std::collections::btree_map::node::Node<std::string::String, u64>>`
/// `core::slice::impl-MutSlice-a-T-3::index_mut<std::collections::btree_map::node::Node<std::string::String, boy_core::anarchy::Player>>`
#[inline]
pub unsafe fn f763_index_mut(mut _0: T4_RefSlice, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    _3 = _0.f0;
    _4 = f852_element(_3, _1);
    _2 = _4;
    return _2;
}

/// `std::collections::btree_map::node::impl-Node-K-V-2::refill<std::string::String, u64, impl std::string::String::impl-Drop, impl core::ops::impl-Drop-for-T<u64>>`
#[inline(never)]
pub unsafe fn f765_refill(mut _0: *mut u8, mut _1: usize) -> usize {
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
    _3 = f640_split_child(_6, _7, _9, 32usize);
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
    _12 = f853_merge_children(_11, _4);
    _2 = _4;
    return _2;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::remove_seldom<std::string::String, u64>`
#[inline(never)]
pub unsafe fn f766_remove_seldom(mut _0: *mut u8, mut _1: usize) -> T145_generated_5515cc7a453fbe40 {
    let mut _2: T145_generated_5515cc7a453fbe40;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = f518_remove(_3, _1);
    return _2;
}

/// `std::collections::btree_map::node::impl-Node-K-V-2::pop_last<std::string::String, u64, impl std::string::String::impl-Drop, impl core::ops::impl-Drop-for-T<u64>>`
pub unsafe fn f767_pop_last(mut _0: *mut u8) -> T146_Option {
    let mut _1: T146_Option;
    let mut _2: usize;
    let mut _3: T145_generated_5515cc7a453fbe40;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: T146_Option;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T146_Option;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: T145_generated_5515cc7a453fbe40;
    let mut _15: T146_Option;
    let mut _16: bool;
    let mut _17: *mut u8;
    let mut _18: ();
    let mut _22: u32;
    _6 = _0.wrapping_add(const { rt::pick(12, 16) });
    _5 = f102_len(_6);
    _4 = _5 == 0usize;
    if _4 {
        _8 = _0;
        _7 = f805_pop_last(_8);
        return _7;
    }
    _9 = _0;
    _2 = f201_len(_9);
    _12 = _0.wrapping_add(const { rt::pick(12, 16) });
    _11 = f289_at_mut(_12, _2);
    _13 = _11;
    _10 = f767_pop_last(_13);
    _22 = rt::Enum::variant_of(&_10);
    match _22 as u32 {
        1 => {
            _14 = rt::field::<_, T145_generated_5515cc7a453fbe40>(&_10, 1, 0);
            _3 = _14;
        }
        0 => {
            _15 = T146_Option::v0();
            return _15;
        }
        _ => {
            rt::unreachable();
        }
    }
    _16 = _2 > 0usize;
    if _16 {
        _17 = _0;
        _18 = f690_mend(_17, _2);
    }
    _1 = T146_Option::v1(_3);
    return _1;
}

/// `core::option::unchecked::impl-Option-T::unwrap_unchecked<generated_5515cc7a453fbe40<std::string::String, u64>>`
#[inline]
pub unsafe fn f768_unwrap_unchecked(mut _0: T146_Option) -> T145_generated_5515cc7a453fbe40 {
    let mut _1: T145_generated_5515cc7a453fbe40;
    let mut _2: T145_generated_5515cc7a453fbe40;
    let mut _3: T140_generated_7f443bcd057b90f4;
    let mut _7: u32;
    _7 = rt::Enum::variant_of(&_0);
    match _7 as u32 {
        1 => {
            _2 = rt::field::<_, T145_generated_5515cc7a453fbe40>(&_0, 1, 0);
            _1 = _2;
        }
        0 => {
            _3 = f401_unreachable_unchecked();
            rt::unreachable();
        }
        _ => {
            rt::unreachable();
        }
    }
    return _1;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::replace<std::string::String, u64>`
#[inline]
pub unsafe fn f769_replace(mut _0: *mut u8, mut _1: usize, mut _2: T145_generated_5515cc7a453fbe40) -> T145_generated_5515cc7a453fbe40 {
    let mut _3: T145_generated_5515cc7a453fbe40;
    let mut _4: T12_String;
    let mut _5: u64;
    let mut _6: T4_RefSlice;
    let mut _7: T4_RefSlice;
    let mut _8: T96_generated_5515cc7a453fbe40;
    let mut _10: *mut u8;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: u16;
    let mut _15: u16;
    let mut _16: u16;
    let mut _17: T12_String;
    let mut _18: *mut u8;
    let mut _19: usize;
    let mut _20: *mut u8;
    let mut _21: u64;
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
    _8 = f548_slots_mut_by(_10, _11, _12, _13);
    _6 = _8.f0;
    _7 = _8.f1;
    _19 = _1;
    _27 = _6.f1;
    _25 = _6.f0;
    _27 = rt::Int::sub(_27, _19);
    _27 = rt::Int::sub(_27, 1usize);
    _31 = _25.cast::<T126_Slot>().wrapping_add(_19).cast::<u8>();
    _20 = _31;
    _18 = f405_get(_20);
    _17 = f854_replace(_18, _4);
    _23 = _1;
    _27 = _7.f1;
    _25 = _7.f0;
    _27 = rt::Int::sub(_27, _23);
    _27 = rt::Int::sub(_27, 1usize);
    _31 = _25.cast::<T181_Slot>().wrapping_add(_23).cast::<u8>();
    _24 = _31;
    _22 = f405_get(_24);
    _21 = f855_replace(_22, _5);
    _3 = T145_generated_5515cc7a453fbe40 { f0: _17, f1: _21 };
    return _3;
}

/// `core::num::bits::impl-u64-3::to_le_bytes`
#[inline]
pub unsafe fn f771_to_le_bytes(mut _0: u64) -> [u8; 8] {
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
        _5 = f858_store_u64(_6, _0);
        _4 = _5 == 1u16;
        if _4 {
            _1 = _2.cast::<[u8; 8]>().read();
        } else {
            _1 = f859_scatter(_0);
        }
    }
    return _1;
}

/// `std::collections::btree_map::shifting::lower_chunks<boy_core::anarchy::Player>`
#[inline(never)]
pub unsafe fn f772_lower_chunks(mut _0: T4_RefSlice, mut _1: usize) -> () {
    let mut _2: usize;
    let mut _3: [T178_Slot; 16];
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: T4_RefSlice;
    let mut _8: T4_RefSlice;
    let mut _9: usize;
    let mut _10: bool;
    let mut _11: [T178_Slot; 16];
    let mut _13: T4_RefSlice;
    let mut _14: usize;
    let mut _15: usize;
    let mut _16: usize;
    let mut _17: bool;
    let mut _18: T4_RefSlice;
    let mut _19: ();
    let mut _20: T4_RefSlice;
    let mut _21: ();
    let mut _22: *mut u8;
    let mut _24: usize;
    _24 = _0.f1;
    _22 = _0.f0;
    _6 = T4_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _5 = f97_len(_6);
    _2 = rt::Int::sub(_5, 1usize);
    _9 = rt::Int::add(_1, 1usize);
    _24 = _0.f1;
    _22 = _0.f0;
    _8 = T4_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _3 = f861_take(_8, _9);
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
                _13 = T4_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
                _11 = f861_take(_13, _14);
                _24 = _0.f1;
                _22 = _0.f0;
                _18 = T4_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
                _19 = f862_put(_18, _4, _11);
                _4 = rt::Int::add(_4, 16usize);
            } else {
                break 'b0;
            }
        }
    }
    _24 = _0.f1;
    _22 = _0.f0;
    _20 = T4_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _21 = f862_put(_20, _1, _3);
    return ();
}

/// `std::collections::btree_map::shifting::lower<std::string::String, boy_core::anarchy::Player>`
#[inline(always)]
pub unsafe fn f773_lower(mut _0: T4_RefSlice, mut _1: T4_RefSlice, mut _2: usize, mut _3: usize, mut _4: usize) -> () {
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: bool;
    let mut _12: T4_RefSlice;
    let mut _13: usize;
    let mut _14: ();
    let mut _16: T4_RefSlice;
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
                _12 = T4_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
                _14 = f750_carry(_12, _7, _13, false);
                _17 = _5;
                _21 = _1.f1;
                _19 = _1.f0;
                _16 = T4_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
                _18 = f774_carry(_16, _7, _17, false);
                _5 = rt::Int::add(_5, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    return ();
}

/// `std::collections::btree_map::shifting::carry<boy_core::anarchy::Player>`
#[inline(always)]
pub unsafe fn f774_carry(mut _0: T4_RefSlice, mut _1: usize, mut _2: usize, mut _3: bool) -> () {
    let mut _4: T4_RefSlice;
    let mut _5: T4_RefSlice;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: [T178_Slot; 1];
    let mut _9: T4_RefSlice;
    let mut _10: T4_RefSlice;
    let mut _11: ();
    let mut _12: bool;
    let mut _13: T4_RefSlice;
    let mut _14: T4_RefSlice;
    let mut _15: T96_generated_5515cc7a453fbe40;
    let mut _16: T4_RefSlice;
    let mut _18: T4_RefSlice;
    let mut _19: T4_RefSlice;
    let mut _20: ();
    let mut _21: T96_generated_5515cc7a453fbe40;
    let mut _22: T4_RefSlice;
    let mut _24: T4_RefSlice;
    let mut _25: T4_RefSlice;
    let mut _26: ();
    let mut _27: *mut u8;
    let mut _29: usize;
    _7 = f711_size_of();
    _6 = _7 <= 64usize;
    if _6 {
        _29 = _0.f1;
        _27 = _0.f0;
        _9 = T4_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _8 = f863_take(_9, _1);
        _29 = _0.f1;
        _27 = _0.f0;
        _10 = T4_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _11 = f864_put(_10, _2, _8);
        return ();
    }
    _12 = _1 == _2;
    if _12 {
        return ();
    }
    if _3 {
        _29 = _0.f1;
        _27 = _0.f0;
        _16 = T4_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _15 = f556_split_at(_16, _2);
        _13 = _15.f0;
        _14 = _15.f1;
        _29 = _14.f1;
        _27 = _14.f0;
        _19 = T4_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _29 = _13.f1;
        _27 = _13.f0;
        _18 = T4_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _20 = f866_carry_across(_18, _1, _19, 0usize);
        return ();
    }
    _29 = _0.f1;
    _27 = _0.f0;
    _22 = T4_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _21 = f556_split_at(_22, _1);
    _4 = _21.f0;
    _5 = _21.f1;
    _29 = _4.f1;
    _27 = _4.f0;
    _25 = T4_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _29 = _5.f1;
    _27 = _5.f0;
    _24 = T4_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _26 = f866_carry_across(_24, 0usize, _25, _2);
    return ();
}

/// `std::collections::btree_map::node::impl-Node-K-V-2::refill<std::string::String, boy_core::anarchy::Player, impl std::string::String::impl-Drop, impl boy_core::anarchy::Player::impl-Drop>`
#[inline(never)]
pub unsafe fn f777_refill(mut _0: *mut u8, mut _1: usize) -> usize {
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
    _3 = f630_split_child(_6, _7, _9, 32usize);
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
    _12 = f868_merge_children(_11, _4);
    _2 = _4;
    return _2;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::remove_seldom<std::string::String, boy_core::anarchy::Player>`
#[inline(never)]
pub unsafe fn f778_remove_seldom(mut _0: *mut u8, mut _1: usize) -> T60_generated_5515cc7a453fbe40 {
    let mut _2: T60_generated_5515cc7a453fbe40;
    let mut _3: *mut u8;
    _3 = _0;
    _2 = f530_remove(_3, _1);
    return _2;
}

/// `std::collections::btree_map::node::impl-Node-K-V-2::pop_last<std::string::String, boy_core::anarchy::Player, impl std::string::String::impl-Drop, impl boy_core::anarchy::Player::impl-Drop>`
pub unsafe fn f779_pop_last(mut _0: *mut u8) -> T148_Option {
    let mut _1: T148_Option;
    let mut _2: usize;
    let mut _3: T60_generated_5515cc7a453fbe40;
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: *mut u8;
    let mut _7: T148_Option;
    let mut _8: *mut u8;
    let mut _9: *mut u8;
    let mut _10: T148_Option;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: *mut u8;
    let mut _14: T60_generated_5515cc7a453fbe40;
    let mut _15: T148_Option;
    let mut _16: bool;
    let mut _17: *mut u8;
    let mut _18: ();
    let mut _22: u32;
    _6 = _0.wrapping_add(const { rt::pick(12, 16) });
    _5 = f102_len(_6);
    _4 = _5 == 0usize;
    if _4 {
        _8 = _0;
        _7 = f795_pop_last(_8);
        return _7;
    }
    _9 = _0;
    _2 = f201_len(_9);
    _12 = _0.wrapping_add(const { rt::pick(12, 16) });
    _11 = f289_at_mut(_12, _2);
    _13 = _11;
    _10 = f779_pop_last(_13);
    _22 = rt::Enum::variant_of(&_10);
    match _22 as u32 {
        1 => {
            _14 = rt::field::<_, T60_generated_5515cc7a453fbe40>(&_10, 1, 0);
            _3 = _14;
        }
        0 => {
            _15 = T148_Option::v0();
            return _15;
        }
        _ => {
            rt::unreachable();
        }
    }
    _16 = _2 > 0usize;
    if _16 {
        _17 = _0;
        _18 = f702_mend(_17, _2);
    }
    _1 = T148_Option::v1(_3);
    return _1;
}

/// `core::option::unchecked::impl-Option-T::unwrap_unchecked<generated_5515cc7a453fbe40<std::string::String, boy_core::anarchy::Player>>`
#[inline]
pub unsafe fn f780_unwrap_unchecked(mut _0: T148_Option) -> T60_generated_5515cc7a453fbe40 {
    let mut _1: T60_generated_5515cc7a453fbe40;
    let mut _2: T60_generated_5515cc7a453fbe40;
    let mut _3: T140_generated_7f443bcd057b90f4;
    let mut _7: u32;
    _7 = rt::Enum::variant_of(&_0);
    match _7 as u32 {
        1 => {
            _2 = rt::field::<_, T60_generated_5515cc7a453fbe40>(&_0, 1, 0);
            _1 = _2;
        }
        0 => {
            _3 = f401_unreachable_unchecked();
            rt::unreachable();
        }
        _ => {
            rt::unreachable();
        }
    }
    return _1;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::replace<std::string::String, boy_core::anarchy::Player>`
#[inline]
pub unsafe fn f781_replace(mut _0: *mut u8, mut _1: usize, mut _2: T60_generated_5515cc7a453fbe40) -> T60_generated_5515cc7a453fbe40 {
    let mut _3: T60_generated_5515cc7a453fbe40;
    let mut _4: T12_String;
    let mut _5: T61_Player;
    let mut _6: T4_RefSlice;
    let mut _7: T4_RefSlice;
    let mut _8: T96_generated_5515cc7a453fbe40;
    let mut _10: *mut u8;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: u16;
    let mut _15: u16;
    let mut _16: u16;
    let mut _17: T12_String;
    let mut _18: *mut u8;
    let mut _19: usize;
    let mut _20: *mut u8;
    let mut _21: T61_Player;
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
    _8 = f534_slots_mut_by(_10, _11, _12, _13);
    _6 = _8.f0;
    _7 = _8.f1;
    _19 = _1;
    _27 = _6.f1;
    _25 = _6.f0;
    _27 = rt::Int::sub(_27, _19);
    _27 = rt::Int::sub(_27, 1usize);
    _31 = _25.cast::<T126_Slot>().wrapping_add(_19).cast::<u8>();
    _20 = _31;
    _18 = f405_get(_20);
    _17 = f854_replace(_18, _4);
    _23 = _1;
    _27 = _7.f1;
    _25 = _7.f0;
    _27 = rt::Int::sub(_27, _23);
    _27 = rt::Int::sub(_27, 1usize);
    _31 = _25.cast::<T178_Slot>().wrapping_add(_23).cast::<u8>();
    _24 = _31;
    _22 = f405_get(_24);
    _21 = f440_replace(_22, _5);
    _3 = T60_generated_5515cc7a453fbe40 { f0: _17, f1: _21 };
    return _3;
}

/// `std::collections::ord_key::impl-Sought-K-for-Key-K-O::against<std::string::String, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<std::string::String, impl std::string::impl-Ord-for-String>>`
#[inline(always)]
pub unsafe fn f783_against(mut _0: T90_Box, mut _1: *mut u8) -> T205_Ordering {
    let mut _2: T205_Ordering;
    let mut _3: T10_Global;
    let mut _4: *mut u8;
    _3 = _0.f1;
    _4 = _0.f0;
    _2 = f871_compare(_3, _4, _1);
    return _2;
}

/// `std::collections::btree_map::search::is_like_number<std::string::String>`
#[inline(always)]
pub unsafe fn f784_is_like_number() -> bool {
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
            _4 = f602_size_of();
            _1 = _4 <= 8usize;
            if _1 {
            } else {
                break 'b1;
            }
            _5 = f602_size_of();
            _6 = f872_align_of();
            _2 = _5 == _6;
            if _2 {
            } else {
                break 'b1;
            }
            _7 = f873_has_pointer();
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

/// `std::collections::btree_map::search::narrow<std::string::String, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<std::string::String, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<std::string::String, impl std::string::impl-Ord-for-String>>>`
#[inline(always)]
pub unsafe fn f785_narrow(mut _0: T4_RefSlice, mut _1: T90_Box) -> T165_Result {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: T95_generated_5515cc7a453fbe40;
    let mut _6: usize;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: T4_RefSlice;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: usize;
    let mut _15: usize;
    let mut _16: T4_RefSlice;
    let mut _17: usize;
    let mut _18: T4_RefSlice;
    let mut _19: bool;
    let mut _20: T165_Result;
    let mut _21: bool;
    let mut _22: usize;
    let mut _23: T4_RefSlice;
    let mut _24: usize;
    let mut _25: usize;
    let mut _26: usize;
    let mut _27: usize;
    let mut _28: usize;
    let mut _29: T205_Ordering;
    let mut _30: T4_RefSlice;
    let mut _31: T165_Result;
    let mut _32: T165_Result;
    let mut _33: T165_Result;
    let mut _34: usize;
    let mut _35: *mut u8;
    let mut _37: usize;
    let mut _38: u32;
    _6 = f97_len(_0);
    _5 = T95_generated_5515cc7a453fbe40 { f0: 0usize, f1: _6 };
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
            _11 = T4_RefSlice { f0: rt::non_null_field(_35), f1: _37 };
            _13 = rt::Int::add(_4, 3usize);
            _12 = rt::Int::div(_13, 4usize);
            _10 = f874_quarter(_11, 0usize, _12, _1);
            _14 = rt::Int::sub(_4, 16usize);
            _9 = f394_min(_10, _14);
            _3 = _9;
            _37 = _0.f1;
            _35 = _0.f0;
            _16 = T4_RefSlice { f0: rt::non_null_field(_35), f1: _37 };
            _15 = f874_quarter(_16, _3, 4usize, _1);
            _3 = _15;
            _37 = _0.f1;
            _35 = _0.f0;
            _18 = T4_RefSlice { f0: rt::non_null_field(_35), f1: _37 };
            _17 = f874_quarter(_18, _3, 1usize, _1);
            _3 = _17;
            break 'b0;
        }
        _19 = _4 == 0usize;
        if _19 {
            _20 = T165_Result::v1(0usize);
            return _20;
        } else {
            'b2: {
                'l3: loop {
                    _21 = _4 > 1usize;
                    if _21 {
                        _37 = _0.f1;
                        _35 = _0.f0;
                        _23 = T4_RefSlice { f0: rt::non_null_field(_35), f1: _37 };
                        _24 = _3;
                        _26 = _3;
                        _27 = rt::Int::div(_4, 2usize);
                        _25 = rt::Int::add(_26, _27);
                        _22 = f875_pick(_23, _24, _25, _1);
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
    _30 = T4_RefSlice { f0: rt::non_null_field(_35), f1: _37 };
    _29 = f705_probe(_30, _3, _1);
    _38 = rt::Enum::variant_of(&_29);
    match _38 as u32 {
        0 => {
            _31 = T165_Result::v1(_3);
            return _31;
        }
        1 => {
            _32 = T165_Result::v0(_3);
            return _32;
        }
        2 => {
            _34 = rt::Int::add(_3, 1usize);
            _33 = T165_Result::v1(_34);
            return _33;
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `std::collections::btree_map::search::is_like_text<std::string::String>`
#[inline(always)]
pub unsafe fn f786_is_like_text() -> bool {
    let mut _0: bool;
    let mut _1: bool;
    let mut _2: bool;
    let mut _3: bool;
    let mut _4: usize;
    let mut _5: usize;
    'b0: {
        'b1: {
            _4 = f602_size_of();
            _1 = 8usize < _4;
            if _1 {
            } else {
                break 'b1;
            }
            _5 = f602_size_of();
            _2 = _5 <= 24usize;
            if _2 {
            } else {
                break 'b1;
            }
            _3 = f873_has_pointer();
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

/// `std::collections::btree_map::search::is_spread<std::string::String>`
#[inline(always)]
pub unsafe fn f787_is_spread(mut _0: usize) -> bool {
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
                    _5 = f602_size_of();
                    _3 = _5 > 8usize;
                    if _3 {
                    } else {
                        break 'b3;
                    }
                    break 'b2;
                }
                _4 = f873_has_pointer();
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

/// `std::collections::btree_map::search::scan<std::string::String, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<std::string::String, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<std::string::String, impl std::string::impl-Ord-for-String>>>`
#[inline(always)]
pub unsafe fn f788_scan(mut _0: T4_RefSlice, mut _1: T90_Box) -> T165_Result {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: T95_generated_5515cc7a453fbe40;
    let mut _8: T215_Result;
    let mut _9: T4_RefSlice;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: T165_Result;
    let mut _13: T95_generated_5515cc7a453fbe40;
    let mut _14: T95_generated_5515cc7a453fbe40;
    let mut _15: T215_Result;
    let mut _16: T4_RefSlice;
    let mut _17: usize;
    let mut _18: T165_Result;
    let mut _19: T95_generated_5515cc7a453fbe40;
    let mut _20: *mut u8;
    let mut _21: T4_RefSlice;
    let mut _22: T215_Result;
    let mut _23: usize;
    let mut _24: T165_Result;
    let mut _25: usize;
    let mut _26: T165_Result;
    let mut _27: *mut u8;
    let mut _29: usize;
    let mut _30: u32;
    _29 = _0.f1;
    _27 = _0.f0;
    _9 = T4_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _10 = f97_len(_0);
    _8 = f791_stride(_9, 0usize, _10, 15usize, _1);
    _30 = rt::Enum::variant_of(&_8);
    match _30 as u32 {
        0 => {
            _11 = rt::field::<_, usize>(&_8, 0, const { rt::pick(4, 8) });
            _12 = T165_Result::v0(_11);
            return _12;
        }
        1 => {
            _13 = rt::field::<_, T95_generated_5515cc7a453fbe40>(&_8, 1, const { rt::pick(4, 8) });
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
    _16 = T4_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _15 = f791_stride(_16, _3, _4, 3usize, _1);
    _30 = rt::Enum::variant_of(&_15);
    match _30 as u32 {
        0 => {
            _17 = rt::field::<_, usize>(&_15, 0, const { rt::pick(4, 8) });
            _18 = T165_Result::v0(_17);
            return _18;
        }
        1 => {
            _19 = rt::field::<_, T95_generated_5515cc7a453fbe40>(&_15, 1, const { rt::pick(4, 8) });
            _14 = _19;
        }
        _ => {
            rt::unreachable();
        }
    }
    _5 = _14.f0;
    _6 = _14.f1;
    {
        let mut storage = core::mem::MaybeUninit::<T215_Result>::uninit();
        _20 = (&raw mut storage).cast::<u8>();
        _29 = _0.f1;
        _27 = _0.f0;
        _21 = T4_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _22 = f791_stride(_21, _5, _6, 0usize, _1);
        _20.cast::<T215_Result>().write(_22);
        _30 = <T215_Result as rt::Enum>::variant(_20, true);
        match _30 as u32 {
            0 => {
                _23 = _20.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                _24 = T165_Result::v0(_23);
                return _24;
            }
            1 => {
                _25 = _20.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                _26 = T165_Result::v1(_25);
                return _26;
            }
            _ => {
                rt::unreachable();
            }
        }
    }
    rt::unreachable()
}

/// `std::collections::btree_map::search::is_plain<std::string::String>`
#[inline(always)]
pub unsafe fn f789_is_plain() -> bool {
    let mut _0: bool;
    let mut _1: bool;
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: bool;
    'b0: {
        'b1: {
            _3 = f602_size_of();
            _1 = _3 <= 24usize;
            if _1 {
            } else {
                break 'b1;
            }
            _4 = f873_has_pointer();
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

/// `core::cmp::impl-Ordering::is_lt`
#[inline]
pub unsafe fn f790_is_lt(mut _0: T205_Ordering) -> bool {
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

/// `std::collections::btree_map::search::stride<std::string::String, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<std::string::String, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<std::string::String, impl std::string::impl-Ord-for-String>>>`
#[inline(always)]
pub unsafe fn f791_stride(mut _0: T4_RefSlice, mut _1: usize, mut _2: usize, mut _3: usize, mut _4: T90_Box) -> T215_Result {
    let mut _5: T215_Result;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: T205_Ordering;
    let mut _10: T4_RefSlice;
    let mut _11: bool;
    let mut _12: bool;
    let mut _13: bool;
    let mut _14: T215_Result;
    let mut _15: T215_Result;
    let mut _16: T95_generated_5515cc7a453fbe40;
    let mut _17: T95_generated_5515cc7a453fbe40;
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
                _10 = T4_RefSlice { f0: rt::non_null_field(_18), f1: _20 };
                _9 = f705_probe(_10, _8, _4);
                _12 = f876_is_gt(_9);
                _11 = !_12;
                if _11 {
                    _13 = f877_is_eq(_9);
                    if _13 {
                        _14 = T215_Result::v0(_8);
                        return _14;
                    }
                    _16 = T95_generated_5515cc7a453fbe40 { f0: _1, f1: _8 };
                    _15 = T215_Result::v1(_16);
                    return _15;
                }
                _1 = rt::Int::add(_8, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    _17 = T95_generated_5515cc7a453fbe40 { f0: _1, f1: _2 };
    _5 = T215_Result::v1(_17);
    return _5;
}

/// `std::collections::btree_map::search::halve<std::string::String, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<std::string::String, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<std::string::String, impl std::string::impl-Ord-for-String>>>`
#[inline(always)]
pub unsafe fn f792_halve(mut _0: T4_RefSlice, mut _1: T90_Box) -> T165_Result {
    let mut _2: T165_Result;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: T95_generated_5515cc7a453fbe40;
    let mut _6: usize;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: T205_Ordering;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: T4_RefSlice;
    let mut _15: usize;
    let mut _16: bool;
    let mut _17: T165_Result;
    let mut _18: usize;
    let mut _19: bool;
    let mut _20: *mut u8;
    let mut _22: usize;
    _6 = f97_len(_0);
    _5 = T95_generated_5515cc7a453fbe40 { f0: 0usize, f1: _6 };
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
                _14 = T4_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                _15 = rt::Int::sub(_8, 1usize);
                _9 = f705_probe(_14, _15, _1);
                _16 = f877_is_eq(_9);
                if _16 {
                    _18 = rt::Int::sub(_8, 1usize);
                    _17 = T165_Result::v0(_18);
                    return _17;
                }
                _19 = f876_is_gt(_9);
                if _19 {
                    _3 = _8;
                }
                _4 = rt::Int::div(_4, 2usize);
            } else {
                break 'b0;
            }
        }
    }
    _2 = T165_Result::v1(_3);
    return _2;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::split_off<std::string::String, boy_core::anarchy::Player>`
pub unsafe fn f793_split_off(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> T29_Row {
    let mut _3: T29_Row;
    let mut _4: *mut u8;
    let mut _5: T29_Row;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: ();
    {
        let mut storage = core::mem::MaybeUninit::<T29_Row>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _5 = f878_with_capacity(_2);
        _4.cast::<T29_Row>().write(_5);
        _8 = _4;
        _7 = _0;
        _9 = f879_move_tail(_7, _1, _8);
        _3 = _4.cast::<T29_Row>().read();
    }
    return _3;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::pop_last<std::string::String, boy_core::anarchy::Player>`
#[inline]
pub unsafe fn f795_pop_last(mut _0: *mut u8) -> T148_Option {
    let mut _1: T148_Option;
    let mut _2: usize;
    let mut _3: T4_RefSlice;
    let mut _4: T4_RefSlice;
    let mut _5: bool;
    let mut _6: u16;
    let mut _7: T148_Option;
    let mut _8: u16;
    let mut _9: u16;
    let mut _10: u16;
    let mut _11: T96_generated_5515cc7a453fbe40;
    let mut _13: *mut u8;
    let mut _14: usize;
    let mut _15: usize;
    let mut _16: usize;
    let mut _17: u16;
    let mut _18: u16;
    let mut _19: u16;
    let mut _20: T60_generated_5515cc7a453fbe40;
    let mut _21: T12_String;
    let mut _22: usize;
    let mut _23: *mut u8;
    let mut _24: T61_Player;
    let mut _25: usize;
    let mut _26: *mut u8;
    let mut _27: *mut u8;
    let mut _29: usize;
    let mut _33: *mut u8;
    _6 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
    _5 = _6 == 0u16;
    if _5 {
        _7 = T148_Option::v0();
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
    _11 = f534_slots_mut_by(_13, _14, _15, _16);
    _3 = _11.f0;
    _4 = _11.f1;
    _22 = _2;
    _29 = _3.f1;
    _27 = _3.f0;
    _29 = rt::Int::sub(_29, _22);
    _29 = rt::Int::sub(_29, 1usize);
    _33 = _27.cast::<T126_Slot>().wrapping_add(_22).cast::<u8>();
    _23 = _33;
    _21 = f233_take(_23);
    _25 = _2;
    _29 = _4.f1;
    _27 = _4.f0;
    _29 = rt::Int::sub(_29, _25);
    _29 = rt::Int::sub(_29, 1usize);
    _33 = _27.cast::<T178_Slot>().wrapping_add(_25).cast::<u8>();
    _26 = _33;
    _24 = f564_take(_26);
    _20 = T60_generated_5515cc7a453fbe40 { f0: _21, f1: _24 };
    _1 = T148_Option::v1(_20);
    return _1;
}

/// `core::mem::size_of<generated_5515cc7a453fbe40<std::string::String, boy_core::anarchy::Player>>`
#[inline]
pub unsafe fn f797_size_of() -> usize {
    let mut _0: usize;
    _0 = size_of::<T60_generated_5515cc7a453fbe40>();
    return _0;
}

/// `std::collections::btree_map::block::impl-Block-K-V::try_new<std::string::String, boy_core::anarchy::Player>`
#[inline]
pub unsafe fn f798_try_new(mut _0: usize) -> T202_generated_5515cc7a453fbe40 {
    let mut _1: T202_generated_5515cc7a453fbe40;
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
    let mut _12: T202_generated_5515cc7a453fbe40;
    let mut _13: T30_Block;
    let mut _14: usize;
    let mut _15: usize;
    let mut _16: usize;
    let mut _17: usize;
    let mut _18: usize;
    let mut _19: usize;
    let mut _20: bool;
    let mut _21: usize;
    let mut _22: *mut u8;
    let mut _23: T202_generated_5515cc7a453fbe40;
    let mut _24: T30_Block;
    let mut _25: T30_Block;
    _5 = size_of::<T126_Slot>();
    _6 = size_of::<T178_Slot>();
    _9 = size_of::<T12_String>();
    _10 = size_of::<T61_Player>();
    _11 = align_of::<T61_Player>();
    _8 = f745_is_possible(_0, _9, _10, _11);
    _7 = !_8;
    if _7 {
        _13 = f331_empty();
        _12 = T202_generated_5515cc7a453fbe40 { f0: _13, f1: false };
        return _12;
    }
    _14 = size_of::<T12_String>();
    _15 = size_of::<T61_Player>();
    _16 = align_of::<T61_Player>();
    _2 = f526_block_size(_0, _14, _15, _16);
    _18 = align_of::<T12_String>();
    _19 = align_of::<T61_Player>();
    _17 = f384_alignment(_18, _19);
    _3 = f746_try_allocate_bytes(_2, _17);
    _22 = _3;
    _21 = _22.addr();
    _20 = _21 == 0usize;
    if _20 {
        _24 = f331_empty();
        _23 = T202_generated_5515cc7a453fbe40 { f0: _24, f1: false };
        return _23;
    }
    _4 = _3;
    _25 = T30_Block { f0: rt::non_null_field(_4) };
    _1 = T202_generated_5515cc7a453fbe40 { f0: _25, f1: true };
    return _1;
}

/// `std::collections::btree_map::room::relocate<std::string::String, boy_core::anarchy::Player>`
#[inline(always)]
pub unsafe fn f799_relocate(mut _0: *mut u8, mut _1: usize, mut _2: usize, mut _3: usize, mut _4: usize, mut _5: usize) -> bool {
    let mut _6: bool;
    let mut _7: *mut u8;
    let mut _8: bool;
    let mut _9: *mut u8;
    let mut _10: bool;
    let mut _11: *mut u8;
    let mut _12: ();
    let mut _13: bool;
    let mut _14: usize;
    let mut _15: T202_generated_5515cc7a453fbe40;
    let mut _16: T30_Block;
    let mut _17: bool;
    let mut _18: *mut u8;
    let mut _19: T30_Block;
    let mut _20: T30_Block;
    let mut _21: *mut u8;
    let mut _22: ();
    let mut _23: bool;
    let mut _24: T4_RefSlice;
    let mut _25: T4_RefSlice;
    let mut _26: T4_RefSlice;
    let mut _27: T4_RefSlice;
    let mut _28: T96_generated_5515cc7a453fbe40;
    let mut _29: *mut u8;
    let mut _30: T96_generated_5515cc7a453fbe40;
    let mut _31: *mut u8;
    let mut _33: T4_RefSlice;
    let mut _34: T4_RefSlice;
    let mut _35: ();
    let mut _37: T4_RefSlice;
    let mut _38: T4_RefSlice;
    let mut _39: ();
    let mut _40: ();
    let mut _41: T30_Block;
    let mut _42: *mut u8;
    let mut _44: usize;
    let mut _46: ();
    {
        let mut storage = core::mem::MaybeUninit::<T30_Block>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T30_Block>::uninit();
            _9 = (&raw mut storage).cast::<u8>();
            _10 = _4 == _2;
            if _10 {
                _11 = _0;
                _12 = f884_slide(_11, _1, _3, _2, _5);
                return true;
            }
            _14 = 65535u16 as usize;
            _13 = _4 > _14;
            if _13 {
                return false;
            }
            _15 = f798_try_new(_4);
            _16 = _15.f0;
            _7.cast::<T30_Block>().write(_16);
            _8 = _15.f1;
            _17 = !_8;
            if _17 {
                _42 = _7;
                _46 = f88_drop(_42);
                return false;
            }
            _18 = _0;
            _19 = _7.cast::<T30_Block>().read();
            _20 = f332_replace(_18, _19);
            _9.cast::<T30_Block>().write(_20);
            _21 = _0;
            _22 = f294_move_start(_21, 0usize, _3);
            _23 = _5 > 0usize;
            if _23 {
                _29 = _9;
                _28 = f570_slots_mut(_29, _1, _2);
                _24 = _28.f0;
                _25 = _28.f1;
                _31 = _0;
                _30 = f570_slots_mut(_31, _3, _4);
                _26 = _30.f0;
                _27 = _30.f1;
                _44 = _26.f1;
                _42 = _26.f0;
                _34 = T4_RefSlice { f0: rt::non_null_field(_42), f1: _44 };
                _44 = _24.f1;
                _42 = _24.f0;
                _33 = T4_RefSlice { f0: rt::non_null_field(_42), f1: _44 };
                _35 = f748_transfer(_33, 0usize, _34, 0usize, _5);
                _44 = _27.f1;
                _42 = _27.f0;
                _38 = T4_RefSlice { f0: rt::non_null_field(_42), f1: _44 };
                _44 = _25.f1;
                _42 = _25.f0;
                _37 = T4_RefSlice { f0: rt::non_null_field(_42), f1: _44 };
                _39 = f885_transfer(_37, 0usize, _38, 0usize, _5);
            }
            _41 = _9.cast::<T30_Block>().read();
            _40 = f572_free(_41, _1, _2);
            _6 = true;
        }
    }
    return _6;
}

/// `std::collections::btree_map::room::is_heavy<std::string::String, boy_core::anarchy::Player>`
#[inline(always)]
pub unsafe fn f800_is_heavy() -> bool {
    let mut _0: bool;
    let mut _1: usize;
    _1 = f797_size_of();
    _0 = _1 > 128usize;
    return _0;
}

/// `std::collections::btree_map::shifting::raise_chunks<boy_core::anarchy::Player>`
#[inline(never)]
pub unsafe fn f801_raise_chunks(mut _0: T4_RefSlice, mut _1: usize) -> () {
    let mut _2: usize;
    let mut _3: [T178_Slot; 16];
    let mut _4: T4_RefSlice;
    let mut _5: T4_RefSlice;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: [T178_Slot; 16];
    let mut _10: T4_RefSlice;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: bool;
    let mut _15: T4_RefSlice;
    let mut _16: ();
    let mut _18: T4_RefSlice;
    let mut _19: usize;
    let mut _20: [T178_Slot; 16];
    let mut _21: ();
    let mut _22: *mut u8;
    let mut _24: usize;
    _24 = _0.f1;
    _22 = _0.f0;
    _4 = T4_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _2 = f97_len(_4);
    _24 = _0.f1;
    _22 = _0.f0;
    _5 = T4_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _3 = f861_take(_5, _1);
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
                _10 = T4_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
                _8 = f861_take(_10, _11);
                _24 = _0.f1;
                _22 = _0.f0;
                _15 = T4_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
                _16 = f862_put(_15, _2, _8);
            } else {
                break 'b0;
            }
        }
    }
    _19 = rt::Int::add(_1, 1usize);
    _20 = _3;
    _24 = _0.f1;
    _22 = _0.f0;
    _18 = T4_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _21 = f862_put(_18, _19, _20);
    return ();
}

/// `std::collections::btree_map::by_key::find_mut<std::string::String, u64, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<std::string::String, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<std::string::String, impl std::string::impl-Ord-for-String>>>`
#[inline(always)]
pub unsafe fn f802_find_mut(mut _0: *mut u8, mut _1: T33_Trend, mut _2: usize, mut _3: T90_Box) -> T166_generated_6fd323230fcf4bdc {
    let mut _5: *mut u8;
    let mut _6: T99_Duration;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _11: T165_Result;
    let mut _12: *mut u8;
    let mut _13: usize;
    let mut _14: T166_generated_6fd323230fcf4bdc;
    let mut _15: *mut u8;
    let mut _16: T165_Result;
    let mut _17: T73_Position;
    let mut _18: T99_Duration;
    let mut _19: usize;
    let mut _20: usize;
    let mut _21: T166_generated_6fd323230fcf4bdc;
    let mut _22: *mut u8;
    let mut _23: T165_Result;
    let mut _24: T73_Position;
    let mut _25: *mut u8;
    let mut _26: *mut u8;
    let mut _27: T99_Duration;
    let mut _31: u32;
    _5 = _0;
    _6 = f350_root();
    'b0: {
        'l1: loop {
            _10 = _5.wrapping_add(const { rt::pick(12, 16) });
            _9 = f102_len(_10);
            _7 = _9 == 0usize;
            _12 = _5;
            _11 = f886_search_along(_12, _1, _2, _3);
            _31 = rt::Enum::variant_of(&_11);
            match _31 as u32 {
                0 => {
                    _13 = rt::field::<_, usize>(&_11, 0, const { rt::pick(4, 8) });
                    _15 = _5;
                    _16 = T165_Result::v0(_13);
                    _18 = _6;
                    _19 = rt::Int::add(_13, 1usize);
                    _17 = f458_after(_18, _19);
                    _14 = T166_generated_6fd323230fcf4bdc { f0: rt::non_null_field(_15), f1: _16, f2: _17, f3: _7 };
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
                _23 = T165_Result::v1(_8);
                _24 = f458_after(_6, _8);
                _21 = T166_generated_6fd323230fcf4bdc { f0: rt::non_null_field(_22), f1: _23, f2: _24, f3: true };
                return _21;
            }
            _26 = _5.wrapping_add(const { rt::pick(12, 16) });
            _25 = f289_at_mut(_26, _8);
            _5 = _25;
            _27 = f357_to_child(_6, _8);
            _6 = _27;
        }
    }
    rt::unreachable()
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::split_off<std::string::String, u64>`
pub unsafe fn f803_split_off(mut _0: *mut u8, mut _1: usize, mut _2: usize) -> T29_Row {
    let mut _3: T29_Row;
    let mut _4: *mut u8;
    let mut _5: T29_Row;
    let mut _7: *mut u8;
    let mut _8: *mut u8;
    let mut _9: ();
    {
        let mut storage = core::mem::MaybeUninit::<T29_Row>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        _5 = f887_with_capacity(_2);
        _4.cast::<T29_Row>().write(_5);
        _8 = _4;
        _7 = _0;
        _9 = f888_move_tail(_7, _1, _8);
        _3 = _4.cast::<T29_Row>().read();
    }
    return _3;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::pop_last<std::string::String, u64>`
#[inline]
pub unsafe fn f805_pop_last(mut _0: *mut u8) -> T146_Option {
    let mut _1: T146_Option;
    let mut _2: usize;
    let mut _3: T4_RefSlice;
    let mut _4: T4_RefSlice;
    let mut _5: bool;
    let mut _6: u16;
    let mut _7: T146_Option;
    let mut _8: u16;
    let mut _9: u16;
    let mut _10: u16;
    let mut _11: T96_generated_5515cc7a453fbe40;
    let mut _13: *mut u8;
    let mut _14: usize;
    let mut _15: usize;
    let mut _16: usize;
    let mut _17: u16;
    let mut _18: u16;
    let mut _19: u16;
    let mut _20: T145_generated_5515cc7a453fbe40;
    let mut _21: T12_String;
    let mut _22: usize;
    let mut _23: *mut u8;
    let mut _24: u64;
    let mut _25: usize;
    let mut _26: *mut u8;
    let mut _27: *mut u8;
    let mut _29: usize;
    let mut _33: *mut u8;
    _6 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
    _5 = _6 == 0u16;
    if _5 {
        _7 = T146_Option::v0();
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
    _11 = f548_slots_mut_by(_13, _14, _15, _16);
    _3 = _11.f0;
    _4 = _11.f1;
    _22 = _2;
    _29 = _3.f1;
    _27 = _3.f0;
    _29 = rt::Int::sub(_29, _22);
    _29 = rt::Int::sub(_29, 1usize);
    _33 = _27.cast::<T126_Slot>().wrapping_add(_22).cast::<u8>();
    _23 = _33;
    _21 = f233_take(_23);
    _25 = _2;
    _29 = _4.f1;
    _27 = _4.f0;
    _29 = rt::Int::sub(_29, _25);
    _29 = rt::Int::sub(_29, 1usize);
    _33 = _27.cast::<T181_Slot>().wrapping_add(_25).cast::<u8>();
    _26 = _33;
    _24 = f576_take(_26);
    _20 = T145_generated_5515cc7a453fbe40 { f0: _21, f1: _24 };
    _1 = T146_Option::v1(_20);
    return _1;
}

/// `core::mem::size_of<generated_5515cc7a453fbe40<std::string::String, u64>>`
#[inline]
pub unsafe fn f807_size_of() -> usize {
    let mut _0: usize;
    _0 = size_of::<T145_generated_5515cc7a453fbe40>();
    return _0;
}

/// `std::collections::btree_map::block::impl-Block-K-V::try_new<std::string::String, u64>`
#[inline]
pub unsafe fn f808_try_new(mut _0: usize) -> T202_generated_5515cc7a453fbe40 {
    let mut _1: T202_generated_5515cc7a453fbe40;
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
    let mut _12: T202_generated_5515cc7a453fbe40;
    let mut _13: T30_Block;
    let mut _14: usize;
    let mut _15: usize;
    let mut _16: usize;
    let mut _17: usize;
    let mut _18: usize;
    let mut _19: usize;
    let mut _20: bool;
    let mut _21: usize;
    let mut _22: *mut u8;
    let mut _23: T202_generated_5515cc7a453fbe40;
    let mut _24: T30_Block;
    let mut _25: T30_Block;
    _5 = size_of::<T126_Slot>();
    _6 = size_of::<T181_Slot>();
    _9 = size_of::<T12_String>();
    _10 = size_of::<u64>();
    _11 = align_of::<u64>();
    _8 = f745_is_possible(_0, _9, _10, _11);
    _7 = !_8;
    if _7 {
        _13 = f331_empty();
        _12 = T202_generated_5515cc7a453fbe40 { f0: _13, f1: false };
        return _12;
    }
    _14 = size_of::<T12_String>();
    _15 = size_of::<u64>();
    _16 = align_of::<u64>();
    _2 = f526_block_size(_0, _14, _15, _16);
    _18 = align_of::<T12_String>();
    _19 = align_of::<u64>();
    _17 = f384_alignment(_18, _19);
    _3 = f746_try_allocate_bytes(_2, _17);
    _22 = _3;
    _21 = _22.addr();
    _20 = _21 == 0usize;
    if _20 {
        _24 = f331_empty();
        _23 = T202_generated_5515cc7a453fbe40 { f0: _24, f1: false };
        return _23;
    }
    _4 = _3;
    _25 = T30_Block { f0: rt::non_null_field(_4) };
    _1 = T202_generated_5515cc7a453fbe40 { f0: _25, f1: true };
    return _1;
}

/// `std::collections::btree_map::room::relocate<std::string::String, u64>`
#[inline(always)]
pub unsafe fn f809_relocate(mut _0: *mut u8, mut _1: usize, mut _2: usize, mut _3: usize, mut _4: usize, mut _5: usize) -> bool {
    let mut _6: bool;
    let mut _7: *mut u8;
    let mut _8: bool;
    let mut _9: *mut u8;
    let mut _10: bool;
    let mut _11: *mut u8;
    let mut _12: ();
    let mut _13: bool;
    let mut _14: usize;
    let mut _15: T202_generated_5515cc7a453fbe40;
    let mut _16: T30_Block;
    let mut _17: bool;
    let mut _18: *mut u8;
    let mut _19: T30_Block;
    let mut _20: T30_Block;
    let mut _21: *mut u8;
    let mut _22: ();
    let mut _23: bool;
    let mut _24: T4_RefSlice;
    let mut _25: T4_RefSlice;
    let mut _26: T4_RefSlice;
    let mut _27: T4_RefSlice;
    let mut _28: T96_generated_5515cc7a453fbe40;
    let mut _29: *mut u8;
    let mut _30: T96_generated_5515cc7a453fbe40;
    let mut _31: *mut u8;
    let mut _33: T4_RefSlice;
    let mut _34: T4_RefSlice;
    let mut _35: ();
    let mut _37: T4_RefSlice;
    let mut _38: T4_RefSlice;
    let mut _39: ();
    let mut _40: ();
    let mut _41: T30_Block;
    let mut _42: *mut u8;
    let mut _44: usize;
    let mut _46: ();
    {
        let mut storage = core::mem::MaybeUninit::<T30_Block>::uninit();
        _7 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T30_Block>::uninit();
            _9 = (&raw mut storage).cast::<u8>();
            _10 = _4 == _2;
            if _10 {
                _11 = _0;
                _12 = f893_slide(_11, _1, _3, _2, _5);
                return true;
            }
            _14 = 65535u16 as usize;
            _13 = _4 > _14;
            if _13 {
                return false;
            }
            _15 = f808_try_new(_4);
            _16 = _15.f0;
            _7.cast::<T30_Block>().write(_16);
            _8 = _15.f1;
            _17 = !_8;
            if _17 {
                _42 = _7;
                _46 = f88_drop(_42);
                return false;
            }
            _18 = _0;
            _19 = _7.cast::<T30_Block>().read();
            _20 = f332_replace(_18, _19);
            _9.cast::<T30_Block>().write(_20);
            _21 = _0;
            _22 = f294_move_start(_21, 0usize, _3);
            _23 = _5 > 0usize;
            if _23 {
                _29 = _9;
                _28 = f581_slots_mut(_29, _1, _2);
                _24 = _28.f0;
                _25 = _28.f1;
                _31 = _0;
                _30 = f581_slots_mut(_31, _3, _4);
                _26 = _30.f0;
                _27 = _30.f1;
                _44 = _26.f1;
                _42 = _26.f0;
                _34 = T4_RefSlice { f0: rt::non_null_field(_42), f1: _44 };
                _44 = _24.f1;
                _42 = _24.f0;
                _33 = T4_RefSlice { f0: rt::non_null_field(_42), f1: _44 };
                _35 = f748_transfer(_33, 0usize, _34, 0usize, _5);
                _44 = _27.f1;
                _42 = _27.f0;
                _38 = T4_RefSlice { f0: rt::non_null_field(_42), f1: _44 };
                _44 = _25.f1;
                _42 = _25.f0;
                _37 = T4_RefSlice { f0: rt::non_null_field(_42), f1: _44 };
                _39 = f894_transfer(_37, 0usize, _38, 0usize, _5);
            }
            _41 = _9.cast::<T30_Block>().read();
            _40 = f583_free(_41, _1, _2);
            _6 = true;
        }
    }
    return _6;
}

/// `std::collections::btree_map::room::is_heavy<std::string::String, u64>`
#[inline(always)]
pub unsafe fn f810_is_heavy() -> bool {
    let mut _0: bool;
    let mut _1: usize;
    _1 = f807_size_of();
    _0 = _1 > 128usize;
    return _0;
}

/// `std::collections::btree_map::shifting::raise_chunks<u64>`
#[inline(never)]
pub unsafe fn f811_raise_chunks(mut _0: T4_RefSlice, mut _1: usize) -> () {
    let mut _2: usize;
    let mut _3: [T181_Slot; 16];
    let mut _4: T4_RefSlice;
    let mut _5: T4_RefSlice;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: [T181_Slot; 16];
    let mut _10: T4_RefSlice;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: bool;
    let mut _15: T4_RefSlice;
    let mut _16: ();
    let mut _18: T4_RefSlice;
    let mut _19: usize;
    let mut _20: [T181_Slot; 16];
    let mut _21: ();
    let mut _22: *mut u8;
    let mut _24: usize;
    _24 = _0.f1;
    _22 = _0.f0;
    _4 = T4_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _2 = f97_len(_4);
    _24 = _0.f1;
    _22 = _0.f0;
    _5 = T4_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _3 = f846_take(_5, _1);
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
                _10 = T4_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
                _8 = f846_take(_10, _11);
                _24 = _0.f1;
                _22 = _0.f0;
                _15 = T4_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
                _16 = f847_put(_15, _2, _8);
            } else {
                break 'b0;
            }
        }
    }
    _19 = rt::Int::add(_1, 1usize);
    _20 = _3;
    _24 = _0.f1;
    _22 = _0.f0;
    _18 = T4_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _21 = f847_put(_18, _19, _20);
    return ();
}

/// `core::slice::copying::to_array<u8, 32>`
#[inline]
pub unsafe fn f814_to_array(mut _0: T4_RefSlice) -> *mut u8 {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: usize;
    _3 = size_of::<[u8; 32]>();
    _2 = _0.f0;
    _1 = _2;
    return _1;
}

/// `std::collections::btree_map::room::close<std::string::String, boy_core::input::Change>`
#[inline]
pub unsafe fn f815_close(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize, mut _3: *mut u8, mut _4: usize, mut _5: usize) -> () {
    let mut _6: usize;
    let mut _7: T4_RefSlice;
    let mut _8: T4_RefSlice;
    let mut _9: u16;
    let mut _10: T96_generated_5515cc7a453fbe40;
    let mut _12: *mut u8;
    let mut _13: usize;
    let mut _14: u16;
    let mut _15: bool;
    let mut _16: bool;
    let mut _17: usize;
    let mut _19: T4_RefSlice;
    let mut _20: T4_RefSlice;
    let mut _21: ();
    let mut _23: T4_RefSlice;
    let mut _24: T4_RefSlice;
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
    _10 = f292_slots_mut_by(_12, _6, _2, _13);
    _7 = _10.f0;
    _8 = _10.f1;
    _17 = rt::Int::add(_4, 1usize);
    _16 = f674_is_near_front(_5, _17);
    _15 = !_16;
    if _15 {
        _38 = _8.f1;
        _36 = _8.f0;
        _20 = T4_RefSlice { f0: rt::non_null_field(_36), f1: _38 };
        _38 = _7.f1;
        _36 = _7.f0;
        _19 = T4_RefSlice { f0: rt::non_null_field(_36), f1: _38 };
        _21 = f895_close(_19, _20, _5, _4);
        return ();
    }
    _38 = _8.f1;
    _36 = _8.f0;
    _24 = T4_RefSlice { f0: rt::non_null_field(_36), f1: _38 };
    _38 = _7.f1;
    _36 = _7.f0;
    _23 = T4_RefSlice { f0: rt::non_null_field(_36), f1: _38 };
    _25 = f679_raise(_23, _24, 0usize, 0usize, _5);
    _28 = rt::Int::add(_6, 1usize);
    _27 = _0;
    _29 = f294_move_start(_27, _6, _28);
    _30 = _1.cast::<u16>().read();
    _31 = rt::Int::add(_30, 1u16);
    _1.cast::<u16>().write(_31);
    _34 = _0;
    _35 = rt::Int::add(_6, 1usize);
    _33 = f295_shortcut(_34, _35, _2);
    _32 = rt::exact!(_33, usize, u16);
    _3.cast::<u16>().write(_32);
    return ();
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::keys<std::string::String, boy_core::input::Change>`
#[inline(always)]
pub unsafe fn f816_keys(mut _0: *mut u8) -> T4_RefSlice {
    let mut _1: T4_RefSlice;
    let mut _2: T4_RefSlice;
    let mut _3: T4_RefSlice;
    let mut _4: T96_generated_5515cc7a453fbe40;
    let mut _5: *mut u8;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: u16;
    let mut _10: u16;
    let mut _11: u16;
    let mut _12: T4_RefSlice;
    let mut _13: T4_RefSlice;
    let mut _14: *mut u8;
    let mut _15: T4_RefSlice;
    let mut _16: usize;
    let mut _17: u16;
    let mut _18: T96_generated_5515cc7a453fbe40;
    let mut _19: *mut u8;
    let mut _21: usize;
    _5 = _0;
    _9 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _6 = _9 as usize;
    _10 = _0.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _7 = _10 as usize;
    _11 = _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _8 = _11 as usize;
    _4 = f896_slots(_5, _6, _7, _8);
    _3 = _4.f0;
    {
        let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
        _14 = (&raw mut storage).cast::<u8>();
        _15 = _3;
        _17 = _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().read();
        _16 = _17 as usize;
        _18 = f553_split_at(_15, _16);
        _14.cast::<T96_generated_5515cc7a453fbe40>().write(_18);
        _21 = _14.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
        _19 = rt::non_null(_14.cast::<*mut u8>().read());
        _13 = T4_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
        _12 = f554_values(_13);
        _21 = _12.f1;
        _19 = _12.f0;
        _2 = T4_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
    }
    _21 = _2.f1;
    _19 = _2.f0;
    _1 = T4_RefSlice { f0: rt::non_null_field(_19), f1: _21 };
    return _1;
}

/// `std::collections::btree_map::room::checked`
#[inline(always)]
pub unsafe fn f817_checked(mut _0: usize) -> u16 {
    let mut _1: u16;
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: T140_generated_7f443bcd057b90f4;
    _3 = 65535u16 as usize;
    _2 = _0 > _3;
    if _2 {
        _4 = f307_out_of_memory();
        rt::unreachable();
    }
    _1 = rt::exact!(_0, usize, u16);
    return _1;
}

/// `std::collections::btree_map::block::impl-Block-K-V::new<std::string::String, boy_core::input::Change>`
#[inline]
pub unsafe fn f818_new(mut _0: usize) -> T30_Block {
    let mut _1: T30_Block;
    let mut _2: T30_Block;
    let mut _3: bool;
    let mut _4: T202_generated_5515cc7a453fbe40;
    let mut _5: bool;
    let mut _6: T140_generated_7f443bcd057b90f4;
    _4 = f670_try_new(_0);
    _2 = _4.f0;
    _3 = _4.f1;
    _5 = !_3;
    if _5 {
        _6 = f307_out_of_memory();
        rt::unreachable();
    }
    _1 = _2;
    return _1;
}

/// `alloc::alloc::allocate<std::collections::btree_map::node::Node<std::string::String, boy_core::input::Change>>`
/// `alloc::alloc::allocate<std::collections::btree_map::node::Node<std::string::String, boy_core::anarchy::Player>>`
/// `alloc::alloc::allocate<std::collections::btree_map::node::Node<std::string::String, u64>>`
pub unsafe fn f819_allocate(mut _0: usize) -> *mut u8 {
    let mut _1: *mut u8;
    let mut _2: *mut u8;
    let mut _3: usize;
    let mut _4: usize;
    _3 = f897_checked_size(_0);
    _4 = align_of::<T28_Node>();
    _2 = f211_allocate_bytes(_3, _4);
    _1 = _2;
    return _1;
}

/// `alloc::vec::shifting::impl-Vec-T-A::move_tail_to<std::collections::btree_map::node::Node<std::string::String, boy_core::input::Change>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::shifting::impl-Vec-T-A::move_tail_to<std::collections::btree_map::node::Node<std::string::String, boy_core::anarchy::Player>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
/// `alloc::vec::shifting::impl-Vec-T-A::move_tail_to<std::collections::btree_map::node::Node<std::string::String, u64>, alloc::alloc::Global, impl alloc::alloc::impl-Allocator-for-Global>`
pub unsafe fn f820_move_tail_to(mut _0: *mut u8, mut _1: usize, mut _2: *mut u8) -> () {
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
    _11 = f743_make_room(_4, _10, _7);
    _8 = _4.wrapping_add(const { rt::pick(8, 16) }).cast::<usize>().read();
    _14 = rt::non_null(_3.cast::<*mut u8>().read());
    _13 = f381_slot(_14, _1);
    _12 = _13;
    _16 = rt::non_null(_4.cast::<*mut u8>().read());
    _15 = f381_slot(_16, _8);
    _17 = f898_copy_nonoverlapping(_12, _15, _7);
    _3.wrapping_add(const { rt::pick(8, 16) }).cast::<usize>().write(_1);
    _18 = rt::Int::add(_8, _7);
    _4.wrapping_add(const { rt::pick(8, 16) }).cast::<usize>().write(_18);
    return ();
}

/// `core::num::unsigned::arithmetic::impl-usize::checked_mul`
#[inline]
pub unsafe fn f821_checked_mul(mut _0: usize, mut _1: usize) -> T197_Option {
    let mut _2: T197_Option;
    let mut _3: usize;
    let mut _4: bool;
    let mut _5: T224_generated_5515cc7a453fbe40;
    _5 = { let pair = _0.overflowing_mul(_1); T224_generated_5515cc7a453fbe40 { f0: pair.0, f1: pair.1 } };
    _3 = _5.f0;
    _4 = _5.f1;
    if _4 {
        _2 = T197_Option::v0();
    } else {
        _2 = T197_Option::v1(_3);
    }
    return _2;
}

/// `std::collections::btree_map::room::slide_column<std::string::String>`
#[inline(never)]
pub unsafe fn f822_slide_column(mut _0: T4_RefSlice, mut _1: usize, mut _2: usize, mut _3: usize) -> () {
    let mut _4: T4_RefSlice;
    let mut _5: ();
    let mut _6: *mut u8;
    let mut _8: usize;
    _8 = _0.f1;
    _6 = _0.f0;
    _4 = T4_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _5 = f899_move_within(_4, _1, _2, _3);
    return ();
}

/// `std::collections::btree_map::room::slide_column<boy_core::input::Change>`
#[inline(never)]
pub unsafe fn f823_slide_column(mut _0: T4_RefSlice, mut _1: usize, mut _2: usize, mut _3: usize) -> () {
    let mut _4: T4_RefSlice;
    let mut _5: ();
    let mut _6: *mut u8;
    let mut _8: usize;
    _8 = _0.f1;
    _6 = _0.f0;
    _4 = T4_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _5 = f900_move_within(_4, _1, _2, _3);
    return ();
}

/// `std::collections::btree_map::room::move_column<std::string::String>`
#[inline(never)]
pub unsafe fn f825_move_column(mut _0: T4_RefSlice, mut _1: T4_RefSlice) -> () {
    let mut _3: T4_RefSlice;
    let mut _4: T4_RefSlice;
    let mut _5: ();
    let mut _6: *mut u8;
    let mut _8: usize;
    _8 = _1.f1;
    _6 = _1.f0;
    _4 = T4_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _8 = _0.f1;
    _6 = _0.f0;
    _3 = T4_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _5 = f901_move_from(_3, _4);
    return ();
}

/// `core::slice::impl-MutSlice-a-T::split_at_mut<core::slot::Slot<boy_core::input::Change>>`
#[inline]
pub unsafe fn f826_split_at_mut(mut _0: T4_RefSlice, mut _1: usize) -> T96_generated_5515cc7a453fbe40 {
    let mut _2: T96_generated_5515cc7a453fbe40;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: *mut u8;
    let mut _6: T4_RefSlice;
    let mut _7: T4_RefSlice;
    let mut _8: T4_RefSlice;
    let mut _9: T4_RefSlice;
    let mut _10: *mut u8;
    let mut _11: usize;
    let mut _12: *mut u8;
    let mut _14: usize;
    _3 = _0.f0;
    _4 = _0.f1;
    _5 = f902_element(_3, _1);
    _7 = T4_RefSlice { f0: rt::non_null_field(_3), f1: _1 };
    _14 = _7.f1;
    _12 = _7.f0;
    _6 = T4_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
    _10 = _5;
    _11 = rt::Int::sub(_4, _1);
    _9 = T4_RefSlice { f0: rt::non_null_field(_10), f1: _11 };
    _14 = _9.f1;
    _12 = _9.f0;
    _8 = T4_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
    _2 = T96_generated_5515cc7a453fbe40 { f0: _6, f1: _8 };
    return _2;
}

/// `std::collections::btree_map::room::move_column<boy_core::input::Change>`
#[inline(never)]
pub unsafe fn f827_move_column(mut _0: T4_RefSlice, mut _1: T4_RefSlice) -> () {
    let mut _3: T4_RefSlice;
    let mut _4: T4_RefSlice;
    let mut _5: ();
    let mut _6: *mut u8;
    let mut _8: usize;
    _8 = _1.f1;
    _6 = _1.f0;
    _4 = T4_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _8 = _0.f1;
    _6 = _0.f0;
    _3 = T4_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _5 = f903_move_from(_3, _4);
    return ();
}

/// `std::collections::btree_map::shifting::take<std::string::String, 1>`
#[inline(always)]
pub unsafe fn f828_take(mut _0: T4_RefSlice, mut _1: usize) -> [T126_Slot; 1] {
    let mut _2: [T126_Slot; 1];
    let mut _3: *mut u8;
    let mut _4: T4_RefSlice;
    let mut _5: *mut u8;
    let mut _7: usize;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T4_RefSlice { f0: rt::non_null_field(_5), f1: _7 };
    _3 = f904_chunk_at_mut(_4, _1);
    _2 = f905_take_all(_3);
    return _2;
}

/// `std::collections::btree_map::shifting::put<std::string::String, 1>`
#[inline(always)]
pub unsafe fn f829_put(mut _0: T4_RefSlice, mut _1: usize, mut _2: [T126_Slot; 1]) -> () {
    let mut _3: [T126_Slot; 1];
    let mut _4: *mut u8;
    let mut _5: T4_RefSlice;
    let mut _6: *mut u8;
    let mut _8: usize;
    let mut _10: ();
    _3 = _2;
    _8 = _0.f1;
    _6 = _0.f0;
    _5 = T4_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _4 = f904_chunk_at_mut(_5, _1);
    _6 = _4;
    _10 = f906_drop(_6);
    _6.cast::<[T126_Slot; 1]>().write(_3);
    return ();
}

/// `std::collections::btree_map::shifting::carry_across<std::string::String>`
#[inline(always)]
pub unsafe fn f830_carry_across(mut _0: T4_RefSlice, mut _1: usize, mut _2: T4_RefSlice, mut _3: usize) -> () {
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: T4_RefSlice;
    let mut _7: T4_RefSlice;
    let mut _9: T4_RefSlice;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: T4_RefSlice;
    let mut _13: T4_RefSlice;
    let mut _14: T4_RefSlice;
    let mut _15: ();
    let mut _16: T96_generated_5515cc7a453fbe40;
    let mut _17: T96_generated_5515cc7a453fbe40;
    let mut _18: T96_generated_5515cc7a453fbe40;
    let mut _19: T96_generated_5515cc7a453fbe40;
    let mut _20: *mut u8;
    let mut _22: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
            _5 = (&raw mut storage).cast::<u8>();
            {
                let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
                _10 = (&raw mut storage).cast::<u8>();
                {
                    let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
                    _11 = (&raw mut storage).cast::<u8>();
                    _22 = _2.f1;
                    _20 = _2.f0;
                    _6 = T4_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _16 = f553_split_at(_6, _3);
                    _5.cast::<T96_generated_5515cc7a453fbe40>().write(_16);
                    _22 = _5.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
                    _20 = rt::non_null(_5.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
                    _7 = T4_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _17 = f553_split_at(_7, 1usize);
                    _4.cast::<T96_generated_5515cc7a453fbe40>().write(_17);
                    _22 = _0.f1;
                    _20 = _0.f0;
                    _12 = T4_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _18 = f553_split_at(_12, _1);
                    _11.cast::<T96_generated_5515cc7a453fbe40>().write(_18);
                    _22 = _11.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
                    _20 = rt::non_null(_11.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
                    _13 = T4_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _19 = f553_split_at(_13, 1usize);
                    _10.cast::<T96_generated_5515cc7a453fbe40>().write(_19);
                    _22 = _10.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                    _20 = rt::non_null(_10.cast::<*mut u8>().read());
                    _14 = T4_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _22 = _4.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                    _20 = rt::non_null(_4.cast::<*mut u8>().read());
                    _9 = T4_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _15 = f901_move_from(_9, _14);
                }
            }
        }
    }
    return ();
}

/// `std::collections::btree_map::shifting::take<boy_core::input::Change, 1>`
#[inline(always)]
pub unsafe fn f831_take(mut _0: T4_RefSlice, mut _1: usize) -> [T132_Slot; 1] {
    let mut _2: [T132_Slot; 1];
    let mut _3: *mut u8;
    let mut _4: T4_RefSlice;
    let mut _5: *mut u8;
    let mut _7: usize;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T4_RefSlice { f0: rt::non_null_field(_5), f1: _7 };
    _3 = f907_chunk_at_mut(_4, _1);
    _2 = f908_take_all(_3);
    return _2;
}

/// `std::collections::btree_map::shifting::put<boy_core::input::Change, 1>`
#[inline(always)]
pub unsafe fn f832_put(mut _0: T4_RefSlice, mut _1: usize, mut _2: [T132_Slot; 1]) -> () {
    let mut _3: [T132_Slot; 1];
    let mut _4: *mut u8;
    let mut _5: T4_RefSlice;
    let mut _6: *mut u8;
    let mut _8: usize;
    let mut _10: ();
    _3 = _2;
    _8 = _0.f1;
    _6 = _0.f0;
    _5 = T4_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _4 = f907_chunk_at_mut(_5, _1);
    _6 = _4;
    _10 = f909_drop(_6);
    _6.cast::<[T132_Slot; 1]>().write(_3);
    return ();
}

/// `std::collections::btree_map::shifting::carry_across<boy_core::input::Change>`
#[inline(always)]
pub unsafe fn f833_carry_across(mut _0: T4_RefSlice, mut _1: usize, mut _2: T4_RefSlice, mut _3: usize) -> () {
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: T4_RefSlice;
    let mut _7: T4_RefSlice;
    let mut _9: T4_RefSlice;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: T4_RefSlice;
    let mut _13: T4_RefSlice;
    let mut _14: T4_RefSlice;
    let mut _15: ();
    let mut _16: T96_generated_5515cc7a453fbe40;
    let mut _17: T96_generated_5515cc7a453fbe40;
    let mut _18: T96_generated_5515cc7a453fbe40;
    let mut _19: T96_generated_5515cc7a453fbe40;
    let mut _20: *mut u8;
    let mut _22: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
            _5 = (&raw mut storage).cast::<u8>();
            {
                let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
                _10 = (&raw mut storage).cast::<u8>();
                {
                    let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
                    _11 = (&raw mut storage).cast::<u8>();
                    _22 = _2.f1;
                    _20 = _2.f0;
                    _6 = T4_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _16 = f826_split_at_mut(_6, _3);
                    _5.cast::<T96_generated_5515cc7a453fbe40>().write(_16);
                    _22 = _5.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
                    _20 = rt::non_null(_5.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
                    _7 = T4_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _17 = f826_split_at_mut(_7, 1usize);
                    _4.cast::<T96_generated_5515cc7a453fbe40>().write(_17);
                    _22 = _0.f1;
                    _20 = _0.f0;
                    _12 = T4_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _18 = f826_split_at_mut(_12, _1);
                    _11.cast::<T96_generated_5515cc7a453fbe40>().write(_18);
                    _22 = _11.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
                    _20 = rt::non_null(_11.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
                    _13 = T4_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _19 = f826_split_at_mut(_13, 1usize);
                    _10.cast::<T96_generated_5515cc7a453fbe40>().write(_19);
                    _22 = _10.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                    _20 = rt::non_null(_10.cast::<*mut u8>().read());
                    _14 = T4_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _22 = _4.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                    _20 = rt::non_null(_4.cast::<*mut u8>().read());
                    _9 = T4_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _15 = f903_move_from(_9, _14);
                }
            }
        }
    }
    return ();
}

/// `core::slice::arrays::chunk_at_mut<core::slot::Slot<std::string::String>, 16>`
#[inline]
pub unsafe fn f834_chunk_at_mut(mut _0: T4_RefSlice, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T4_RefSlice;
    let mut _7: T4_RefSlice;
    let mut _8: usize;
    let mut _9: T4_RefSlice;
    let mut _10: T96_generated_5515cc7a453fbe40;
    let mut _11: T96_generated_5515cc7a453fbe40;
    let mut _12: *mut u8;
    let mut _14: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
            _4 = (&raw mut storage).cast::<u8>();
            _14 = _0.f1;
            _12 = _0.f0;
            _5 = T4_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _10 = f553_split_at(_5, _1);
            _4.cast::<T96_generated_5515cc7a453fbe40>().write(_10);
            _8 = 16usize;
            _14 = _4.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
            _12 = rt::non_null(_4.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
            _7 = T4_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _11 = f553_split_at(_7, _8);
            _3.cast::<T96_generated_5515cc7a453fbe40>().write(_11);
            _14 = _3.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
            _12 = rt::non_null(_3.cast::<*mut u8>().read());
            _9 = T4_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _2 = f733_to_mut_array(_9);
        }
    }
    return _2;
}

/// `std::collections::btree_map::shifting::take_all<std::string::String, 16>`
#[inline(always)]
pub unsafe fn f835_take_all(mut _0: *mut u8) -> [T126_Slot; 16] {
    let mut _1: [T126_Slot; 16];
    let mut _2: *mut u8;
    _2 = _0;
    _1 = _2.cast::<[T126_Slot; 16]>().read();
    return _1;
}

/// `core::ops::impl-Drop-for-T-N::drop<core::slot::Slot<std::string::String>, 16, impl core::slot::impl-Drop-for-Slot-T<std::string::String>>`
pub unsafe fn f836_drop(mut _0: *mut u8) -> () {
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
    _3 = size_of::<T126_Slot>();
    _4 = 16usize;
    _6 = f278_drops_nothing();
    if _6 {
        return ();
    }
    'b0: {
        'l1: loop {
            _7 = _4 != 0usize;
            if _7 {
                _14 = _2;
                _8 = f88_drop(_14);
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

/// `core::slice::arrays::chunk_at_mut<core::slot::Slot<boy_core::input::Change>, 16>`
#[inline]
pub unsafe fn f837_chunk_at_mut(mut _0: T4_RefSlice, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T4_RefSlice;
    let mut _7: T4_RefSlice;
    let mut _8: usize;
    let mut _9: T4_RefSlice;
    let mut _10: T96_generated_5515cc7a453fbe40;
    let mut _11: T96_generated_5515cc7a453fbe40;
    let mut _12: *mut u8;
    let mut _14: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
            _4 = (&raw mut storage).cast::<u8>();
            _14 = _0.f1;
            _12 = _0.f0;
            _5 = T4_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _10 = f826_split_at_mut(_5, _1);
            _4.cast::<T96_generated_5515cc7a453fbe40>().write(_10);
            _8 = 16usize;
            _14 = _4.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
            _12 = rt::non_null(_4.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
            _7 = T4_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _11 = f826_split_at_mut(_7, _8);
            _3.cast::<T96_generated_5515cc7a453fbe40>().write(_11);
            _14 = _3.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
            _12 = rt::non_null(_3.cast::<*mut u8>().read());
            _9 = T4_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _2 = f733_to_mut_array(_9);
        }
    }
    return _2;
}

/// `std::collections::btree_map::shifting::take_all<boy_core::input::Change, 16>`
#[inline(always)]
pub unsafe fn f838_take_all(mut _0: *mut u8) -> [T132_Slot; 16] {
    let mut _1: [T132_Slot; 16];
    let mut _2: *mut u8;
    _2 = _0;
    _1 = _2.cast::<[T132_Slot; 16]>().read();
    return _1;
}

/// `core::ops::impl-Drop-for-T-N::drop<core::slot::Slot<boy_core::input::Change>, 16, impl core::slot::impl-Drop-for-Slot-T<boy_core::input::Change>>`
pub unsafe fn f839_drop(mut _0: *mut u8) -> () {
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
    _3 = size_of::<T132_Slot>();
    _4 = 16usize;
    _6 = f278_drops_nothing();
    if _6 {
        return ();
    }
    'b0: {
        'l1: loop {
            _7 = _4 != 0usize;
            if _7 {
                _14 = _2;
                _8 = f88_drop(_14);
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

/// `std::collections::ord_key::impl-Sought-K-for-Query-Q::against<std::string::String, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<std::string::String, impl std::string::impl-Ord-for-String>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<std::string::String, impl std::string::impl-Ord-for-String>>`
#[inline(always)]
pub unsafe fn f840_against(mut _0: T30_Block, mut _1: *mut u8) -> T205_Ordering {
    let mut _2: T205_Ordering;
    let mut _3: *mut u8;
    _3 = _0.f0;
    _2 = f914_against(_3, _1);
    return _2;
}

/// `std::collections::btree_map::search::narrow<std::string::String, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<std::string::String, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<std::string::String, impl std::string::impl-Ord-for-String>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<std::string::String, impl std::string::impl-Ord-for-String>>>`
#[inline(always)]
pub unsafe fn f841_narrow(mut _0: T4_RefSlice, mut _1: T30_Block) -> T165_Result {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: T95_generated_5515cc7a453fbe40;
    let mut _6: usize;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: usize;
    let mut _10: usize;
    let mut _11: T4_RefSlice;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: usize;
    let mut _15: usize;
    let mut _16: T4_RefSlice;
    let mut _17: usize;
    let mut _18: T4_RefSlice;
    let mut _19: bool;
    let mut _20: T165_Result;
    let mut _21: bool;
    let mut _22: usize;
    let mut _23: T4_RefSlice;
    let mut _24: usize;
    let mut _25: usize;
    let mut _26: usize;
    let mut _27: usize;
    let mut _28: usize;
    let mut _29: T205_Ordering;
    let mut _30: T4_RefSlice;
    let mut _31: T165_Result;
    let mut _32: T165_Result;
    let mut _33: T165_Result;
    let mut _34: usize;
    let mut _35: *mut u8;
    let mut _37: usize;
    let mut _38: u32;
    _6 = f97_len(_0);
    _5 = T95_generated_5515cc7a453fbe40 { f0: 0usize, f1: _6 };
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
            _11 = T4_RefSlice { f0: rt::non_null_field(_35), f1: _37 };
            _13 = rt::Int::add(_4, 3usize);
            _12 = rt::Int::div(_13, 4usize);
            _10 = f915_quarter(_11, 0usize, _12, _1);
            _14 = rt::Int::sub(_4, 16usize);
            _9 = f394_min(_10, _14);
            _3 = _9;
            _37 = _0.f1;
            _35 = _0.f0;
            _16 = T4_RefSlice { f0: rt::non_null_field(_35), f1: _37 };
            _15 = f915_quarter(_16, _3, 4usize, _1);
            _3 = _15;
            _37 = _0.f1;
            _35 = _0.f0;
            _18 = T4_RefSlice { f0: rt::non_null_field(_35), f1: _37 };
            _17 = f915_quarter(_18, _3, 1usize, _1);
            _3 = _17;
            break 'b0;
        }
        _19 = _4 == 0usize;
        if _19 {
            _20 = T165_Result::v1(0usize);
            return _20;
        } else {
            'b2: {
                'l3: loop {
                    _21 = _4 > 1usize;
                    if _21 {
                        _37 = _0.f1;
                        _35 = _0.f0;
                        _23 = T4_RefSlice { f0: rt::non_null_field(_35), f1: _37 };
                        _24 = _3;
                        _26 = _3;
                        _27 = rt::Int::div(_4, 2usize);
                        _25 = rt::Int::add(_26, _27);
                        _22 = f916_pick(_23, _24, _25, _1);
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
    _30 = T4_RefSlice { f0: rt::non_null_field(_35), f1: _37 };
    _29 = f757_probe(_30, _3, _1);
    _38 = rt::Enum::variant_of(&_29);
    match _38 as u32 {
        0 => {
            _31 = T165_Result::v1(_3);
            return _31;
        }
        1 => {
            _32 = T165_Result::v0(_3);
            return _32;
        }
        2 => {
            _34 = rt::Int::add(_3, 1usize);
            _33 = T165_Result::v1(_34);
            return _33;
        }
        _ => {
            rt::unreachable();
        }
    }
    rt::unreachable()
}

/// `std::collections::btree_map::search::scan<std::string::String, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<std::string::String, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<std::string::String, impl std::string::impl-Ord-for-String>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<std::string::String, impl std::string::impl-Ord-for-String>>>`
#[inline(always)]
pub unsafe fn f842_scan(mut _0: T4_RefSlice, mut _1: T30_Block) -> T165_Result {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: T95_generated_5515cc7a453fbe40;
    let mut _8: T215_Result;
    let mut _9: T4_RefSlice;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: T165_Result;
    let mut _13: T95_generated_5515cc7a453fbe40;
    let mut _14: T95_generated_5515cc7a453fbe40;
    let mut _15: T215_Result;
    let mut _16: T4_RefSlice;
    let mut _17: usize;
    let mut _18: T165_Result;
    let mut _19: T95_generated_5515cc7a453fbe40;
    let mut _20: *mut u8;
    let mut _21: T4_RefSlice;
    let mut _22: T215_Result;
    let mut _23: usize;
    let mut _24: T165_Result;
    let mut _25: usize;
    let mut _26: T165_Result;
    let mut _27: *mut u8;
    let mut _29: usize;
    let mut _30: u32;
    _29 = _0.f1;
    _27 = _0.f0;
    _9 = T4_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _10 = f97_len(_0);
    _8 = f843_stride(_9, 0usize, _10, 15usize, _1);
    _30 = rt::Enum::variant_of(&_8);
    match _30 as u32 {
        0 => {
            _11 = rt::field::<_, usize>(&_8, 0, const { rt::pick(4, 8) });
            _12 = T165_Result::v0(_11);
            return _12;
        }
        1 => {
            _13 = rt::field::<_, T95_generated_5515cc7a453fbe40>(&_8, 1, const { rt::pick(4, 8) });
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
    _16 = T4_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
    _15 = f843_stride(_16, _3, _4, 3usize, _1);
    _30 = rt::Enum::variant_of(&_15);
    match _30 as u32 {
        0 => {
            _17 = rt::field::<_, usize>(&_15, 0, const { rt::pick(4, 8) });
            _18 = T165_Result::v0(_17);
            return _18;
        }
        1 => {
            _19 = rt::field::<_, T95_generated_5515cc7a453fbe40>(&_15, 1, const { rt::pick(4, 8) });
            _14 = _19;
        }
        _ => {
            rt::unreachable();
        }
    }
    _5 = _14.f0;
    _6 = _14.f1;
    {
        let mut storage = core::mem::MaybeUninit::<T215_Result>::uninit();
        _20 = (&raw mut storage).cast::<u8>();
        _29 = _0.f1;
        _27 = _0.f0;
        _21 = T4_RefSlice { f0: rt::non_null_field(_27), f1: _29 };
        _22 = f843_stride(_21, _5, _6, 0usize, _1);
        _20.cast::<T215_Result>().write(_22);
        _30 = <T215_Result as rt::Enum>::variant(_20, true);
        match _30 as u32 {
            0 => {
                _23 = _20.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                _24 = T165_Result::v0(_23);
                return _24;
            }
            1 => {
                _25 = _20.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                _26 = T165_Result::v1(_25);
                return _26;
            }
            _ => {
                rt::unreachable();
            }
        }
    }
    rt::unreachable()
}

/// `std::collections::btree_map::search::stride<std::string::String, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<std::string::String, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<std::string::String, impl std::string::impl-Ord-for-String>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<std::string::String, impl std::string::impl-Ord-for-String>>>`
#[inline(always)]
pub unsafe fn f843_stride(mut _0: T4_RefSlice, mut _1: usize, mut _2: usize, mut _3: usize, mut _4: T30_Block) -> T215_Result {
    let mut _5: T215_Result;
    let mut _6: bool;
    let mut _7: usize;
    let mut _8: usize;
    let mut _9: T205_Ordering;
    let mut _10: T4_RefSlice;
    let mut _11: bool;
    let mut _12: bool;
    let mut _13: bool;
    let mut _14: T215_Result;
    let mut _15: T215_Result;
    let mut _16: T95_generated_5515cc7a453fbe40;
    let mut _17: T95_generated_5515cc7a453fbe40;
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
                _10 = T4_RefSlice { f0: rt::non_null_field(_18), f1: _20 };
                _9 = f757_probe(_10, _8, _4);
                _12 = f876_is_gt(_9);
                _11 = !_12;
                if _11 {
                    _13 = f877_is_eq(_9);
                    if _13 {
                        _14 = T215_Result::v0(_8);
                        return _14;
                    }
                    _16 = T95_generated_5515cc7a453fbe40 { f0: _1, f1: _8 };
                    _15 = T215_Result::v1(_16);
                    return _15;
                }
                _1 = rt::Int::add(_8, 1usize);
            } else {
                break 'b0;
            }
        }
    }
    _17 = T95_generated_5515cc7a453fbe40 { f0: _1, f1: _2 };
    _5 = T215_Result::v1(_17);
    return _5;
}

/// `std::collections::btree_map::search::halve<std::string::String, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<std::string::String, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<std::string::String, impl std::string::impl-Ord-for-String>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<std::string::String, impl std::string::impl-Ord-for-String>>>`
#[inline(always)]
pub unsafe fn f844_halve(mut _0: T4_RefSlice, mut _1: T30_Block) -> T165_Result {
    let mut _2: T165_Result;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: T95_generated_5515cc7a453fbe40;
    let mut _6: usize;
    let mut _7: bool;
    let mut _8: usize;
    let mut _9: T205_Ordering;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: usize;
    let mut _14: T4_RefSlice;
    let mut _15: usize;
    let mut _16: bool;
    let mut _17: T165_Result;
    let mut _18: usize;
    let mut _19: bool;
    let mut _20: *mut u8;
    let mut _22: usize;
    _6 = f97_len(_0);
    _5 = T95_generated_5515cc7a453fbe40 { f0: 0usize, f1: _6 };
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
                _14 = T4_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                _15 = rt::Int::sub(_8, 1usize);
                _9 = f757_probe(_14, _15, _1);
                _16 = f877_is_eq(_9);
                if _16 {
                    _18 = rt::Int::sub(_8, 1usize);
                    _17 = T165_Result::v0(_18);
                    return _17;
                }
                _19 = f876_is_gt(_9);
                if _19 {
                    _3 = _8;
                }
                _4 = rt::Int::div(_4, 2usize);
            } else {
                break 'b0;
            }
        }
    }
    _2 = T165_Result::v1(_3);
    return _2;
}

/// `std::collections::btree_map::shifting::take<u64, 16>`
#[inline(always)]
pub unsafe fn f846_take(mut _0: T4_RefSlice, mut _1: usize) -> [T181_Slot; 16] {
    let mut _2: [T181_Slot; 16];
    let mut _3: *mut u8;
    let mut _4: T4_RefSlice;
    let mut _5: *mut u8;
    let mut _7: usize;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T4_RefSlice { f0: rt::non_null_field(_5), f1: _7 };
    _3 = f917_chunk_at_mut(_4, _1);
    _2 = f918_take_all(_3);
    return _2;
}

/// `std::collections::btree_map::shifting::put<u64, 16>`
#[inline(always)]
pub unsafe fn f847_put(mut _0: T4_RefSlice, mut _1: usize, mut _2: [T181_Slot; 16]) -> () {
    let mut _3: [T181_Slot; 16];
    let mut _4: *mut u8;
    let mut _5: T4_RefSlice;
    let mut _6: *mut u8;
    let mut _8: usize;
    let mut _10: ();
    _3 = _2;
    _8 = _0.f1;
    _6 = _0.f0;
    _5 = T4_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _4 = f917_chunk_at_mut(_5, _1);
    _6 = _4;
    _10 = f919_drop(_6);
    _6.cast::<[T181_Slot; 16]>().write(_3);
    return ();
}

/// `std::collections::btree_map::shifting::take<u64, 1>`
#[inline(always)]
pub unsafe fn f848_take(mut _0: T4_RefSlice, mut _1: usize) -> [T181_Slot; 1] {
    let mut _2: [T181_Slot; 1];
    let mut _3: *mut u8;
    let mut _4: T4_RefSlice;
    let mut _5: *mut u8;
    let mut _7: usize;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T4_RefSlice { f0: rt::non_null_field(_5), f1: _7 };
    _3 = f920_chunk_at_mut(_4, _1);
    _2 = f921_take_all(_3);
    return _2;
}

/// `std::collections::btree_map::shifting::put<u64, 1>`
#[inline(always)]
pub unsafe fn f849_put(mut _0: T4_RefSlice, mut _1: usize, mut _2: [T181_Slot; 1]) -> () {
    let mut _3: [T181_Slot; 1];
    let mut _4: *mut u8;
    let mut _5: T4_RefSlice;
    let mut _6: *mut u8;
    let mut _8: usize;
    let mut _10: ();
    _3 = _2;
    _8 = _0.f1;
    _6 = _0.f0;
    _5 = T4_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _4 = f920_chunk_at_mut(_5, _1);
    _6 = _4;
    _10 = f922_drop(_6);
    _6.cast::<[T181_Slot; 1]>().write(_3);
    return ();
}

/// `std::collections::btree_map::shifting::carry_across<u64>`
#[inline(always)]
pub unsafe fn f851_carry_across(mut _0: T4_RefSlice, mut _1: usize, mut _2: T4_RefSlice, mut _3: usize) -> () {
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: T4_RefSlice;
    let mut _7: T4_RefSlice;
    let mut _9: T4_RefSlice;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: T4_RefSlice;
    let mut _13: T4_RefSlice;
    let mut _14: T4_RefSlice;
    let mut _15: ();
    let mut _16: T96_generated_5515cc7a453fbe40;
    let mut _17: T96_generated_5515cc7a453fbe40;
    let mut _18: T96_generated_5515cc7a453fbe40;
    let mut _19: T96_generated_5515cc7a453fbe40;
    let mut _20: *mut u8;
    let mut _22: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
            _5 = (&raw mut storage).cast::<u8>();
            {
                let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
                _10 = (&raw mut storage).cast::<u8>();
                {
                    let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
                    _11 = (&raw mut storage).cast::<u8>();
                    _22 = _2.f1;
                    _20 = _2.f0;
                    _6 = T4_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _16 = f611_split_at(_6, _3);
                    _5.cast::<T96_generated_5515cc7a453fbe40>().write(_16);
                    _22 = _5.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
                    _20 = rt::non_null(_5.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
                    _7 = T4_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _17 = f611_split_at(_7, 1usize);
                    _4.cast::<T96_generated_5515cc7a453fbe40>().write(_17);
                    _22 = _0.f1;
                    _20 = _0.f0;
                    _12 = T4_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _18 = f611_split_at(_12, _1);
                    _11.cast::<T96_generated_5515cc7a453fbe40>().write(_18);
                    _22 = _11.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
                    _20 = rt::non_null(_11.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
                    _13 = T4_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _19 = f611_split_at(_13, 1usize);
                    _10.cast::<T96_generated_5515cc7a453fbe40>().write(_19);
                    _22 = _10.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                    _20 = rt::non_null(_10.cast::<*mut u8>().read());
                    _14 = T4_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _22 = _4.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                    _20 = rt::non_null(_4.cast::<*mut u8>().read());
                    _9 = T4_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _15 = f923_move_from(_9, _14);
                }
            }
        }
    }
    return ();
}

/// `core::slice::element<std::collections::btree_map::node::Node<std::string::String, u64>>`
/// `core::slice::element<std::collections::btree_map::node::Node<std::string::String, boy_core::anarchy::Player>>`
#[inline]
pub unsafe fn f852_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: *mut u8;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T28_Node>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _8 = _3.with_addr(_4);
    _2 = _8;
    return _2;
}

/// `std::collections::btree_map::node::impl-Node-K-V-2::merge_children<std::string::String, u64, impl std::string::String::impl-Drop, impl core::ops::impl-Drop-for-T<u64>>`
pub unsafe fn f853_merge_children(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: T145_generated_5515cc7a453fbe40;
    let mut _3: T28_Node;
    let mut _4: *mut u8;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: T160_Location;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: ();
    _4 = _0;
    _2 = f766_remove_seldom(_4, _1);
    _7 = rt::Int::add(_1, 1usize);
    _6 = _0.wrapping_add(const { rt::pick(12, 16) });
    _8 = T160_Location::v0();
    _3 = f431_remove(_6, _7, _8);
    _10 = _0.wrapping_add(const { rt::pick(12, 16) });
    _9 = f289_at_mut(_10, _1);
    _11 = _9;
    _12 = f925_merge(_11, _2, _3);
    return ();
}

/// `core::mem::replace<std::string::String>`
#[inline]
pub unsafe fn f854_replace(mut _0: *mut u8, mut _1: T12_String) -> T12_String {
    let mut _2: T12_String;
    let mut _3: *mut u8;
    let mut _4: T12_String;
    let mut _5: *mut u8;
    let mut _6: ();
    _3 = _0;
    _5 = _3;
    _4 = _5.cast::<T12_String>().read();
    _3.cast::<T12_String>().write(_1);
    _6 = ();
    _2 = _4;
    return _2;
}

/// `core::mem::replace<u64>`
#[inline]
pub unsafe fn f855_replace(mut _0: *mut u8, mut _1: u64) -> u64 {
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

/// `core::slice::loading::store_u64`
#[inline(always)]
pub unsafe fn f858_store_u64(mut _0: *mut u8, mut _1: u64) -> u16 {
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
pub unsafe fn f859_scatter(mut _0: u64) -> [u8; 8] {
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

/// `std::collections::btree_map::shifting::take<boy_core::anarchy::Player, 16>`
#[inline(always)]
pub unsafe fn f861_take(mut _0: T4_RefSlice, mut _1: usize) -> [T178_Slot; 16] {
    let mut _2: [T178_Slot; 16];
    let mut _3: *mut u8;
    let mut _4: T4_RefSlice;
    let mut _5: *mut u8;
    let mut _7: usize;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T4_RefSlice { f0: rt::non_null_field(_5), f1: _7 };
    _3 = f926_chunk_at_mut(_4, _1);
    _2 = f927_take_all(_3);
    return _2;
}

/// `std::collections::btree_map::shifting::put<boy_core::anarchy::Player, 16>`
#[inline(always)]
pub unsafe fn f862_put(mut _0: T4_RefSlice, mut _1: usize, mut _2: [T178_Slot; 16]) -> () {
    let mut _3: [T178_Slot; 16];
    let mut _4: *mut u8;
    let mut _5: T4_RefSlice;
    let mut _6: *mut u8;
    let mut _8: usize;
    let mut _10: ();
    _3 = _2;
    _8 = _0.f1;
    _6 = _0.f0;
    _5 = T4_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _4 = f926_chunk_at_mut(_5, _1);
    _6 = _4;
    _10 = f928_drop(_6);
    _6.cast::<[T178_Slot; 16]>().write(_3);
    return ();
}

/// `std::collections::btree_map::shifting::take<boy_core::anarchy::Player, 1>`
#[inline(always)]
pub unsafe fn f863_take(mut _0: T4_RefSlice, mut _1: usize) -> [T178_Slot; 1] {
    let mut _2: [T178_Slot; 1];
    let mut _3: *mut u8;
    let mut _4: T4_RefSlice;
    let mut _5: *mut u8;
    let mut _7: usize;
    _7 = _0.f1;
    _5 = _0.f0;
    _4 = T4_RefSlice { f0: rt::non_null_field(_5), f1: _7 };
    _3 = f929_chunk_at_mut(_4, _1);
    _2 = f930_take_all(_3);
    return _2;
}

/// `std::collections::btree_map::shifting::put<boy_core::anarchy::Player, 1>`
#[inline(always)]
pub unsafe fn f864_put(mut _0: T4_RefSlice, mut _1: usize, mut _2: [T178_Slot; 1]) -> () {
    let mut _3: [T178_Slot; 1];
    let mut _4: *mut u8;
    let mut _5: T4_RefSlice;
    let mut _6: *mut u8;
    let mut _8: usize;
    let mut _10: ();
    _3 = _2;
    _8 = _0.f1;
    _6 = _0.f0;
    _5 = T4_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _4 = f929_chunk_at_mut(_5, _1);
    _6 = _4;
    _10 = f931_drop(_6);
    _6.cast::<[T178_Slot; 1]>().write(_3);
    return ();
}

/// `std::collections::btree_map::shifting::carry_across<boy_core::anarchy::Player>`
#[inline(always)]
pub unsafe fn f866_carry_across(mut _0: T4_RefSlice, mut _1: usize, mut _2: T4_RefSlice, mut _3: usize) -> () {
    let mut _4: *mut u8;
    let mut _5: *mut u8;
    let mut _6: T4_RefSlice;
    let mut _7: T4_RefSlice;
    let mut _9: T4_RefSlice;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: T4_RefSlice;
    let mut _13: T4_RefSlice;
    let mut _14: T4_RefSlice;
    let mut _15: ();
    let mut _16: T96_generated_5515cc7a453fbe40;
    let mut _17: T96_generated_5515cc7a453fbe40;
    let mut _18: T96_generated_5515cc7a453fbe40;
    let mut _19: T96_generated_5515cc7a453fbe40;
    let mut _20: *mut u8;
    let mut _22: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
        _4 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
            _5 = (&raw mut storage).cast::<u8>();
            {
                let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
                _10 = (&raw mut storage).cast::<u8>();
                {
                    let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
                    _11 = (&raw mut storage).cast::<u8>();
                    _22 = _2.f1;
                    _20 = _2.f0;
                    _6 = T4_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _16 = f556_split_at(_6, _3);
                    _5.cast::<T96_generated_5515cc7a453fbe40>().write(_16);
                    _22 = _5.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
                    _20 = rt::non_null(_5.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
                    _7 = T4_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _17 = f556_split_at(_7, 1usize);
                    _4.cast::<T96_generated_5515cc7a453fbe40>().write(_17);
                    _22 = _0.f1;
                    _20 = _0.f0;
                    _12 = T4_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _18 = f556_split_at(_12, _1);
                    _11.cast::<T96_generated_5515cc7a453fbe40>().write(_18);
                    _22 = _11.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
                    _20 = rt::non_null(_11.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
                    _13 = T4_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _19 = f556_split_at(_13, 1usize);
                    _10.cast::<T96_generated_5515cc7a453fbe40>().write(_19);
                    _22 = _10.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                    _20 = rt::non_null(_10.cast::<*mut u8>().read());
                    _14 = T4_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _22 = _4.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                    _20 = rt::non_null(_4.cast::<*mut u8>().read());
                    _9 = T4_RefSlice { f0: rt::non_null_field(_20), f1: _22 };
                    _15 = f932_move_from(_9, _14);
                }
            }
        }
    }
    return ();
}

/// `std::collections::btree_map::node::impl-Node-K-V-2::merge_children<std::string::String, boy_core::anarchy::Player, impl std::string::String::impl-Drop, impl boy_core::anarchy::Player::impl-Drop>`
pub unsafe fn f868_merge_children(mut _0: *mut u8, mut _1: usize) -> () {
    let mut _2: T60_generated_5515cc7a453fbe40;
    let mut _3: T28_Node;
    let mut _4: *mut u8;
    let mut _6: *mut u8;
    let mut _7: usize;
    let mut _8: T160_Location;
    let mut _9: *mut u8;
    let mut _10: *mut u8;
    let mut _11: *mut u8;
    let mut _12: ();
    _4 = _0;
    _2 = f778_remove_seldom(_4, _1);
    _7 = rt::Int::add(_1, 1usize);
    _6 = _0.wrapping_add(const { rt::pick(12, 16) });
    _8 = T160_Location::v0();
    _3 = f431_remove(_6, _7, _8);
    _10 = _0.wrapping_add(const { rt::pick(12, 16) });
    _9 = f289_at_mut(_10, _1);
    _11 = _9;
    _12 = f934_merge(_11, _2, _3);
    return ();
}

/// `std::collections::ord_key::impl-Order-K-for-ByOrd::compare<std::string::String, impl std::string::impl-Ord-for-String>`
#[inline(always)]
pub unsafe fn f871_compare(mut _0: T10_Global, mut _1: *mut u8, mut _2: *mut u8) -> T205_Ordering {
    let mut _3: T205_Ordering;
    _3 = f935_cmp(_1, _2);
    return _3;
}

/// `core::mem::align_of<std::string::String>`
#[inline]
pub unsafe fn f872_align_of() -> usize {
    let mut _0: usize;
    _0 = align_of::<T12_String>();
    return _0;
}

/// `std::collections::btree_map::search::has_pointer<std::string::String>`
#[inline(always)]
pub unsafe fn f873_has_pointer() -> bool {
    let mut _0: bool;
    let mut _1: bool;
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    'b0: {
        'b1: {
            _3 = f936_size_of();
            _4 = f602_size_of();
            _1 = _3 == _4;
            if _1 {
            } else {
                break 'b1;
            }
            _5 = f937_size_of();
            _6 = f602_size_of();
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

/// `std::collections::btree_map::search::quarter<std::string::String, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<std::string::String, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<std::string::String, impl std::string::impl-Ord-for-String>>>`
#[inline(always)]
pub unsafe fn f874_quarter(mut _0: T4_RefSlice, mut _1: usize, mut _2: usize, mut _3: T90_Box) -> usize {
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: T4_RefSlice;
    let mut _8: usize;
    let mut _9: T4_RefSlice;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: T4_RefSlice;
    let mut _13: usize;
    let mut _14: usize;
    let mut _15: *mut u8;
    let mut _17: usize;
    _17 = _0.f1;
    _15 = _0.f0;
    _7 = T4_RefSlice { f0: rt::non_null_field(_15), f1: _17 };
    _8 = rt::Int::add(_1, _2);
    _5 = f875_pick(_7, _1, _8, _3);
    _17 = _0.f1;
    _15 = _0.f0;
    _9 = T4_RefSlice { f0: rt::non_null_field(_15), f1: _17 };
    _11 = rt::Int::mul(2usize, _2);
    _10 = rt::Int::add(_1, _11);
    _6 = f875_pick(_9, _5, _10, _3);
    _17 = _0.f1;
    _15 = _0.f0;
    _12 = T4_RefSlice { f0: rt::non_null_field(_15), f1: _17 };
    _14 = rt::Int::mul(3usize, _2);
    _13 = rt::Int::add(_1, _14);
    _4 = f875_pick(_12, _6, _13, _3);
    return _4;
}

/// `std::collections::btree_map::search::pick<std::string::String, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<std::string::String, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<std::string::String, impl std::string::impl-Ord-for-String>>>`
#[inline(always)]
pub unsafe fn f875_pick(mut _0: T4_RefSlice, mut _1: usize, mut _2: usize, mut _3: T90_Box) -> usize {
    let mut _4: usize;
    let mut _5: bool;
    let mut _6: T205_Ordering;
    let mut _7: T4_RefSlice;
    let mut _8: *mut u8;
    let mut _10: usize;
    _10 = _0.f1;
    _8 = _0.f0;
    _7 = T4_RefSlice { f0: rt::non_null_field(_8), f1: _10 };
    _6 = f705_probe(_7, _2, _3);
    _5 = f790_is_lt(_6);
    if _5 {
        _4 = _1;
    } else {
        _4 = _2;
    }
    return _4;
}

/// `core::cmp::impl-Ordering::is_gt`
#[inline]
pub unsafe fn f876_is_gt(mut _0: T205_Ordering) -> bool {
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
pub unsafe fn f877_is_eq(mut _0: T205_Ordering) -> bool {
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

/// `std::collections::btree_map::row::impl-Row-K-V-2::with_capacity<std::string::String, boy_core::anarchy::Player>`
#[inline]
pub unsafe fn f878_with_capacity(mut _0: usize) -> T29_Row {
    let mut _1: T29_Row;
    let mut _2: u16;
    let mut _3: *mut u8;
    let mut _4: T30_Block;
    let mut _5: u16;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: T30_Block;
    {
        let mut storage = core::mem::MaybeUninit::<T30_Block>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        _2 = f817_checked(_0);
        _4 = f938_new(_0);
        _3.cast::<T30_Block>().write(_4);
        _7 = _3;
        _6 = f566_shortcut(_7, 0usize, _0);
        _5 = rt::exact!(_6, usize, u16);
        _8 = _3.cast::<T30_Block>().read();
        _1 = T29_Row { f0: _8, f1: 0u16, f2: 0u16, f3: _2, f4: _5 };
    }
    return _1;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::move_tail<std::string::String, boy_core::anarchy::Player>`
#[inline(never)]
pub unsafe fn f879_move_tail(mut _0: *mut u8, mut _1: usize, mut _2: *mut u8) -> () {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: T4_RefSlice;
    let mut _6: T4_RefSlice;
    let mut _7: T4_RefSlice;
    let mut _8: T4_RefSlice;
    let mut _9: T95_generated_5515cc7a453fbe40;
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
    let mut _20: T96_generated_5515cc7a453fbe40;
    let mut _22: *mut u8;
    let mut _23: usize;
    let mut _24: usize;
    let mut _25: usize;
    let mut _26: u16;
    let mut _27: u16;
    let mut _28: u16;
    let mut _29: T96_generated_5515cc7a453fbe40;
    let mut _31: *mut u8;
    let mut _32: usize;
    let mut _33: usize;
    let mut _34: usize;
    let mut _35: u16;
    let mut _36: u16;
    let mut _37: u16;
    let mut _39: T4_RefSlice;
    let mut _40: T4_RefSlice;
    let mut _41: ();
    let mut _43: T4_RefSlice;
    let mut _44: T4_RefSlice;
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
    _9 = T95_generated_5515cc7a453fbe40 { f0: _10, f1: _12 };
    _3 = _9.f0;
    _4 = _9.f1;
    _15 = _2;
    _16 = _2.wrapping_add(const { rt::pick(6, 10) });
    _17 = _2.wrapping_add(const { rt::pick(8, 12) });
    _18 = _2.wrapping_add(const { rt::pick(10, 14) });
    _19 = f939_reserve(_15, _16, _17, _18, _4, _3);
    _26 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _23 = _26 as usize;
    _27 = _0.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _24 = _27 as usize;
    _28 = _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _25 = _28 as usize;
    _22 = _0;
    _20 = f534_slots_mut_by(_22, _23, _24, _25);
    _5 = _20.f0;
    _6 = _20.f1;
    _35 = _2.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _32 = _35 as usize;
    _36 = _2.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _33 = _36 as usize;
    _37 = _2.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _34 = _37 as usize;
    _31 = _2;
    _29 = f534_slots_mut_by(_31, _32, _33, _34);
    _7 = _29.f0;
    _8 = _29.f1;
    _51 = _7.f1;
    _49 = _7.f0;
    _40 = T4_RefSlice { f0: rt::non_null_field(_49), f1: _51 };
    _51 = _5.f1;
    _49 = _5.f0;
    _39 = T4_RefSlice { f0: rt::non_null_field(_49), f1: _51 };
    _41 = f748_transfer(_39, _1, _40, _4, _3);
    _51 = _8.f1;
    _49 = _8.f0;
    _44 = T4_RefSlice { f0: rt::non_null_field(_49), f1: _51 };
    _51 = _6.f1;
    _49 = _6.f0;
    _43 = T4_RefSlice { f0: rt::non_null_field(_49), f1: _51 };
    _45 = f885_transfer(_43, _1, _44, _4, _3);
    _46 = rt::exact!(_1, usize, u16);
    _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().write(_46);
    _48 = rt::Int::add(_4, _3);
    _47 = rt::exact!(_48, usize, u16);
    _2.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().write(_47);
    return ();
}

/// `std::collections::btree_map::room::slide<std::string::String, boy_core::anarchy::Player>`
#[inline(always)]
pub unsafe fn f884_slide(mut _0: *mut u8, mut _1: usize, mut _2: usize, mut _3: usize, mut _4: usize) -> () {
    let mut _5: T4_RefSlice;
    let mut _6: T4_RefSlice;
    let mut _7: *mut u8;
    let mut _8: ();
    let mut _9: T96_generated_5515cc7a453fbe40;
    let mut _10: *mut u8;
    let mut _11: T4_RefSlice;
    let mut _12: ();
    let mut _13: T4_RefSlice;
    let mut _14: ();
    let mut _15: *mut u8;
    let mut _16: ();
    let mut _17: *mut u8;
    let mut _19: usize;
    _7 = _0;
    _8 = f294_move_start(_7, _1, 0usize);
    _10 = _0;
    _9 = f570_slots_mut(_10, 0usize, _3);
    _5 = _9.f0;
    _6 = _9.f1;
    _19 = _5.f1;
    _17 = _5.f0;
    _11 = T4_RefSlice { f0: rt::non_null_field(_17), f1: _19 };
    _12 = f822_slide_column(_11, _1, _2, _4);
    _19 = _6.f1;
    _17 = _6.f0;
    _13 = T4_RefSlice { f0: rt::non_null_field(_17), f1: _19 };
    _14 = f942_slide_column(_13, _1, _2, _4);
    _15 = _0;
    _16 = f294_move_start(_15, 0usize, _2);
    return ();
}

/// `std::collections::btree_map::room::transfer<boy_core::anarchy::Player>`
#[inline(always)]
pub unsafe fn f885_transfer(mut _0: T4_RefSlice, mut _1: usize, mut _2: T4_RefSlice, mut _3: usize, mut _4: usize) -> () {
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T4_RefSlice;
    let mut _8: T4_RefSlice;
    let mut _10: T4_RefSlice;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: T4_RefSlice;
    let mut _14: T4_RefSlice;
    let mut _15: T4_RefSlice;
    let mut _16: ();
    let mut _17: T96_generated_5515cc7a453fbe40;
    let mut _18: T96_generated_5515cc7a453fbe40;
    let mut _19: T96_generated_5515cc7a453fbe40;
    let mut _20: T96_generated_5515cc7a453fbe40;
    let mut _21: *mut u8;
    let mut _23: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
            _6 = (&raw mut storage).cast::<u8>();
            {
                let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
                _11 = (&raw mut storage).cast::<u8>();
                {
                    let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
                    _12 = (&raw mut storage).cast::<u8>();
                    _23 = _2.f1;
                    _21 = _2.f0;
                    _7 = T4_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _17 = f556_split_at(_7, _3);
                    _6.cast::<T96_generated_5515cc7a453fbe40>().write(_17);
                    _23 = _6.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
                    _21 = rt::non_null(_6.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
                    _8 = T4_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _18 = f556_split_at(_8, _4);
                    _5.cast::<T96_generated_5515cc7a453fbe40>().write(_18);
                    _23 = _0.f1;
                    _21 = _0.f0;
                    _13 = T4_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _19 = f556_split_at(_13, _1);
                    _12.cast::<T96_generated_5515cc7a453fbe40>().write(_19);
                    _23 = _12.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
                    _21 = rt::non_null(_12.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
                    _14 = T4_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _20 = f556_split_at(_14, _4);
                    _11.cast::<T96_generated_5515cc7a453fbe40>().write(_20);
                    _23 = _11.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                    _21 = rt::non_null(_11.cast::<*mut u8>().read());
                    _15 = T4_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _23 = _5.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                    _21 = rt::non_null(_5.cast::<*mut u8>().read());
                    _10 = T4_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _16 = f943_move_column(_10, _15);
                }
            }
        }
    }
    return ();
}

/// `std::collections::btree_map::search::search_along<std::string::String, u64, std::collections::ord_key::Key<non_null, std::collections::ord_key::ByOrd>, impl std::collections::ord_key::impl-Sought-K-for-Key-K-O<std::string::String, std::collections::ord_key::ByOrd, impl std::collections::ord_key::impl-Order-K-for-ByOrd<std::string::String, impl std::string::impl-Ord-for-String>>>`
#[inline(always)]
pub unsafe fn f886_search_along(mut _0: *mut u8, mut _1: T33_Trend, mut _2: usize, mut _3: T90_Box) -> T165_Result {
    let mut _4: T165_Result;
    let mut _5: T4_RefSlice;
    let mut _6: T4_RefSlice;
    let mut _7: *mut u8;
    let mut _9: usize;
    _6 = f512_keys(_0);
    _9 = _6.f1;
    _7 = _6.f0;
    _5 = T4_RefSlice { f0: rt::non_null_field(_7), f1: _9 };
    _4 = f627_follow(_5, _1, _2, _3);
    return _4;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::with_capacity<std::string::String, u64>`
#[inline]
pub unsafe fn f887_with_capacity(mut _0: usize) -> T29_Row {
    let mut _1: T29_Row;
    let mut _2: u16;
    let mut _3: *mut u8;
    let mut _4: T30_Block;
    let mut _5: u16;
    let mut _6: usize;
    let mut _7: *mut u8;
    let mut _8: T30_Block;
    {
        let mut storage = core::mem::MaybeUninit::<T30_Block>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        _2 = f817_checked(_0);
        _4 = f944_new(_0);
        _3.cast::<T30_Block>().write(_4);
        _7 = _3;
        _6 = f578_shortcut(_7, 0usize, _0);
        _5 = rt::exact!(_6, usize, u16);
        _8 = _3.cast::<T30_Block>().read();
        _1 = T29_Row { f0: _8, f1: 0u16, f2: 0u16, f3: _2, f4: _5 };
    }
    return _1;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::move_tail<std::string::String, u64>`
#[inline(never)]
pub unsafe fn f888_move_tail(mut _0: *mut u8, mut _1: usize, mut _2: *mut u8) -> () {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: T4_RefSlice;
    let mut _6: T4_RefSlice;
    let mut _7: T4_RefSlice;
    let mut _8: T4_RefSlice;
    let mut _9: T95_generated_5515cc7a453fbe40;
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
    let mut _20: T96_generated_5515cc7a453fbe40;
    let mut _22: *mut u8;
    let mut _23: usize;
    let mut _24: usize;
    let mut _25: usize;
    let mut _26: u16;
    let mut _27: u16;
    let mut _28: u16;
    let mut _29: T96_generated_5515cc7a453fbe40;
    let mut _31: *mut u8;
    let mut _32: usize;
    let mut _33: usize;
    let mut _34: usize;
    let mut _35: u16;
    let mut _36: u16;
    let mut _37: u16;
    let mut _39: T4_RefSlice;
    let mut _40: T4_RefSlice;
    let mut _41: ();
    let mut _43: T4_RefSlice;
    let mut _44: T4_RefSlice;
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
    _9 = T95_generated_5515cc7a453fbe40 { f0: _10, f1: _12 };
    _3 = _9.f0;
    _4 = _9.f1;
    _15 = _2;
    _16 = _2.wrapping_add(const { rt::pick(6, 10) });
    _17 = _2.wrapping_add(const { rt::pick(8, 12) });
    _18 = _2.wrapping_add(const { rt::pick(10, 14) });
    _19 = f945_reserve(_15, _16, _17, _18, _4, _3);
    _26 = _0.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _23 = _26 as usize;
    _27 = _0.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _24 = _27 as usize;
    _28 = _0.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _25 = _28 as usize;
    _22 = _0;
    _20 = f548_slots_mut_by(_22, _23, _24, _25);
    _5 = _20.f0;
    _6 = _20.f1;
    _35 = _2.wrapping_add(const { rt::pick(6, 10) }).cast::<u16>().read();
    _32 = _35 as usize;
    _36 = _2.wrapping_add(const { rt::pick(8, 12) }).cast::<u16>().read();
    _33 = _36 as usize;
    _37 = _2.wrapping_add(const { rt::pick(10, 14) }).cast::<u16>().read();
    _34 = _37 as usize;
    _31 = _2;
    _29 = f548_slots_mut_by(_31, _32, _33, _34);
    _7 = _29.f0;
    _8 = _29.f1;
    _51 = _7.f1;
    _49 = _7.f0;
    _40 = T4_RefSlice { f0: rt::non_null_field(_49), f1: _51 };
    _51 = _5.f1;
    _49 = _5.f0;
    _39 = T4_RefSlice { f0: rt::non_null_field(_49), f1: _51 };
    _41 = f748_transfer(_39, _1, _40, _4, _3);
    _51 = _8.f1;
    _49 = _8.f0;
    _44 = T4_RefSlice { f0: rt::non_null_field(_49), f1: _51 };
    _51 = _6.f1;
    _49 = _6.f0;
    _43 = T4_RefSlice { f0: rt::non_null_field(_49), f1: _51 };
    _45 = f894_transfer(_43, _1, _44, _4, _3);
    _46 = rt::exact!(_1, usize, u16);
    _0.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().write(_46);
    _48 = rt::Int::add(_4, _3);
    _47 = rt::exact!(_48, usize, u16);
    _2.wrapping_add(const { rt::pick(4, 8) }).cast::<u16>().write(_47);
    return ();
}

/// `std::collections::btree_map::room::slide<std::string::String, u64>`
#[inline(always)]
pub unsafe fn f893_slide(mut _0: *mut u8, mut _1: usize, mut _2: usize, mut _3: usize, mut _4: usize) -> () {
    let mut _5: T4_RefSlice;
    let mut _6: T4_RefSlice;
    let mut _7: *mut u8;
    let mut _8: ();
    let mut _9: T96_generated_5515cc7a453fbe40;
    let mut _10: *mut u8;
    let mut _11: T4_RefSlice;
    let mut _12: ();
    let mut _13: T4_RefSlice;
    let mut _14: ();
    let mut _15: *mut u8;
    let mut _16: ();
    let mut _17: *mut u8;
    let mut _19: usize;
    _7 = _0;
    _8 = f294_move_start(_7, _1, 0usize);
    _10 = _0;
    _9 = f581_slots_mut(_10, 0usize, _3);
    _5 = _9.f0;
    _6 = _9.f1;
    _19 = _5.f1;
    _17 = _5.f0;
    _11 = T4_RefSlice { f0: rt::non_null_field(_17), f1: _19 };
    _12 = f822_slide_column(_11, _1, _2, _4);
    _19 = _6.f1;
    _17 = _6.f0;
    _13 = T4_RefSlice { f0: rt::non_null_field(_17), f1: _19 };
    _14 = f948_slide_column(_13, _1, _2, _4);
    _15 = _0;
    _16 = f294_move_start(_15, 0usize, _2);
    return ();
}

/// `std::collections::btree_map::room::transfer<u64>`
#[inline(always)]
pub unsafe fn f894_transfer(mut _0: T4_RefSlice, mut _1: usize, mut _2: T4_RefSlice, mut _3: usize, mut _4: usize) -> () {
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T4_RefSlice;
    let mut _8: T4_RefSlice;
    let mut _10: T4_RefSlice;
    let mut _11: *mut u8;
    let mut _12: *mut u8;
    let mut _13: T4_RefSlice;
    let mut _14: T4_RefSlice;
    let mut _15: T4_RefSlice;
    let mut _16: ();
    let mut _17: T96_generated_5515cc7a453fbe40;
    let mut _18: T96_generated_5515cc7a453fbe40;
    let mut _19: T96_generated_5515cc7a453fbe40;
    let mut _20: T96_generated_5515cc7a453fbe40;
    let mut _21: *mut u8;
    let mut _23: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
        _5 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
            _6 = (&raw mut storage).cast::<u8>();
            {
                let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
                _11 = (&raw mut storage).cast::<u8>();
                {
                    let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
                    _12 = (&raw mut storage).cast::<u8>();
                    _23 = _2.f1;
                    _21 = _2.f0;
                    _7 = T4_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _17 = f611_split_at(_7, _3);
                    _6.cast::<T96_generated_5515cc7a453fbe40>().write(_17);
                    _23 = _6.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
                    _21 = rt::non_null(_6.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
                    _8 = T4_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _18 = f611_split_at(_8, _4);
                    _5.cast::<T96_generated_5515cc7a453fbe40>().write(_18);
                    _23 = _0.f1;
                    _21 = _0.f0;
                    _13 = T4_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _19 = f611_split_at(_13, _1);
                    _12.cast::<T96_generated_5515cc7a453fbe40>().write(_19);
                    _23 = _12.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
                    _21 = rt::non_null(_12.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
                    _14 = T4_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _20 = f611_split_at(_14, _4);
                    _11.cast::<T96_generated_5515cc7a453fbe40>().write(_20);
                    _23 = _11.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                    _21 = rt::non_null(_11.cast::<*mut u8>().read());
                    _15 = T4_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _23 = _5.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
                    _21 = rt::non_null(_5.cast::<*mut u8>().read());
                    _10 = T4_RefSlice { f0: rt::non_null_field(_21), f1: _23 };
                    _16 = f949_move_column(_10, _15);
                }
            }
        }
    }
    return ();
}

/// `std::collections::btree_map::shifting::close<std::string::String, boy_core::input::Change>`
#[inline(always)]
pub unsafe fn f895_close(mut _0: T4_RefSlice, mut _1: T4_RefSlice, mut _2: usize, mut _3: usize) -> () {
    let mut _4: bool;
    let mut _5: usize;
    let mut _6: bool;
    let mut _7: bool;
    let mut _8: bool;
    let mut _9: bool;
    let mut _10: bool;
    let mut _11: usize;
    let mut _12: usize;
    let mut _13: T4_RefSlice;
    let mut _14: T4_RefSlice;
    let mut _15: ();
    let mut _16: T4_RefSlice;
    let mut _17: ();
    let mut _18: bool;
    let mut _20: T4_RefSlice;
    let mut _21: T4_RefSlice;
    let mut _22: ();
    let mut _23: *mut u8;
    let mut _25: usize;
    'b0: {
        'b1: {
            _6 = f506_is_light();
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
            _13 = T4_RefSlice { f0: rt::non_null_field(_23), f1: _25 };
            _12 = f97_len(_13);
            _11 = rt::Int::sub(_12, _2);
            _10 = _11 > 16usize;
            if _10 {
            } else {
                break 'b5;
            }
            _25 = _0.f1;
            _23 = _0.f0;
            _14 = T4_RefSlice { f0: rt::non_null_field(_23), f1: _25 };
            _15 = f759_lower_chunks(_14, _2);
            _25 = _1.f1;
            _23 = _1.f0;
            _16 = T4_RefSlice { f0: rt::non_null_field(_23), f1: _25 };
            _17 = f950_lower_chunks(_16, _2);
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
    _21 = T4_RefSlice { f0: rt::non_null_field(_23), f1: _25 };
    _25 = _0.f1;
    _23 = _0.f0;
    _20 = T4_RefSlice { f0: rt::non_null_field(_23), f1: _25 };
    _22 = f675_lower(_20, _21, _5, _2, _3);
    return ();
}

/// `std::collections::btree_map::block::impl-Block-K-V-2::slots<std::string::String, boy_core::input::Change>`
#[inline(always)]
pub unsafe fn f896_slots(mut _0: *mut u8, mut _1: usize, mut _2: usize, mut _3: usize) -> T96_generated_5515cc7a453fbe40 {
    let mut _4: T96_generated_5515cc7a453fbe40;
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
    let mut _25: T4_RefSlice;
    let mut _26: T4_RefSlice;
    let mut _27: *mut u8;
    let mut _28: T4_RefSlice;
    let mut _29: T4_RefSlice;
    let mut _30: *mut u8;
    let mut _31: *mut u8;
    let mut _33: usize;
    _11 = size_of::<T126_Slot>();
    _12 = size_of::<T132_Slot>();
    _13 = rt::non_null(_0.cast::<*mut u8>().read());
    _5 = _13;
    _14 = align_of::<T12_String>();
    _15 = align_of::<T19_Change>();
    _6 = f384_alignment(_14, _15);
    _17 = _5.addr();
    _16 = f385_usable(_17, _2, _6);
    _7 = _5.with_addr(_16);
    _18 = size_of::<T12_String>();
    _19 = size_of::<T19_Change>();
    _20 = align_of::<T19_Change>();
    _8 = f386_distance_by(_3, _1, _2, _18, _19, _20);
    _21 = _7;
    _24 = _7;
    _23 = _24.addr();
    _22 = rt::Int::add(_23, _8);
    _9 = _21.with_addr(_22);
    _10 = rt::Int::sub(_2, _1);
    _27 = _7;
    _26 = f377_from_raw_parts(_27, _10);
    _33 = _26.f1;
    _31 = _26.f0;
    _25 = T4_RefSlice { f0: rt::non_null_field(_31), f1: _33 };
    _30 = _9;
    _29 = f377_from_raw_parts(_30, _10);
    _33 = _29.f1;
    _31 = _29.f0;
    _28 = T4_RefSlice { f0: rt::non_null_field(_31), f1: _33 };
    _4 = T96_generated_5515cc7a453fbe40 { f0: _25, f1: _28 };
    return _4;
}

/// `alloc::alloc::checked_size<std::collections::btree_map::node::Node<std::string::String, boy_core::input::Change>>`
/// `alloc::alloc::checked_size<std::collections::btree_map::node::Node<std::string::String, boy_core::anarchy::Player>>`
/// `alloc::alloc::checked_size<std::collections::btree_map::node::Node<std::string::String, u64>>`
pub unsafe fn f897_checked_size(mut _0: usize) -> usize {
    let mut _1: usize;
    let mut _2: bool;
    let mut _3: usize;
    let mut _4: T140_generated_7f443bcd057b90f4;
    let mut _5: usize;
    _3 = f952_max_count();
    _2 = _0 > _3;
    if _2 {
        _4 = f307_out_of_memory();
        rt::unreachable();
    }
    _5 = size_of::<T28_Node>();
    _1 = rt::Int::mul(_0, _5);
    return _1;
}

/// `core::ptr::copy_nonoverlapping<std::collections::btree_map::node::Node<std::string::String, boy_core::input::Change>>`
/// `core::ptr::copy_nonoverlapping<std::collections::btree_map::node::Node<std::string::String, boy_core::anarchy::Player>>`
/// `core::ptr::copy_nonoverlapping<std::collections::btree_map::node::Node<std::string::String, u64>>`
#[inline]
pub unsafe fn f898_copy_nonoverlapping(mut _0: *mut u8, mut _1: *mut u8, mut _2: usize) -> () {
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: ();
    _4 = size_of::<T28_Node>();
    _3 = rt::Int::mul(_2, _4);
    _5 = rt::copy_bytes_nonoverlapping(_0, _1, _3);
    return ();
}

/// `core::slice::slots::move_within<std::string::String>`
#[inline]
pub unsafe fn f899_move_within(mut _0: T4_RefSlice, mut _1: usize, mut _2: usize, mut _3: usize) -> () {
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
    _5 = size_of::<T126_Slot>();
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

/// `core::slice::slots::move_within<boy_core::input::Change>`
#[inline]
pub unsafe fn f900_move_within(mut _0: T4_RefSlice, mut _1: usize, mut _2: usize, mut _3: usize) -> () {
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
    _5 = size_of::<T132_Slot>();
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

/// `core::slice::slots::move_from<std::string::String>`
#[inline]
pub unsafe fn f901_move_from(mut _0: T4_RefSlice, mut _1: T4_RefSlice) -> () {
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
    _8 = size_of::<T126_Slot>();
    _7 = rt::Int::mul(_4, _8);
    _9 = rt::copy_bytes_nonoverlapping(_6, _5, _7);
    return ();
}

/// `core::slice::element<core::slot::Slot<boy_core::input::Change>>`
#[inline]
pub unsafe fn f902_element(mut _0: *mut u8, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: usize;
    let mut _8: *mut u8;
    _3 = _0;
    _5 = _3.addr();
    _7 = size_of::<T132_Slot>();
    _6 = rt::Int::mul(_1, _7);
    _4 = rt::Int::add(_5, _6);
    _8 = _3.with_addr(_4);
    _2 = _8;
    return _2;
}

/// `core::slice::slots::move_from<boy_core::input::Change>`
#[inline]
pub unsafe fn f903_move_from(mut _0: T4_RefSlice, mut _1: T4_RefSlice) -> () {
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
    _8 = size_of::<T132_Slot>();
    _7 = rt::Int::mul(_4, _8);
    _9 = rt::copy_bytes_nonoverlapping(_6, _5, _7);
    return ();
}

/// `core::slice::arrays::chunk_at_mut<core::slot::Slot<std::string::String>, 1>`
#[inline]
pub unsafe fn f904_chunk_at_mut(mut _0: T4_RefSlice, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T4_RefSlice;
    let mut _7: T4_RefSlice;
    let mut _8: usize;
    let mut _9: T4_RefSlice;
    let mut _10: T96_generated_5515cc7a453fbe40;
    let mut _11: T96_generated_5515cc7a453fbe40;
    let mut _12: *mut u8;
    let mut _14: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
            _4 = (&raw mut storage).cast::<u8>();
            _14 = _0.f1;
            _12 = _0.f0;
            _5 = T4_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _10 = f553_split_at(_5, _1);
            _4.cast::<T96_generated_5515cc7a453fbe40>().write(_10);
            _8 = 1usize;
            _14 = _4.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
            _12 = rt::non_null(_4.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
            _7 = T4_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _11 = f553_split_at(_7, _8);
            _3.cast::<T96_generated_5515cc7a453fbe40>().write(_11);
            _14 = _3.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
            _12 = rt::non_null(_3.cast::<*mut u8>().read());
            _9 = T4_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _2 = f733_to_mut_array(_9);
        }
    }
    return _2;
}

/// `std::collections::btree_map::shifting::take_all<std::string::String, 1>`
#[inline(always)]
pub unsafe fn f905_take_all(mut _0: *mut u8) -> [T126_Slot; 1] {
    let mut _1: [T126_Slot; 1];
    let mut _2: *mut u8;
    _2 = _0;
    _1 = _2.cast::<[T126_Slot; 1]>().read();
    return _1;
}

/// `core::ops::impl-Drop-for-T-N::drop<core::slot::Slot<std::string::String>, 1, impl core::slot::impl-Drop-for-Slot-T<std::string::String>>`
pub unsafe fn f906_drop(mut _0: *mut u8) -> () {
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
    _3 = size_of::<T126_Slot>();
    _4 = 1usize;
    _6 = f278_drops_nothing();
    if _6 {
        return ();
    }
    'b0: {
        'l1: loop {
            _7 = _4 != 0usize;
            if _7 {
                _14 = _2;
                _8 = f88_drop(_14);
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

/// `core::slice::arrays::chunk_at_mut<core::slot::Slot<boy_core::input::Change>, 1>`
#[inline]
pub unsafe fn f907_chunk_at_mut(mut _0: T4_RefSlice, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T4_RefSlice;
    let mut _7: T4_RefSlice;
    let mut _8: usize;
    let mut _9: T4_RefSlice;
    let mut _10: T96_generated_5515cc7a453fbe40;
    let mut _11: T96_generated_5515cc7a453fbe40;
    let mut _12: *mut u8;
    let mut _14: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
            _4 = (&raw mut storage).cast::<u8>();
            _14 = _0.f1;
            _12 = _0.f0;
            _5 = T4_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _10 = f826_split_at_mut(_5, _1);
            _4.cast::<T96_generated_5515cc7a453fbe40>().write(_10);
            _8 = 1usize;
            _14 = _4.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
            _12 = rt::non_null(_4.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
            _7 = T4_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _11 = f826_split_at_mut(_7, _8);
            _3.cast::<T96_generated_5515cc7a453fbe40>().write(_11);
            _14 = _3.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
            _12 = rt::non_null(_3.cast::<*mut u8>().read());
            _9 = T4_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _2 = f733_to_mut_array(_9);
        }
    }
    return _2;
}

/// `std::collections::btree_map::shifting::take_all<boy_core::input::Change, 1>`
#[inline(always)]
pub unsafe fn f908_take_all(mut _0: *mut u8) -> [T132_Slot; 1] {
    let mut _1: [T132_Slot; 1];
    let mut _2: *mut u8;
    _2 = _0;
    _1 = _2.cast::<[T132_Slot; 1]>().read();
    return _1;
}

/// `core::ops::impl-Drop-for-T-N::drop<core::slot::Slot<boy_core::input::Change>, 1, impl core::slot::impl-Drop-for-Slot-T<boy_core::input::Change>>`
pub unsafe fn f909_drop(mut _0: *mut u8) -> () {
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
    _3 = size_of::<T132_Slot>();
    _4 = 1usize;
    _6 = f278_drops_nothing();
    if _6 {
        return ();
    }
    'b0: {
        'l1: loop {
            _7 = _4 != 0usize;
            if _7 {
                _14 = _2;
                _8 = f88_drop(_14);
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

/// `std::collections::ord_key::against<std::string::String, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<std::string::String, impl std::string::impl-Ord-for-String>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<std::string::String, impl std::string::impl-Ord-for-String>>`
#[inline]
pub unsafe fn f914_against(mut _0: *mut u8, mut _1: *mut u8) -> T205_Ordering {
    let mut _2: T205_Ordering;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    _3 = _0;
    _4 = f405_get(_1);
    _2 = f956_cmp_at(_3, _4);
    return _2;
}

/// `std::collections::btree_map::search::quarter<std::string::String, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<std::string::String, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<std::string::String, impl std::string::impl-Ord-for-String>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<std::string::String, impl std::string::impl-Ord-for-String>>>`
#[inline(always)]
pub unsafe fn f915_quarter(mut _0: T4_RefSlice, mut _1: usize, mut _2: usize, mut _3: T30_Block) -> usize {
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: usize;
    let mut _7: T4_RefSlice;
    let mut _8: usize;
    let mut _9: T4_RefSlice;
    let mut _10: usize;
    let mut _11: usize;
    let mut _12: T4_RefSlice;
    let mut _13: usize;
    let mut _14: usize;
    let mut _15: *mut u8;
    let mut _17: usize;
    _17 = _0.f1;
    _15 = _0.f0;
    _7 = T4_RefSlice { f0: rt::non_null_field(_15), f1: _17 };
    _8 = rt::Int::add(_1, _2);
    _5 = f916_pick(_7, _1, _8, _3);
    _17 = _0.f1;
    _15 = _0.f0;
    _9 = T4_RefSlice { f0: rt::non_null_field(_15), f1: _17 };
    _11 = rt::Int::mul(2usize, _2);
    _10 = rt::Int::add(_1, _11);
    _6 = f916_pick(_9, _5, _10, _3);
    _17 = _0.f1;
    _15 = _0.f0;
    _12 = T4_RefSlice { f0: rt::non_null_field(_15), f1: _17 };
    _14 = rt::Int::mul(3usize, _2);
    _13 = rt::Int::add(_1, _14);
    _4 = f916_pick(_12, _6, _13, _3);
    return _4;
}

/// `std::collections::btree_map::search::pick<std::string::String, std::collections::ord_key::Query<non_null>, impl std::collections::ord_key::impl-Sought-K-for-Query-Q<std::string::String, non_null, impl std::collections::ord_key::impl-OrdQuery-for-q-T<std::string::String, impl std::string::impl-Ord-for-String>, impl std::collections::ord_key::impl-OrdKey-q-T-for-T<std::string::String, impl std::string::impl-Ord-for-String>>>`
#[inline(always)]
pub unsafe fn f916_pick(mut _0: T4_RefSlice, mut _1: usize, mut _2: usize, mut _3: T30_Block) -> usize {
    let mut _4: usize;
    let mut _5: bool;
    let mut _6: T205_Ordering;
    let mut _7: T4_RefSlice;
    let mut _8: *mut u8;
    let mut _10: usize;
    _10 = _0.f1;
    _8 = _0.f0;
    _7 = T4_RefSlice { f0: rt::non_null_field(_8), f1: _10 };
    _6 = f757_probe(_7, _2, _3);
    _5 = f790_is_lt(_6);
    if _5 {
        _4 = _1;
    } else {
        _4 = _2;
    }
    return _4;
}

/// `core::slice::arrays::chunk_at_mut<core::slot::Slot<u64>, 16>`
#[inline]
pub unsafe fn f917_chunk_at_mut(mut _0: T4_RefSlice, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T4_RefSlice;
    let mut _7: T4_RefSlice;
    let mut _8: usize;
    let mut _9: T4_RefSlice;
    let mut _10: T96_generated_5515cc7a453fbe40;
    let mut _11: T96_generated_5515cc7a453fbe40;
    let mut _12: *mut u8;
    let mut _14: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
            _4 = (&raw mut storage).cast::<u8>();
            _14 = _0.f1;
            _12 = _0.f0;
            _5 = T4_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _10 = f611_split_at(_5, _1);
            _4.cast::<T96_generated_5515cc7a453fbe40>().write(_10);
            _8 = 16usize;
            _14 = _4.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
            _12 = rt::non_null(_4.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
            _7 = T4_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _11 = f611_split_at(_7, _8);
            _3.cast::<T96_generated_5515cc7a453fbe40>().write(_11);
            _14 = _3.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
            _12 = rt::non_null(_3.cast::<*mut u8>().read());
            _9 = T4_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _2 = f733_to_mut_array(_9);
        }
    }
    return _2;
}

/// `std::collections::btree_map::shifting::take_all<u64, 16>`
#[inline(always)]
pub unsafe fn f918_take_all(mut _0: *mut u8) -> [T181_Slot; 16] {
    let mut _1: [T181_Slot; 16];
    let mut _2: *mut u8;
    _2 = _0;
    _1 = _2.cast::<[T181_Slot; 16]>().read();
    return _1;
}

/// `core::ops::impl-Drop-for-T-N::drop<core::slot::Slot<u64>, 16, impl core::slot::impl-Drop-for-Slot-T<u64>>`
pub unsafe fn f919_drop(mut _0: *mut u8) -> () {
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
    _3 = size_of::<T181_Slot>();
    _4 = 16usize;
    _6 = f278_drops_nothing();
    if _6 {
        return ();
    }
    'b0: {
        'l1: loop {
            _7 = _4 != 0usize;
            if _7 {
                _14 = _2;
                _8 = f88_drop(_14);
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

/// `core::slice::arrays::chunk_at_mut<core::slot::Slot<u64>, 1>`
#[inline]
pub unsafe fn f920_chunk_at_mut(mut _0: T4_RefSlice, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T4_RefSlice;
    let mut _7: T4_RefSlice;
    let mut _8: usize;
    let mut _9: T4_RefSlice;
    let mut _10: T96_generated_5515cc7a453fbe40;
    let mut _11: T96_generated_5515cc7a453fbe40;
    let mut _12: *mut u8;
    let mut _14: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
            _4 = (&raw mut storage).cast::<u8>();
            _14 = _0.f1;
            _12 = _0.f0;
            _5 = T4_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _10 = f611_split_at(_5, _1);
            _4.cast::<T96_generated_5515cc7a453fbe40>().write(_10);
            _8 = 1usize;
            _14 = _4.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
            _12 = rt::non_null(_4.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
            _7 = T4_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _11 = f611_split_at(_7, _8);
            _3.cast::<T96_generated_5515cc7a453fbe40>().write(_11);
            _14 = _3.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
            _12 = rt::non_null(_3.cast::<*mut u8>().read());
            _9 = T4_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _2 = f733_to_mut_array(_9);
        }
    }
    return _2;
}

/// `std::collections::btree_map::shifting::take_all<u64, 1>`
#[inline(always)]
pub unsafe fn f921_take_all(mut _0: *mut u8) -> [T181_Slot; 1] {
    let mut _1: [T181_Slot; 1];
    let mut _2: *mut u8;
    _2 = _0;
    _1 = _2.cast::<[T181_Slot; 1]>().read();
    return _1;
}

/// `core::ops::impl-Drop-for-T-N::drop<core::slot::Slot<u64>, 1, impl core::slot::impl-Drop-for-Slot-T<u64>>`
pub unsafe fn f922_drop(mut _0: *mut u8) -> () {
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
    _3 = size_of::<T181_Slot>();
    _4 = 1usize;
    _6 = f278_drops_nothing();
    if _6 {
        return ();
    }
    'b0: {
        'l1: loop {
            _7 = _4 != 0usize;
            if _7 {
                _14 = _2;
                _8 = f88_drop(_14);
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
pub unsafe fn f923_move_from(mut _0: T4_RefSlice, mut _1: T4_RefSlice) -> () {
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
    _8 = size_of::<T181_Slot>();
    _7 = rt::Int::mul(_4, _8);
    _9 = rt::copy_bytes_nonoverlapping(_6, _5, _7);
    return ();
}

/// `std::collections::btree_map::node::impl-Node-K-V-2::merge<std::string::String, u64, impl std::string::String::impl-Drop, impl core::ops::impl-Drop-for-T<u64>>`
pub unsafe fn f925_merge(mut _0: *mut u8, mut _1: T145_generated_5515cc7a453fbe40, mut _2: T28_Node) -> () {
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T29_Row;
    let mut _6: T8_Vec;
    let mut _8: *mut u8;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _11: T145_generated_5515cc7a453fbe40;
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
        let mut storage = core::mem::MaybeUninit::<T29_Row>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T8_Vec>::uninit();
            _4 = (&raw mut storage).cast::<u8>();
            _5 = _2.f0;
            _3.cast::<T29_Row>().write(_5);
            _6 = _2.f1;
            _4.cast::<T8_Vec>().write(_6);
            _10 = _0;
            _9 = f201_len(_10);
            _11 = _1;
            _8 = _0;
            _12 = f639_insert_seldom(_8, _9, _11);
            _15 = _3;
            _14 = _0;
            _16 = f962_append(_14, _15);
            _19 = _4;
            _18 = _0.wrapping_add(const { rt::pick(12, 16) });
            _20 = f737_append(_18, _19);
            _21 = _4;
            _25 = f486_drop(_21);
            _21 = _3;
            _25 = f484_drop(_21);
        }
    }
    return ();
}

/// `core::slice::arrays::chunk_at_mut<core::slot::Slot<boy_core::anarchy::Player>, 16>`
#[inline]
pub unsafe fn f926_chunk_at_mut(mut _0: T4_RefSlice, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T4_RefSlice;
    let mut _7: T4_RefSlice;
    let mut _8: usize;
    let mut _9: T4_RefSlice;
    let mut _10: T96_generated_5515cc7a453fbe40;
    let mut _11: T96_generated_5515cc7a453fbe40;
    let mut _12: *mut u8;
    let mut _14: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
            _4 = (&raw mut storage).cast::<u8>();
            _14 = _0.f1;
            _12 = _0.f0;
            _5 = T4_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _10 = f556_split_at(_5, _1);
            _4.cast::<T96_generated_5515cc7a453fbe40>().write(_10);
            _8 = 16usize;
            _14 = _4.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
            _12 = rt::non_null(_4.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
            _7 = T4_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _11 = f556_split_at(_7, _8);
            _3.cast::<T96_generated_5515cc7a453fbe40>().write(_11);
            _14 = _3.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
            _12 = rt::non_null(_3.cast::<*mut u8>().read());
            _9 = T4_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _2 = f733_to_mut_array(_9);
        }
    }
    return _2;
}

/// `std::collections::btree_map::shifting::take_all<boy_core::anarchy::Player, 16>`
#[inline(always)]
pub unsafe fn f927_take_all(mut _0: *mut u8) -> [T178_Slot; 16] {
    let mut _1: [T178_Slot; 16];
    let mut _2: *mut u8;
    _2 = _0;
    _1 = _2.cast::<[T178_Slot; 16]>().read();
    return _1;
}

/// `core::ops::impl-Drop-for-T-N::drop<core::slot::Slot<boy_core::anarchy::Player>, 16, impl core::slot::impl-Drop-for-Slot-T<boy_core::anarchy::Player>>`
pub unsafe fn f928_drop(mut _0: *mut u8) -> () {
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
    _3 = size_of::<T178_Slot>();
    _4 = 16usize;
    _6 = f278_drops_nothing();
    if _6 {
        return ();
    }
    'b0: {
        'l1: loop {
            _7 = _4 != 0usize;
            if _7 {
                _14 = _2;
                _8 = f88_drop(_14);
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

/// `core::slice::arrays::chunk_at_mut<core::slot::Slot<boy_core::anarchy::Player>, 1>`
#[inline]
pub unsafe fn f929_chunk_at_mut(mut _0: T4_RefSlice, mut _1: usize) -> *mut u8 {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T4_RefSlice;
    let mut _7: T4_RefSlice;
    let mut _8: usize;
    let mut _9: T4_RefSlice;
    let mut _10: T96_generated_5515cc7a453fbe40;
    let mut _11: T96_generated_5515cc7a453fbe40;
    let mut _12: *mut u8;
    let mut _14: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T96_generated_5515cc7a453fbe40>::uninit();
            _4 = (&raw mut storage).cast::<u8>();
            _14 = _0.f1;
            _12 = _0.f0;
            _5 = T4_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _10 = f556_split_at(_5, _1);
            _4.cast::<T96_generated_5515cc7a453fbe40>().write(_10);
            _8 = 1usize;
            _14 = _4.wrapping_add(const { rt::pick(12, 24) }).cast::<usize>().read();
            _12 = rt::non_null(_4.wrapping_add(const { rt::pick(8, 16) }).cast::<*mut u8>().read());
            _7 = T4_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _11 = f556_split_at(_7, _8);
            _3.cast::<T96_generated_5515cc7a453fbe40>().write(_11);
            _14 = _3.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
            _12 = rt::non_null(_3.cast::<*mut u8>().read());
            _9 = T4_RefSlice { f0: rt::non_null_field(_12), f1: _14 };
            _2 = f733_to_mut_array(_9);
        }
    }
    return _2;
}

/// `std::collections::btree_map::shifting::take_all<boy_core::anarchy::Player, 1>`
#[inline(always)]
pub unsafe fn f930_take_all(mut _0: *mut u8) -> [T178_Slot; 1] {
    let mut _1: [T178_Slot; 1];
    let mut _2: *mut u8;
    _2 = _0;
    _1 = _2.cast::<[T178_Slot; 1]>().read();
    return _1;
}

/// `core::ops::impl-Drop-for-T-N::drop<core::slot::Slot<boy_core::anarchy::Player>, 1, impl core::slot::impl-Drop-for-Slot-T<boy_core::anarchy::Player>>`
pub unsafe fn f931_drop(mut _0: *mut u8) -> () {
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
    _3 = size_of::<T178_Slot>();
    _4 = 1usize;
    _6 = f278_drops_nothing();
    if _6 {
        return ();
    }
    'b0: {
        'l1: loop {
            _7 = _4 != 0usize;
            if _7 {
                _14 = _2;
                _8 = f88_drop(_14);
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

/// `core::slice::slots::move_from<boy_core::anarchy::Player>`
#[inline]
pub unsafe fn f932_move_from(mut _0: T4_RefSlice, mut _1: T4_RefSlice) -> () {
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
    _8 = size_of::<T178_Slot>();
    _7 = rt::Int::mul(_4, _8);
    _9 = rt::copy_bytes_nonoverlapping(_6, _5, _7);
    return ();
}

/// `std::collections::btree_map::node::impl-Node-K-V-2::merge<std::string::String, boy_core::anarchy::Player, impl std::string::String::impl-Drop, impl boy_core::anarchy::Player::impl-Drop>`
pub unsafe fn f934_merge(mut _0: *mut u8, mut _1: T60_generated_5515cc7a453fbe40, mut _2: T28_Node) -> () {
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: T29_Row;
    let mut _6: T8_Vec;
    let mut _8: *mut u8;
    let mut _9: usize;
    let mut _10: *mut u8;
    let mut _11: T60_generated_5515cc7a453fbe40;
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
        let mut storage = core::mem::MaybeUninit::<T29_Row>::uninit();
        _3 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T8_Vec>::uninit();
            _4 = (&raw mut storage).cast::<u8>();
            _5 = _2.f0;
            _3.cast::<T29_Row>().write(_5);
            _6 = _2.f1;
            _4.cast::<T8_Vec>().write(_6);
            _10 = _0;
            _9 = f201_len(_10);
            _11 = _1;
            _8 = _0;
            _12 = f629_insert_seldom(_8, _9, _11);
            _15 = _3;
            _14 = _0;
            _16 = f969_append(_14, _15);
            _19 = _4;
            _18 = _0.wrapping_add(const { rt::pick(12, 16) });
            _20 = f737_append(_18, _19);
            _21 = _4;
            _25 = f478_drop(_21);
            _21 = _3;
            _25 = f476_drop(_21);
        }
    }
    return ();
}

/// `std::string::impl-Ord-for-String::cmp`
#[inline]
pub unsafe fn f935_cmp(mut _0: *mut u8, mut _1: *mut u8) -> T205_Ordering {
    let mut _2: T205_Ordering;
    let mut _3: T3_RefStr;
    let mut _4: T3_RefStr;
    let mut _5: *mut u8;
    let mut _6: *mut u8;
    let mut _7: T3_RefStr;
    {
        let mut storage = core::mem::MaybeUninit::<T3_RefStr>::uninit();
        _6 = (&raw mut storage).cast::<u8>();
        _3 = f105_as_str(_0);
        _7 = f105_as_str(_1);
        _6.cast::<T3_RefStr>().write(_7);
        _5 = _6;
        _4 = _5.cast::<T3_RefStr>().read();
        _2 = f971_cmp(_3, _4);
    }
    return _2;
}

#[cfg(target_pointer_width = "32")]
pub use self::f602_size_of as f936_size_of;
#[cfg(target_pointer_width = "64")]
/// `core::mem::size_of<core::option::Option<std::string::String>>`
#[inline]
pub unsafe fn f936_size_of() -> usize {
    let mut _0: usize;
    _0 = size_of::<T115_Option>();
    return _0;
}

/// `core::mem::size_of<core::option::Option<core::option::Option<std::string::String>>>`
#[inline]
pub unsafe fn f937_size_of() -> usize {
    let mut _0: usize;
    _0 = size_of::<T225_Option>();
    return _0;
}

/// `std::collections::btree_map::block::impl-Block-K-V::new<std::string::String, boy_core::anarchy::Player>`
#[inline]
pub unsafe fn f938_new(mut _0: usize) -> T30_Block {
    let mut _1: T30_Block;
    let mut _2: T30_Block;
    let mut _3: bool;
    let mut _4: T202_generated_5515cc7a453fbe40;
    let mut _5: bool;
    let mut _6: T140_generated_7f443bcd057b90f4;
    _4 = f798_try_new(_0);
    _2 = _4.f0;
    _3 = _4.f1;
    _5 = !_3;
    if _5 {
        _6 = f307_out_of_memory();
        rt::unreachable();
    }
    _1 = _2;
    return _1;
}

/// `std::collections::btree_map::room::reserve<std::string::String, boy_core::anarchy::Player>`
#[inline(always)]
pub unsafe fn f939_reserve(mut _0: *mut u8, mut _1: *mut u8, mut _2: *mut u8, mut _3: *mut u8, mut _4: usize, mut _5: usize) -> () {
    let mut _6: bool;
    let mut _7: bool;
    let mut _9: *mut u8;
    let mut _11: *mut u8;
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    let mut _15: T140_generated_7f443bcd057b90f4;
    _14 = _3;
    _9 = _0;
    _11 = _1;
    _13 = _2;
    _7 = f636_try_reserve(_9, _11, _13, _14, _4, _5);
    _6 = !_7;
    if _6 {
        _15 = f307_out_of_memory();
        rt::unreachable();
    }
    return ();
}

/// `std::collections::btree_map::room::slide_column<boy_core::anarchy::Player>`
#[inline(never)]
pub unsafe fn f942_slide_column(mut _0: T4_RefSlice, mut _1: usize, mut _2: usize, mut _3: usize) -> () {
    let mut _4: T4_RefSlice;
    let mut _5: ();
    let mut _6: *mut u8;
    let mut _8: usize;
    _8 = _0.f1;
    _6 = _0.f0;
    _4 = T4_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _5 = f974_move_within(_4, _1, _2, _3);
    return ();
}

/// `std::collections::btree_map::room::move_column<boy_core::anarchy::Player>`
#[inline(never)]
pub unsafe fn f943_move_column(mut _0: T4_RefSlice, mut _1: T4_RefSlice) -> () {
    let mut _3: T4_RefSlice;
    let mut _4: T4_RefSlice;
    let mut _5: ();
    let mut _6: *mut u8;
    let mut _8: usize;
    _8 = _1.f1;
    _6 = _1.f0;
    _4 = T4_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _8 = _0.f1;
    _6 = _0.f0;
    _3 = T4_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _5 = f932_move_from(_3, _4);
    return ();
}

/// `std::collections::btree_map::block::impl-Block-K-V::new<std::string::String, u64>`
#[inline]
pub unsafe fn f944_new(mut _0: usize) -> T30_Block {
    let mut _1: T30_Block;
    let mut _2: T30_Block;
    let mut _3: bool;
    let mut _4: T202_generated_5515cc7a453fbe40;
    let mut _5: bool;
    let mut _6: T140_generated_7f443bcd057b90f4;
    _4 = f808_try_new(_0);
    _2 = _4.f0;
    _3 = _4.f1;
    _5 = !_3;
    if _5 {
        _6 = f307_out_of_memory();
        rt::unreachable();
    }
    _1 = _2;
    return _1;
}

/// `std::collections::btree_map::room::reserve<std::string::String, u64>`
#[inline(always)]
pub unsafe fn f945_reserve(mut _0: *mut u8, mut _1: *mut u8, mut _2: *mut u8, mut _3: *mut u8, mut _4: usize, mut _5: usize) -> () {
    let mut _6: bool;
    let mut _7: bool;
    let mut _9: *mut u8;
    let mut _11: *mut u8;
    let mut _13: *mut u8;
    let mut _14: *mut u8;
    let mut _15: T140_generated_7f443bcd057b90f4;
    _14 = _3;
    _9 = _0;
    _11 = _1;
    _13 = _2;
    _7 = f647_try_reserve(_9, _11, _13, _14, _4, _5);
    _6 = !_7;
    if _6 {
        _15 = f307_out_of_memory();
        rt::unreachable();
    }
    return ();
}

/// `std::collections::btree_map::room::slide_column<u64>`
#[inline(never)]
pub unsafe fn f948_slide_column(mut _0: T4_RefSlice, mut _1: usize, mut _2: usize, mut _3: usize) -> () {
    let mut _4: T4_RefSlice;
    let mut _5: ();
    let mut _6: *mut u8;
    let mut _8: usize;
    _8 = _0.f1;
    _6 = _0.f0;
    _4 = T4_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _5 = f977_move_within(_4, _1, _2, _3);
    return ();
}

/// `std::collections::btree_map::room::move_column<u64>`
#[inline(never)]
pub unsafe fn f949_move_column(mut _0: T4_RefSlice, mut _1: T4_RefSlice) -> () {
    let mut _3: T4_RefSlice;
    let mut _4: T4_RefSlice;
    let mut _5: ();
    let mut _6: *mut u8;
    let mut _8: usize;
    _8 = _1.f1;
    _6 = _1.f0;
    _4 = T4_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _8 = _0.f1;
    _6 = _0.f0;
    _3 = T4_RefSlice { f0: rt::non_null_field(_6), f1: _8 };
    _5 = f923_move_from(_3, _4);
    return ();
}

/// `std::collections::btree_map::shifting::lower_chunks<boy_core::input::Change>`
#[inline(never)]
pub unsafe fn f950_lower_chunks(mut _0: T4_RefSlice, mut _1: usize) -> () {
    let mut _2: usize;
    let mut _3: [T132_Slot; 16];
    let mut _4: usize;
    let mut _5: usize;
    let mut _6: T4_RefSlice;
    let mut _8: T4_RefSlice;
    let mut _9: usize;
    let mut _10: bool;
    let mut _11: [T132_Slot; 16];
    let mut _13: T4_RefSlice;
    let mut _14: usize;
    let mut _15: usize;
    let mut _16: usize;
    let mut _17: bool;
    let mut _18: T4_RefSlice;
    let mut _19: ();
    let mut _20: T4_RefSlice;
    let mut _21: ();
    let mut _22: *mut u8;
    let mut _24: usize;
    _24 = _0.f1;
    _22 = _0.f0;
    _6 = T4_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _5 = f97_len(_6);
    _2 = rt::Int::sub(_5, 1usize);
    _9 = rt::Int::add(_1, 1usize);
    _24 = _0.f1;
    _22 = _0.f0;
    _8 = T4_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _3 = f755_take(_8, _9);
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
                _13 = T4_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
                _11 = f755_take(_13, _14);
                _24 = _0.f1;
                _22 = _0.f0;
                _18 = T4_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
                _19 = f756_put(_18, _4, _11);
                _4 = rt::Int::add(_4, 16usize);
            } else {
                break 'b0;
            }
        }
    }
    _24 = _0.f1;
    _22 = _0.f0;
    _20 = T4_RefSlice { f0: rt::non_null_field(_22), f1: _24 };
    _21 = f756_put(_20, _1, _3);
    return ();
}

/// `alloc::alloc::max_count<std::collections::btree_map::node::Node<std::string::String, boy_core::input::Change>>`
/// `alloc::alloc::max_count<std::collections::btree_map::node::Node<std::string::String, boy_core::anarchy::Player>>`
/// `alloc::alloc::max_count<std::collections::btree_map::node::Node<std::string::String, u64>>`
#[inline]
pub unsafe fn f952_max_count() -> usize {
    let mut _0: usize;
    let mut _1: usize;
    let mut _2: usize;
    let mut _3: usize;
    let mut _4: bool;
    _3 = !0usize;
    _1 = rt::Int::shr(_3, 1i32 as u64);
    _2 = size_of::<T28_Node>();
    _4 = _2 == 0usize;
    if _4 {
        _0 = _1;
    } else {
        _0 = rt::Int::div(_1, _2);
    }
    return _0;
}

/// `std::collections::ord_key::impl-OrdQuery-for-q-T::cmp_at<std::string::String, impl std::string::impl-Ord-for-String>`
#[inline]
pub unsafe fn f956_cmp_at(mut _0: *mut u8, mut _1: *mut u8) -> T205_Ordering {
    let mut _2: T205_Ordering;
    _2 = f935_cmp(_0, _1);
    return _2;
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::append<std::string::String, u64>`
pub unsafe fn f962_append(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: ();
    _4 = _0;
    _3 = _1;
    _5 = f888_move_tail(_3, 0usize, _4);
    return ();
}

/// `std::collections::btree_map::row::impl-Row-K-V-2::append<std::string::String, boy_core::anarchy::Player>`
pub unsafe fn f969_append(mut _0: *mut u8, mut _1: *mut u8) -> () {
    let mut _3: *mut u8;
    let mut _4: *mut u8;
    let mut _5: ();
    _4 = _0;
    _3 = _1;
    _5 = f879_move_tail(_3, 0usize, _4);
    return ();
}

/// `core::str::impl-RefStr-a::cmp`
#[inline]
pub unsafe fn f971_cmp(mut _0: T3_RefStr, mut _1: T3_RefStr) -> T205_Ordering {
    let mut _2: *mut u8;
    let mut _3: *mut u8;
    let mut _4: T205_Ordering;
    let mut _5: T4_RefSlice;
    let mut _6: T4_RefSlice;
    let mut _7: *mut u8;
    let mut _9: usize;
    {
        let mut storage = core::mem::MaybeUninit::<T3_RefStr>::uninit();
        _2 = (&raw mut storage).cast::<u8>();
        {
            let mut storage = core::mem::MaybeUninit::<T3_RefStr>::uninit();
            _3 = (&raw mut storage).cast::<u8>();
            _2.cast::<T3_RefStr>().write(_0);
            _3.cast::<T3_RefStr>().write(_1);
            _9 = _2.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
            _7 = rt::non_null(_2.cast::<*mut u8>().read());
            _5 = T4_RefSlice { f0: rt::non_null_field(_7), f1: _9 };
            _9 = _3.wrapping_add(const { rt::pick(4, 8) }).cast::<usize>().read();
            _7 = rt::non_null(_3.cast::<*mut u8>().read());
            _6 = T4_RefSlice { f0: rt::non_null_field(_7), f1: _9 };
            _4 = f978_order(_5, _6);
            return _4;
        }
    }
    rt::unreachable()
}

/// `core::slice::slots::move_within<boy_core::anarchy::Player>`
#[inline]
pub unsafe fn f974_move_within(mut _0: T4_RefSlice, mut _1: usize, mut _2: usize, mut _3: usize) -> () {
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
    _5 = size_of::<T178_Slot>();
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

/// `core::slice::slots::move_within<u64>`
#[inline]
pub unsafe fn f977_move_within(mut _0: T4_RefSlice, mut _1: usize, mut _2: usize, mut _3: usize) -> () {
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
    _5 = size_of::<T181_Slot>();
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

/// `core::slice::comparing::order`
#[inline]
pub unsafe fn f978_order(mut _0: T4_RefSlice, mut _1: T4_RefSlice) -> T205_Ordering {
    let mut _2: T205_Ordering;
    let mut _3: usize;
    let mut _4: usize;
    let mut _5: i8;
    let mut _6: i8;
    let mut _7: T95_generated_5515cc7a453fbe40;
    let mut _8: usize;
    let mut _9: usize;
    let mut _10: T4_RefSlice;
    let mut _11: T4_RefSlice;
    let mut _12: usize;
    let mut _13: bool;
    let mut _14: i8;
    let mut _15: bool;
    let mut _16: i8;
    let mut _17: bool;
    let mut _18: *mut u8;
    let mut _19: *mut u8;
    let mut _20: bool;
    let mut _21: *mut u8;
    let mut _22: *mut u8;
    let mut _23: *mut u8;
    let mut _25: usize;
    _8 = f97_len(_0);
    _9 = f97_len(_1);
    _7 = T95_generated_5515cc7a453fbe40 { f0: _8, f1: _9 };
    _3 = _7.f0;
    _4 = _7.f1;
    _25 = _0.f1;
    _23 = _0.f0;
    _10 = T4_RefSlice { f0: rt::non_null_field(_23), f1: _25 };
    _25 = _1.f1;
    _23 = _1.f0;
    _11 = T4_RefSlice { f0: rt::non_null_field(_23), f1: _25 };
    _13 = _3 < _4;
    if _13 {
        _12 = _3;
    } else {
        _12 = _4;
    }
    _5 = f186_compare_starts(_10, _11, _12);
    _15 = _3 > _4;
    _14 = _15 as i8;
    _17 = _3 < _4;
    _16 = _17 as i8;
    _6 = rt::Int::sub(_14, _16);
    {
        let mut storage = core::mem::MaybeUninit::<i8>::uninit();
        _19 = (&raw mut storage).cast::<u8>();
        _20 = _5 != 0i8;
        if _20 {
            _19.cast::<i8>().write(_5);
        } else {
            _19.cast::<i8>().write(_6);
        }
        _18 = _19;
        _22 = S19_promoted_0.get();
        _21 = _22;
        _2 = f981_cmp(_18, _21);
    }
    return _2;
}

/// `core::slice::comparing::order::promoted-0`
pub static S19_promoted_0: rt::Static<i8> = rt::Static::new(unsafe { 0i8 });

/// `core::cmp::scalars::impl-Ord-for-i8::cmp`
#[inline]
pub unsafe fn f981_cmp(mut _0: *mut u8, mut _1: *mut u8) -> T205_Ordering {
    let mut _2: T205_Ordering;
    let mut _3: i8;
    let mut _4: i8;
    let mut _5: T205_Ordering;
    let mut _6: T226_generated_5515cc7a453fbe40;
    let mut _7: i8;
    let mut _8: i8;
    let mut _9: bool;
    let mut _10: bool;
    _7 = _0.cast::<i8>().read();
    _8 = _1.cast::<i8>().read();
    _6 = T226_generated_5515cc7a453fbe40 { f0: _7, f1: _8 };
    _3 = _6.f0;
    _4 = _6.f1;
    _9 = _3 < _4;
    if _9 {
        _5 = T205_Ordering::v0();
    } else {
        _5 = T205_Ordering::v2();
    }
    _10 = _3 == _4;
    if _10 {
        _2 = T205_Ordering::v1();
    } else {
        _2 = _5;
    }
    return _2;
}

