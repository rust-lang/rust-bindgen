#![allow(dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals)]
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct Foo {
    pub x: ::std::os::raw::c_int,
}
unsafe extern "C" {
    #[link_name = "\u{1}_ZN3Foo8instanceE"]
    pub static Foo_instance: Foo;
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of Foo"][::std::mem::size_of::<Foo>() - 4usize];
    ["Alignment of Foo"][::std::mem::align_of::<Foo>() - 4usize];
    ["Offset of field: Foo::x"][::std::mem::offset_of!(Foo, x) - 0usize];
};
