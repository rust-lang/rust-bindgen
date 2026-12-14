#![allow(dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals)]
#[repr(C)]
pub struct Base__bindgen_vtable(::std::os::raw::c_void);
#[repr(C)]
#[derive(Debug)]
pub struct Base {
    pub vtable_: *const Base__bindgen_vtable,
    pub a: ::std::os::raw::c_char,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of Base"][::std::mem::size_of::<Base>() - 16usize];
    ["Alignment of Base"][::std::mem::align_of::<Base>() - 8usize];
    ["Offset of field: Base::a"][::std::mem::offset_of!(Base, a) - 8usize];
};
impl Default for Base {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
unsafe extern "C" {
    #[link_name = "\u{1}_ZN4BaseD1Ev"]
    pub fn Base_Base_destructor(this: *mut Base);
}
#[repr(C)]
#[derive(Debug)]
pub struct Publicly {
    pub vtable_: *const Base__bindgen_vtable,
    pub a: ::std::os::raw::c_char,
    pub b: bool,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of Publicly"][::std::mem::size_of::<Publicly>() - 16usize];
    ["Alignment of Publicly"][::std::mem::align_of::<Publicly>() - 8usize];
    ["Offset of field: Publicly::b"][::std::mem::offset_of!(Publicly, b) - 9usize];
};
impl Default for Publicly {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
#[repr(C)]
#[derive(Debug)]
pub struct Protectedly {
    vtable_: *const Base__bindgen_vtable,
    a: ::std::os::raw::c_char,
    pub b: bool,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of Protectedly"][::std::mem::size_of::<Protectedly>() - 16usize];
    ["Alignment of Protectedly"][::std::mem::align_of::<Protectedly>() - 8usize];
    ["Offset of field: Protectedly::b"][::std::mem::offset_of!(Protectedly, b) - 9usize];
};
impl Default for Protectedly {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
#[repr(C)]
#[derive(Debug)]
pub struct Privately {
    vtable_: *const Base__bindgen_vtable,
    a: ::std::os::raw::c_char,
    pub b: bool,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of Privately"][::std::mem::size_of::<Privately>() - 16usize];
    ["Alignment of Privately"][::std::mem::align_of::<Privately>() - 8usize];
    ["Offset of field: Privately::b"][::std::mem::offset_of!(Privately, b) - 9usize];
};
impl Default for Privately {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
