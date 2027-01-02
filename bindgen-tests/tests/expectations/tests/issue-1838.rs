#![allow(dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals)]
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct MyClass<temp> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<temp>>,
    pub options: temp,
}
impl<temp> Default for MyClass<temp> {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct Ordinary {
    pub _address: u8,
}
unsafe extern "C" {
    #[link_name = "\u{1}_ZN8Ordinary14ordinary_valueE"]
    pub static mut Ordinary_ordinary_value: ::std::os::raw::c_int;
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of Ordinary"][::std::mem::size_of::<Ordinary>() - 1usize];
    ["Alignment of Ordinary"][::std::mem::align_of::<Ordinary>() - 1usize];
};
unsafe extern "C" {
    #[link_name = "\u{1}_ZN8Ordinary14ordinary_valueE"]
    pub static mut ordinary_value: ::std::os::raw::c_int;
}
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct Specialized {
    pub _address: u8,
}
pub const specialized_value: ::std::os::raw::c_int = 3;
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct Explicit {
    pub _address: u8,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    [
        "Size of template specialization: Explicit_open0_int_close0",
    ][::std::mem::size_of::<Explicit>() - 1usize];
    [
        "Align of template specialization: Explicit_open0_int_close0",
    ][::std::mem::align_of::<Explicit>() - 1usize];
};
unsafe extern "C" {
    #[link_name = "\u{1}_ZN8ExplicitIiE14explicit_valueE"]
    pub static mut explicit_value: ::std::os::raw::c_int;
}
unsafe extern "C" {
    pub static mut global_value: ::std::os::raw::c_int;
}
