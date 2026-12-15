#![allow(dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals)]
#[repr(C)]
#[derive(Copy, Clone)]
pub union Payload {
    pub word: ::std::os::raw::c_uint,
    pub bytes: [::std::os::raw::c_uchar; 4usize],
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of Payload"][::std::mem::size_of::<Payload>() - 4usize];
    ["Alignment of Payload"][::std::mem::align_of::<Payload>() - 4usize];
    ["Offset of field: Payload::word"][::std::mem::offset_of!(Payload, word) - 0usize];
    ["Offset of field: Payload::bytes"][::std::mem::offset_of!(Payload, bytes) - 0usize];
};
impl Default for Payload {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
impl ::std::fmt::Debug for Payload {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        write!(f, "Payload {{ union }}")
    }
}
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct PackedWithUnion {
    pub tag: ::std::os::raw::c_uchar,
    pub payload: Payload,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of PackedWithUnion"][::std::mem::size_of::<PackedWithUnion>() - 5usize];
    ["Alignment of PackedWithUnion"][::std::mem::align_of::<PackedWithUnion>() - 1usize];
    [
        "Offset of field: PackedWithUnion::tag",
    ][::std::mem::offset_of!(PackedWithUnion, tag) - 0usize];
    [
        "Offset of field: PackedWithUnion::payload",
    ][::std::mem::offset_of!(PackedWithUnion, payload) - 1usize];
};
impl Default for PackedWithUnion {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
impl ::std::fmt::Debug for PackedWithUnion {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        write!(
            f,
            "PackedWithUnion {{ tag: {:?}, payload: {:?} }}",
            { self.tag },
            { self.payload },
        )
    }
}
