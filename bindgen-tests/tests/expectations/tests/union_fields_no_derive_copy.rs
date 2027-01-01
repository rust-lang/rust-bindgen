#![allow(dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals)]
#[repr(C)]
pub struct __BindgenUnionField<T>(::std::marker::PhantomData<T>);
impl<T> __BindgenUnionField<T> {
    #[inline]
    pub const fn new() -> Self {
        __BindgenUnionField(::std::marker::PhantomData)
    }
    #[inline]
    pub const unsafe fn as_ref(&self) -> &T {
        unsafe { ::std::mem::transmute(self) }
    }
    #[inline]
    pub const unsafe fn as_mut(&mut self) -> &mut T {
        unsafe { ::std::mem::transmute(self) }
    }
}
impl<T> ::std::default::Default for __BindgenUnionField<T> {
    #[inline]
    fn default() -> Self {
        Self::new()
    }
}
impl<T> ::std::clone::Clone for __BindgenUnionField<T> {
    #[inline]
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> ::std::marker::Copy for __BindgenUnionField<T> {}
impl<T> ::std::fmt::Debug for __BindgenUnionField<T> {
    fn fmt(&self, fmt: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        fmt.write_str("__BindgenUnionField")
    }
}
impl<T> ::std::hash::Hash for __BindgenUnionField<T> {
    fn hash<H: ::std::hash::Hasher>(&self, _state: &mut H) {}
}
impl<T> ::std::cmp::PartialEq for __BindgenUnionField<T> {
    fn eq(&self, _other: &__BindgenUnionField<T>) -> bool {
        true
    }
}
impl<T> ::std::cmp::Eq for __BindgenUnionField<T> {}
pub type my_int = ::std::os::raw::c_int;
#[repr(C)]
pub union Primitives {
    pub mInt: ::std::os::raw::c_int,
    pub mFloat: f32,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of Primitives"][::std::mem::size_of::<Primitives>() - 4usize];
    ["Alignment of Primitives"][::std::mem::align_of::<Primitives>() - 4usize];
    [
        "Offset of field: Primitives::mInt",
    ][::std::mem::offset_of!(Primitives, mInt) - 0usize];
    [
        "Offset of field: Primitives::mFloat",
    ][::std::mem::offset_of!(Primitives, mFloat) - 0usize];
};
impl Default for Primitives {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
#[repr(C)]
pub union PointersAndArrays {
    pub alias: my_int,
    pub ptr: *mut ::std::os::raw::c_void,
    pub func: ::std::option::Option<
        unsafe extern "C" fn(arg1: ::std::os::raw::c_int) -> ::std::os::raw::c_int,
    >,
    pub bytes: [::std::os::raw::c_char; 8usize],
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of PointersAndArrays"][::std::mem::size_of::<PointersAndArrays>() - 8usize];
    [
        "Alignment of PointersAndArrays",
    ][::std::mem::align_of::<PointersAndArrays>() - 8usize];
    [
        "Offset of field: PointersAndArrays::alias",
    ][::std::mem::offset_of!(PointersAndArrays, alias) - 0usize];
    [
        "Offset of field: PointersAndArrays::ptr",
    ][::std::mem::offset_of!(PointersAndArrays, ptr) - 0usize];
    [
        "Offset of field: PointersAndArrays::func",
    ][::std::mem::offset_of!(PointersAndArrays, func) - 0usize];
    [
        "Offset of field: PointersAndArrays::bytes",
    ][::std::mem::offset_of!(PointersAndArrays, bytes) - 0usize];
};
impl Default for PointersAndArrays {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
#[repr(C)]
#[derive(Debug, Default)]
pub struct NotCopy {
    pub x: ::std::os::raw::c_int,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of NotCopy"][::std::mem::size_of::<NotCopy>() - 4usize];
    ["Alignment of NotCopy"][::std::mem::align_of::<NotCopy>() - 4usize];
    ["Offset of field: NotCopy::x"][::std::mem::offset_of!(NotCopy, x) - 0usize];
};
#[repr(C)]
pub struct WithStruct {
    pub s: __BindgenUnionField<NotCopy>,
    pub i: __BindgenUnionField<::std::os::raw::c_int>,
    pub bindgen_union_field: u32,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of WithStruct"][::std::mem::size_of::<WithStruct>() - 4usize];
    ["Alignment of WithStruct"][::std::mem::align_of::<WithStruct>() - 4usize];
    ["Offset of field: WithStruct::s"][::std::mem::offset_of!(WithStruct, s) - 0usize];
    ["Offset of field: WithStruct::i"][::std::mem::offset_of!(WithStruct, i) - 0usize];
};
impl Default for WithStruct {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
