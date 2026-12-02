#![allow(dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals)]
#[derive(PartialEq, Eq, PartialOrd, Ord, Copy, Clone, Hash, Debug, Default)]
#[repr(C)]
pub struct __BindgenComplex<T> {
    pub re: T,
    pub im: T,
}
unsafe extern "C" {
    pub fn add(
        a: __BindgenComplex<::std::os::raw::c_int>,
        t: ::std::os::raw::c_int,
    ) -> __BindgenComplex<::std::os::raw::c_int>;
}
unsafe extern "C" {
    pub static mut global_int_complex: __BindgenComplex<::std::os::raw::c_int>;
}
unsafe extern "C" {
    pub static mut global_uint_complex: __BindgenComplex<::std::os::raw::c_uint>;
}
unsafe extern "C" {
    pub static mut global_short_complex: __BindgenComplex<::std::os::raw::c_short>;
}
unsafe extern "C" {
    pub static mut global_long_complex: __BindgenComplex<::std::os::raw::c_long>;
}
#[repr(C)]
#[derive(Debug, Default, Copy, Clone, Hash, PartialOrd, Ord, PartialEq, Eq)]
pub struct WithIntComplex {
    pub value: __BindgenComplex<::std::os::raw::c_int>,
    pub uvalue: __BindgenComplex<::std::os::raw::c_uint>,
    pub svalue: __BindgenComplex<::std::os::raw::c_short>,
    pub lvalue: __BindgenComplex<::std::os::raw::c_long>,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of WithIntComplex"][::std::mem::size_of::<WithIntComplex>() - 40usize];
    ["Alignment of WithIntComplex"][::std::mem::align_of::<WithIntComplex>() - 8usize];
    [
        "Offset of field: WithIntComplex::value",
    ][::std::mem::offset_of!(WithIntComplex, value) - 0usize];
    [
        "Offset of field: WithIntComplex::uvalue",
    ][::std::mem::offset_of!(WithIntComplex, uvalue) - 8usize];
    [
        "Offset of field: WithIntComplex::svalue",
    ][::std::mem::offset_of!(WithIntComplex, svalue) - 16usize];
    [
        "Offset of field: WithIntComplex::lvalue",
    ][::std::mem::offset_of!(WithIntComplex, lvalue) - 24usize];
};
