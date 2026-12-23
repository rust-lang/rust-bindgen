#![allow(dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals)]
#[repr(C, packed)]
#[derive(Debug, Default, Copy, Clone)]
pub struct Packed {
    pub a: ::std::os::raw::c_char,
    pub __bindgen_padding_0: [u8; 3usize],
    pub b: ::std::os::raw::c_char,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of Packed"][::std::mem::size_of::<Packed>() - 5usize];
    ["Alignment of Packed"][::std::mem::align_of::<Packed>() - 1usize];
    ["Offset of field: Packed::a"][::std::mem::offset_of!(Packed, a) - 0usize];
    ["Offset of field: Packed::b"][::std::mem::offset_of!(Packed, b) - 4usize];
};
#[repr(C, packed(2))]
#[derive(Debug, Default, Copy, Clone)]
pub struct PackTwo {
    pub a: ::std::os::raw::c_short,
    pub b: ::std::os::raw::c_char,
    pub __bindgen_padding_0: [u8; 5usize],
    pub c: ::std::os::raw::c_longlong,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of PackTwo"][::std::mem::size_of::<PackTwo>() - 16usize];
    ["Alignment of PackTwo"][::std::mem::align_of::<PackTwo>() - 2usize];
    ["Offset of field: PackTwo::a"][::std::mem::offset_of!(PackTwo, a) - 0usize];
    ["Offset of field: PackTwo::b"][::std::mem::offset_of!(PackTwo, b) - 2usize];
    ["Offset of field: PackTwo::c"][::std::mem::offset_of!(PackTwo, c) - 8usize];
};
