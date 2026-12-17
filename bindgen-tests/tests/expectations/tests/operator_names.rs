#![allow(dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals)]
#[repr(C)]
#[derive(Debug, Default, Copy, Clone)]
pub struct S {
    pub x: ::std::os::raw::c_int,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of S"][::std::mem::size_of::<S>() - 4usize];
    ["Alignment of S"][::std::mem::align_of::<S>() - 4usize];
    ["Offset of field: S::x"][::std::mem::offset_of!(S, x) - 0usize];
};
unsafe extern "C" {
    #[link_name = "\u{1}_ZNK1SclEi"]
    pub fn S_operator_call(
        this: *const S,
        t: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
}
unsafe extern "C" {
    #[link_name = "\u{1}_ZNK1SixEi"]
    pub fn S_operator_index(
        this: *const S,
        i: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
}
unsafe extern "C" {
    #[link_name = "\u{1}_ZN1SaSERKS_"]
    pub fn S_operator_assign(this: *mut S, other: *const S) -> *mut S;
}
unsafe extern "C" {
    #[link_name = "\u{1}_ZN1SpLERKS_"]
    pub fn S_operator_add_assign(this: *mut S, other: *const S) -> *mut S;
}
unsafe extern "C" {
    #[link_name = "\u{1}_ZNK1SplERKS_"]
    pub fn S_operator_add(this: *const S, other: *const S) -> S;
}
unsafe extern "C" {
    #[link_name = "\u{1}_ZNK1SngEv"]
    pub fn S_operator_neg(this: *const S) -> S;
}
unsafe extern "C" {
    #[link_name = "\u{1}_ZNK1SmiERKS_"]
    pub fn S_operator_sub(this: *const S, other: *const S) -> S;
}
unsafe extern "C" {
    #[link_name = "\u{1}_ZN1SppEv"]
    pub fn S_operator_inc(this: *mut S) -> *mut S;
}
unsafe extern "C" {
    #[link_name = "\u{1}_ZN1SppEi"]
    pub fn S_operator_post_inc(this: *mut S, arg1: ::std::os::raw::c_int) -> S;
}
unsafe extern "C" {
    #[link_name = "\u{1}_ZNK1SeqERKS_"]
    pub fn S_operator_eq(this: *const S, other: *const S) -> bool;
}
unsafe extern "C" {
    #[link_name = "\u{1}_ZNK1SneERKS_"]
    pub fn S_operator_ne(this: *const S, other: *const S) -> bool;
}
impl S {
    #[inline]
    pub unsafe fn operator_call(
        &self,
        t: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int {
        S_operator_call(self, t)
    }
    #[inline]
    pub unsafe fn operator_index(
        &self,
        i: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int {
        S_operator_index(self, i)
    }
    #[inline]
    pub unsafe fn operator_assign(&mut self, other: *const S) -> *mut S {
        S_operator_assign(self, other)
    }
    #[inline]
    pub unsafe fn operator_add_assign(&mut self, other: *const S) -> *mut S {
        S_operator_add_assign(self, other)
    }
    #[inline]
    pub unsafe fn operator_add(&self, other: *const S) -> S {
        S_operator_add(self, other)
    }
    #[inline]
    pub unsafe fn operator_neg(&self) -> S {
        S_operator_neg(self)
    }
    #[inline]
    pub unsafe fn operator_sub(&self, other: *const S) -> S {
        S_operator_sub(self, other)
    }
    #[inline]
    pub unsafe fn operator_inc(&mut self) -> *mut S {
        S_operator_inc(self)
    }
    #[inline]
    pub unsafe fn operator_post_inc(&mut self, arg1: ::std::os::raw::c_int) -> S {
        S_operator_post_inc(self, arg1)
    }
    #[inline]
    pub unsafe fn operator_eq(&self, other: *const S) -> bool {
        S_operator_eq(self, other)
    }
    #[inline]
    pub unsafe fn operator_ne(&self, other: *const S) -> bool {
        S_operator_ne(self, other)
    }
}
unsafe extern "C" {
    #[link_name = "\u{1}_ZltRK1Si"]
    pub fn operator_lt(a: *const S, b: ::std::os::raw::c_int) -> bool;
}
unsafe extern "C" {
    #[link_name = "\u{1}_ZmlRK1SS1_"]
    pub fn operator_mul(a: *const S, b: *const S) -> S;
}
unsafe extern "C" {
    #[link_name = "\u{1}_Zli3_kmy"]
    pub fn operator_literal_km(
        value: ::std::os::raw::c_ulonglong,
    ) -> ::std::os::raw::c_ulonglong;
}
