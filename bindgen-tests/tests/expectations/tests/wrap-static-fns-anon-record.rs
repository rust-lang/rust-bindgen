#![allow(dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals)]
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct Named {
    pub x: ::std::os::raw::c_int,
    pub y: ::std::os::raw::c_int,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of Named"][::std::mem::size_of::<Named>() - 8usize];
    ["Alignment of Named"][::std::mem::align_of::<Named>() - 4usize];
    ["Offset of field: Named::x"][::std::mem::offset_of!(Named, x) - 0usize];
    ["Offset of field: Named::y"][::std::mem::offset_of!(Named, y) - 4usize];
};
unsafe extern "C" {
    #[link_name = "take_named__extern"]
    pub fn take_named(s: Named, t: ::std::os::raw::c_int) -> ::std::os::raw::c_int;
}
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct _bindgen_ty_1 {
    pub x: ::std::os::raw::c_int,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of _bindgen_ty_1"][::std::mem::size_of::<_bindgen_ty_1>() - 4usize];
    ["Alignment of _bindgen_ty_1"][::std::mem::align_of::<_bindgen_ty_1>() - 4usize];
    [
        "Offset of field: _bindgen_ty_1::x",
    ][::std::mem::offset_of!(_bindgen_ty_1, x) - 0usize];
};
unsafe extern "C" {
    #[link_name = "take_anon_void__extern"]
    pub fn take_anon_void(s: _bindgen_ty_1, t: ::std::os::raw::c_int);
}
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct _bindgen_ty_2 {
    pub x: ::std::os::raw::c_int,
    pub y: ::std::os::raw::c_int,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of _bindgen_ty_2"][::std::mem::size_of::<_bindgen_ty_2>() - 8usize];
    ["Alignment of _bindgen_ty_2"][::std::mem::align_of::<_bindgen_ty_2>() - 4usize];
    [
        "Offset of field: _bindgen_ty_2::x",
    ][::std::mem::offset_of!(_bindgen_ty_2, x) - 0usize];
    [
        "Offset of field: _bindgen_ty_2::y",
    ][::std::mem::offset_of!(_bindgen_ty_2, y) - 4usize];
};
unsafe extern "C" {
    #[link_name = "take_anon_struct__extern"]
    pub fn take_anon_struct(
        s: _bindgen_ty_2,
        t: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
}
#[repr(C)]
#[derive(Copy, Clone)]
pub union _bindgen_ty_3 {
    pub x: ::std::os::raw::c_int,
    pub y: f32,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of _bindgen_ty_3"][::std::mem::size_of::<_bindgen_ty_3>() - 4usize];
    ["Alignment of _bindgen_ty_3"][::std::mem::align_of::<_bindgen_ty_3>() - 4usize];
    [
        "Offset of field: _bindgen_ty_3::x",
    ][::std::mem::offset_of!(_bindgen_ty_3, x) - 0usize];
    [
        "Offset of field: _bindgen_ty_3::y",
    ][::std::mem::offset_of!(_bindgen_ty_3, y) - 0usize];
};
impl Default for _bindgen_ty_3 {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
unsafe extern "C" {
    #[link_name = "take_anon_union__extern"]
    pub fn take_anon_union(
        u: _bindgen_ty_3,
        t: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct _bindgen_ty_4 {
    pub inner: _bindgen_ty_4__bindgen_ty_1,
    pub u: _bindgen_ty_4__bindgen_ty_2,
    pub y: ::std::os::raw::c_int,
}
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct _bindgen_ty_4__bindgen_ty_1 {
    pub x: ::std::os::raw::c_int,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    [
        "Size of _bindgen_ty_4__bindgen_ty_1",
    ][::std::mem::size_of::<_bindgen_ty_4__bindgen_ty_1>() - 4usize];
    [
        "Alignment of _bindgen_ty_4__bindgen_ty_1",
    ][::std::mem::align_of::<_bindgen_ty_4__bindgen_ty_1>() - 4usize];
    [
        "Offset of field: _bindgen_ty_4__bindgen_ty_1::x",
    ][::std::mem::offset_of!(_bindgen_ty_4__bindgen_ty_1, x) - 0usize];
};
#[repr(C)]
#[derive(Copy, Clone)]
pub union _bindgen_ty_4__bindgen_ty_2 {
    pub a: ::std::os::raw::c_int,
    pub b: f32,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    [
        "Size of _bindgen_ty_4__bindgen_ty_2",
    ][::std::mem::size_of::<_bindgen_ty_4__bindgen_ty_2>() - 4usize];
    [
        "Alignment of _bindgen_ty_4__bindgen_ty_2",
    ][::std::mem::align_of::<_bindgen_ty_4__bindgen_ty_2>() - 4usize];
    [
        "Offset of field: _bindgen_ty_4__bindgen_ty_2::a",
    ][::std::mem::offset_of!(_bindgen_ty_4__bindgen_ty_2, a) - 0usize];
    [
        "Offset of field: _bindgen_ty_4__bindgen_ty_2::b",
    ][::std::mem::offset_of!(_bindgen_ty_4__bindgen_ty_2, b) - 0usize];
};
impl Default for _bindgen_ty_4__bindgen_ty_2 {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of _bindgen_ty_4"][::std::mem::size_of::<_bindgen_ty_4>() - 12usize];
    ["Alignment of _bindgen_ty_4"][::std::mem::align_of::<_bindgen_ty_4>() - 4usize];
    [
        "Offset of field: _bindgen_ty_4::inner",
    ][::std::mem::offset_of!(_bindgen_ty_4, inner) - 0usize];
    [
        "Offset of field: _bindgen_ty_4::u",
    ][::std::mem::offset_of!(_bindgen_ty_4, u) - 4usize];
    [
        "Offset of field: _bindgen_ty_4::y",
    ][::std::mem::offset_of!(_bindgen_ty_4, y) - 8usize];
};
impl Default for _bindgen_ty_4 {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
unsafe extern "C" {
    #[link_name = "take_nested_anon__extern"]
    pub fn take_nested_anon(
        s: _bindgen_ty_4,
        t: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
}
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct _bindgen_ty_5 {
    pub __bindgen_anon_1: _bindgen_ty_5__bindgen_ty_1,
    pub y: ::std::os::raw::c_int,
}
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct _bindgen_ty_5__bindgen_ty_1 {
    pub x: ::std::os::raw::c_int,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    [
        "Size of _bindgen_ty_5__bindgen_ty_1",
    ][::std::mem::size_of::<_bindgen_ty_5__bindgen_ty_1>() - 4usize];
    [
        "Alignment of _bindgen_ty_5__bindgen_ty_1",
    ][::std::mem::align_of::<_bindgen_ty_5__bindgen_ty_1>() - 4usize];
    [
        "Offset of field: _bindgen_ty_5__bindgen_ty_1::x",
    ][::std::mem::offset_of!(_bindgen_ty_5__bindgen_ty_1, x) - 0usize];
};
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of _bindgen_ty_5"][::std::mem::size_of::<_bindgen_ty_5>() - 8usize];
    ["Alignment of _bindgen_ty_5"][::std::mem::align_of::<_bindgen_ty_5>() - 4usize];
    [
        "Offset of field: _bindgen_ty_5::y",
    ][::std::mem::offset_of!(_bindgen_ty_5, y) - 4usize];
};
unsafe extern "C" {
    #[link_name = "take_anon_member__extern"]
    pub fn take_anon_member(
        s: _bindgen_ty_5,
        t: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
}
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct _bindgen_ty_6 {
    pub x: ::std::os::raw::c_int,
    pub y: ::std::os::raw::c_int,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of _bindgen_ty_6"][::std::mem::size_of::<_bindgen_ty_6>() - 8usize];
    ["Alignment of _bindgen_ty_6"][::std::mem::align_of::<_bindgen_ty_6>() - 4usize];
    [
        "Offset of field: _bindgen_ty_6::x",
    ][::std::mem::offset_of!(_bindgen_ty_6, x) - 0usize];
    [
        "Offset of field: _bindgen_ty_6::y",
    ][::std::mem::offset_of!(_bindgen_ty_6, y) - 4usize];
};
unsafe extern "C" {
    #[link_name = "take_anon_ptr__extern"]
    pub fn take_anon_ptr(
        s: *mut _bindgen_ty_6,
        t: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
}
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct _bindgen_ty_7 {
    pub x: ::std::os::raw::c_int,
    pub y: ::std::os::raw::c_int,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of _bindgen_ty_7"][::std::mem::size_of::<_bindgen_ty_7>() - 8usize];
    ["Alignment of _bindgen_ty_7"][::std::mem::align_of::<_bindgen_ty_7>() - 4usize];
    [
        "Offset of field: _bindgen_ty_7::x",
    ][::std::mem::offset_of!(_bindgen_ty_7, x) - 0usize];
    [
        "Offset of field: _bindgen_ty_7::y",
    ][::std::mem::offset_of!(_bindgen_ty_7, y) - 4usize];
};
unsafe extern "C" {
    #[link_name = "take_anon_array__extern"]
    pub fn take_anon_array(
        s: *mut _bindgen_ty_7,
        t: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
}
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct _bindgen_ty_8 {
    pub arr: [::std::os::raw::c_int; 2usize],
    pub tail: ::std::os::raw::c_int,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of _bindgen_ty_8"][::std::mem::size_of::<_bindgen_ty_8>() - 12usize];
    ["Alignment of _bindgen_ty_8"][::std::mem::align_of::<_bindgen_ty_8>() - 4usize];
    [
        "Offset of field: _bindgen_ty_8::arr",
    ][::std::mem::offset_of!(_bindgen_ty_8, arr) - 0usize];
    [
        "Offset of field: _bindgen_ty_8::tail",
    ][::std::mem::offset_of!(_bindgen_ty_8, tail) - 8usize];
};
unsafe extern "C" {
    #[link_name = "take_anon_fields__extern"]
    pub fn take_anon_fields(
        s: _bindgen_ty_8,
        t: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
}
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct _bindgen_ty_9 {
    pub x: ::std::os::raw::c_int,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of _bindgen_ty_9"][::std::mem::size_of::<_bindgen_ty_9>() - 4usize];
    ["Alignment of _bindgen_ty_9"][::std::mem::align_of::<_bindgen_ty_9>() - 4usize];
    [
        "Offset of field: _bindgen_ty_9::x",
    ][::std::mem::offset_of!(_bindgen_ty_9, x) - 0usize];
};
unsafe extern "C" {
    #[link_name = "take_fn_ptr__extern"]
    pub fn take_fn_ptr(
        cb: ::std::option::Option<
            unsafe extern "C" fn(arg1: _bindgen_ty_9) -> ::std::os::raw::c_int,
        >,
        t: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
}
#[repr(C, packed)]
#[derive(Debug, Default, Copy, Clone)]
pub struct _bindgen_ty_10 {
    pub c: ::std::os::raw::c_char,
    pub i: ::std::os::raw::c_int,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of _bindgen_ty_10"][::std::mem::size_of::<_bindgen_ty_10>() - 5usize];
    ["Alignment of _bindgen_ty_10"][::std::mem::align_of::<_bindgen_ty_10>() - 1usize];
    [
        "Offset of field: _bindgen_ty_10::c",
    ][::std::mem::offset_of!(_bindgen_ty_10, c) - 0usize];
    [
        "Offset of field: _bindgen_ty_10::i",
    ][::std::mem::offset_of!(_bindgen_ty_10, i) - 1usize];
};
unsafe extern "C" {
    #[link_name = "take_anon_packed__extern"]
    pub fn take_anon_packed(
        s: _bindgen_ty_10,
        t: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
}
