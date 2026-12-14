#![allow(dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals)]
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct __BindgenBitfieldUnit<Storage> {
    storage: Storage,
}
impl<Storage> __BindgenBitfieldUnit<Storage> {
    #[inline]
    pub const fn new(storage: Storage) -> Self {
        Self { storage }
    }
}
impl<Storage> __BindgenBitfieldUnit<Storage>
where
    Storage: AsRef<[u8]> + AsMut<[u8]>,
{
    #[inline]
    fn extract_bit(byte: u8, index: usize) -> bool {
        let bit_index = if cfg!(target_endian = "big") {
            7 - (index % 8)
        } else {
            index % 8
        };
        let mask = 1 << bit_index;
        byte & mask == mask
    }
    #[inline]
    pub fn get_bit(&self, index: usize) -> bool {
        debug_assert!(index / 8 < self.storage.as_ref().len());
        let byte_index = index / 8;
        let byte = self.storage.as_ref()[byte_index];
        Self::extract_bit(byte, index)
    }
    #[inline]
    pub unsafe fn raw_get_bit(this: *const Self, index: usize) -> bool {
        debug_assert!(index / 8 < core::mem::size_of::<Storage>());
        let byte_index = index / 8;
        let byte = unsafe {
            *(core::ptr::addr_of!((*this).storage) as *const u8)
                .offset(byte_index as isize)
        };
        Self::extract_bit(byte, index)
    }
    #[inline]
    fn change_bit(byte: u8, index: usize, val: bool) -> u8 {
        let bit_index = if cfg!(target_endian = "big") {
            7 - (index % 8)
        } else {
            index % 8
        };
        let mask = 1 << bit_index;
        if val { byte | mask } else { byte & !mask }
    }
    #[inline]
    pub fn set_bit(&mut self, index: usize, val: bool) {
        debug_assert!(index / 8 < self.storage.as_ref().len());
        let byte_index = index / 8;
        let byte = &mut self.storage.as_mut()[byte_index];
        *byte = Self::change_bit(*byte, index, val);
    }
    #[inline]
    pub unsafe fn raw_set_bit(this: *mut Self, index: usize, val: bool) {
        debug_assert!(index / 8 < core::mem::size_of::<Storage>());
        let byte_index = index / 8;
        let byte = unsafe {
            (core::ptr::addr_of_mut!((*this).storage) as *mut u8)
                .offset(byte_index as isize)
        };
        unsafe { *byte = Self::change_bit(*byte, index, val) };
    }
    #[inline]
    pub fn get(&self, bit_offset: usize, bit_width: u8) -> u64 {
        let Self { storage } = self;
        let storage = storage.as_ref();
        unsafe { Self::get_bits(storage.as_ptr(), storage.len(), bit_offset, bit_width) }
    }
    #[inline]
    pub unsafe fn raw_get(this: *const Self, bit_offset: usize, bit_width: u8) -> u64 {
        unsafe {
            Self::get_bits(
                core::ptr::addr_of!((*this).storage).cast(),
                core::mem::size_of::<Storage>(),
                bit_offset,
                bit_width,
            )
        }
    }
    #[inline]
    pub fn set(&mut self, bit_offset: usize, bit_width: u8, val: u64) {
        let Self { storage } = self;
        let storage = storage.as_mut();
        unsafe {
            Self::set_bits(
                storage.as_mut_ptr(),
                storage.len(),
                bit_offset,
                bit_width,
                val,
            );
        }
    }
    #[inline]
    pub unsafe fn raw_set(this: *mut Self, bit_offset: usize, bit_width: u8, val: u64) {
        unsafe {
            Self::set_bits(
                core::ptr::addr_of_mut!((*this).storage).cast(),
                core::mem::size_of::<Storage>(),
                bit_offset,
                bit_width,
                val,
            );
        }
    }
}
impl<Storage> __BindgenBitfieldUnit<Storage> {
    #[inline]
    const fn field_layout(
        storage_len: usize,
        bit_offset: usize,
        bit_width: u8,
    ) -> (usize, usize, usize) {
        debug_assert!(bit_width <= 64);
        let start_byte = bit_offset / 8;
        let bit_shift = bit_offset % 8;
        debug_assert!(start_byte < storage_len);
        let bytes_needed = (bit_width as usize + bit_shift + 7) / 8;
        assert!(start_byte + bytes_needed <= storage_len);
        (start_byte, bit_shift, bytes_needed)
    }
    #[inline]
    const unsafe fn get_bits(
        storage: *const u8,
        storage_len: usize,
        bit_offset: usize,
        bit_width: u8,
    ) -> u64 {
        let (start_byte, bit_shift, bytes_needed) = Self::field_layout(
            storage_len,
            bit_offset,
            bit_width,
        );
        if bit_width == 0 {
            return 0;
        }
        let mut val = 0u64;
        let mut i = 0;
        while i < bytes_needed && i < 8 {
            let byte = unsafe { *storage.add(start_byte + i) };
            let byte = if cfg!(target_endian = "big") {
                byte.reverse_bits()
            } else {
                byte
            };
            val |= (byte as u64) << (i * 8);
            i += 1;
        }
        val >>= bit_shift;
        if bytes_needed == 9 {
            let byte = unsafe { *storage.add(start_byte + 8) };
            let byte = if cfg!(target_endian = "big") {
                byte.reverse_bits()
            } else {
                byte
            };
            val |= (byte as u64) << (64 - bit_shift);
        }
        if bit_width < 64 {
            val &= (1u64 << bit_width) - 1;
        }
        if cfg!(target_endian = "big") {
            val = val.reverse_bits() >> (64 - bit_width as usize);
        }
        val
    }
    #[inline]
    unsafe fn set_bits(
        storage: *mut u8,
        storage_len: usize,
        bit_offset: usize,
        bit_width: u8,
        mut val: u64,
    ) {
        let (start_byte, bit_shift, bytes_needed) = Self::field_layout(
            storage_len,
            bit_offset,
            bit_width,
        );
        if bit_width == 0 {
            return;
        }
        if bit_width == 64 && bit_shift == 0 {
            unsafe { storage.add(start_byte).cast::<u64>().write_unaligned(val) };
            return;
        }
        let field_mask = if bit_width == 64 { !0u64 } else { (1u64 << bit_width) - 1 };
        val &= field_mask;
        if cfg!(target_endian = "big") {
            val = val.reverse_bits() >> (64 - bit_width as usize);
        }
        if bytes_needed == 9 {
            let shift = 64 - bit_shift;
            unsafe {
                Self::set_byte(
                    storage.add(start_byte + 8),
                    (val >> shift) as u8,
                    (field_mask >> shift) as u8,
                );
            }
        }
        let val = val << bit_shift;
        let field_mask = field_mask << bit_shift;
        for i in 0..bytes_needed.min(8) {
            unsafe {
                Self::set_byte(
                    storage.add(start_byte + i),
                    (val >> (i * 8)) as u8,
                    (field_mask >> (i * 8)) as u8,
                );
            }
        }
    }
    #[inline]
    unsafe fn set_byte(byte: *mut u8, val: u8, mask: u8) {
        let (val, mask) = if cfg!(target_endian = "big") {
            (val.reverse_bits(), mask.reverse_bits())
        } else {
            (val, mask)
        };
        unsafe { *byte = (*byte & !mask) | (val & mask) };
    }
}
/// Const-generic methods for bitfield access when offset and width are known
/// at compile time. Inlining exposes these constants to the shared implementation.
impl<const N: usize> __BindgenBitfieldUnit<[u8; N]> {
    /// Get a field using const generics for compile-time optimization.
    #[inline]
    pub const fn get_const<const BIT_OFFSET: usize, const BIT_WIDTH: u8>(&self) -> u64 {
        let Self { storage } = self;
        unsafe { Self::get_bits(storage.as_ptr(), N, BIT_OFFSET, BIT_WIDTH) }
    }
    /// Set a field using const generics for compile-time optimization.
    #[inline]
    pub fn set_const<const BIT_OFFSET: usize, const BIT_WIDTH: u8>(&mut self, val: u64) {
        self.set(BIT_OFFSET, BIT_WIDTH, val);
    }
    /// Raw pointer get using const generics for compile-time optimization.
    #[inline]
    pub const unsafe fn raw_get_const<const BIT_OFFSET: usize, const BIT_WIDTH: u8>(
        this: *const Self,
    ) -> u64 {
        unsafe {
            Self::get_bits(
                core::ptr::addr_of!((*this).storage).cast(),
                N,
                BIT_OFFSET,
                BIT_WIDTH,
            )
        }
    }
    /// Raw pointer set using const generics for compile-time optimization.
    #[inline]
    pub unsafe fn raw_set_const<const BIT_OFFSET: usize, const BIT_WIDTH: u8>(
        this: *mut Self,
        val: u64,
    ) {
        unsafe { Self::raw_set(this, BIT_OFFSET, BIT_WIDTH, val) };
    }
}
#[derive(PartialEq, Eq, Copy, Clone, Debug, Hash)]
#[repr(C, align(8))]
pub struct __BindgenOpaqueArray8<T>(pub T);
impl<T: Copy + Default, const N: usize> Default for __BindgenOpaqueArray8<[T; N]> {
    fn default() -> Self {
        Self([<T as Default>::default(); N])
    }
}
#[repr(C)]
pub struct Base__bindgen_vtable(::std::os::raw::c_void);
#[repr(C)]
#[derive(Debug, PartialEq)]
pub struct Base {
    pub vtable_: *const Base__bindgen_vtable,
    pub a: ::std::os::raw::c_int,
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
#[derive(Debug, PartialEq)]
pub struct Reuses {
    pub vtable_: *const Base__bindgen_vtable,
    pub a: ::std::os::raw::c_int,
    pub b: bool,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of Reuses"][::std::mem::size_of::<Reuses>() - 16usize];
    ["Alignment of Reuses"][::std::mem::align_of::<Reuses>() - 8usize];
    ["Offset of field: Reuses::b"][::std::mem::offset_of!(Reuses, b) - 12usize];
};
impl Default for Reuses {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
#[repr(C)]
#[derive(Debug, PartialEq)]
pub struct Empty {
    pub _base: Base,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of Empty"][::std::mem::size_of::<Empty>() - 16usize];
    ["Alignment of Empty"][::std::mem::align_of::<Empty>() - 8usize];
};
impl Default for Empty {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
#[repr(C)]
#[derive(Debug, PartialEq)]
pub struct ReusesThroughEmpty {
    pub vtable_: *const Base__bindgen_vtable,
    pub a: ::std::os::raw::c_int,
    pub c: ::std::os::raw::c_char,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    [
        "Size of ReusesThroughEmpty",
    ][::std::mem::size_of::<ReusesThroughEmpty>() - 16usize];
    [
        "Alignment of ReusesThroughEmpty",
    ][::std::mem::align_of::<ReusesThroughEmpty>() - 8usize];
    [
        "Offset of field: ReusesThroughEmpty::c",
    ][::std::mem::offset_of!(ReusesThroughEmpty, c) - 12usize];
};
impl Default for ReusesThroughEmpty {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
#[repr(C)]
#[derive(Debug, PartialEq)]
pub struct DoesNotReuse {
    pub _base: Base,
    pub d: ::std::os::raw::c_longlong,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of DoesNotReuse"][::std::mem::size_of::<DoesNotReuse>() - 24usize];
    ["Alignment of DoesNotReuse"][::std::mem::align_of::<DoesNotReuse>() - 8usize];
    [
        "Offset of field: DoesNotReuse::d",
    ][::std::mem::offset_of!(DoesNotReuse, d) - 16usize];
};
impl Default for DoesNotReuse {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
#[repr(C)]
#[derive(Debug, PartialEq)]
pub struct ReusesTwice {
    pub vtable_: *const Base__bindgen_vtable,
    pub a: ::std::os::raw::c_int,
    pub b: bool,
    pub e: bool,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of ReusesTwice"][::std::mem::size_of::<ReusesTwice>() - 16usize];
    ["Alignment of ReusesTwice"][::std::mem::align_of::<ReusesTwice>() - 8usize];
    [
        "Offset of field: ReusesTwice::e",
    ][::std::mem::offset_of!(ReusesTwice, e) - 13usize];
};
impl Default for ReusesTwice {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
#[repr(C)]
#[derive(Debug, PartialEq)]
pub struct DoesNotReuseTwice {
    pub _base: Reuses,
    pub f: *mut ::std::os::raw::c_void,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of DoesNotReuseTwice"][::std::mem::size_of::<DoesNotReuseTwice>() - 24usize];
    [
        "Alignment of DoesNotReuseTwice",
    ][::std::mem::align_of::<DoesNotReuseTwice>() - 8usize];
    [
        "Offset of field: DoesNotReuseTwice::f",
    ][::std::mem::offset_of!(DoesNotReuseTwice, f) - 16usize];
};
impl Default for DoesNotReuseTwice {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
#[repr(C)]
#[derive(Debug, Default, Copy, Clone, PartialEq)]
pub struct NonPod {
    pub x: ::std::os::raw::c_longlong,
    pub y: ::std::os::raw::c_char,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of NonPod"][::std::mem::size_of::<NonPod>() - 16usize];
    ["Alignment of NonPod"][::std::mem::align_of::<NonPod>() - 8usize];
    ["Offset of field: NonPod::x"][::std::mem::offset_of!(NonPod, x) - 0usize];
    ["Offset of field: NonPod::y"][::std::mem::offset_of!(NonPod, y) - 8usize];
};
unsafe extern "C" {
    #[link_name = "\u{1}_ZN6NonPodC1Ev"]
    pub fn NonPod_NonPod(this: *mut NonPod);
}
impl NonPod {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut __bindgen_tmp = ::std::mem::MaybeUninit::uninit();
        NonPod_NonPod(__bindgen_tmp.as_mut_ptr());
        __bindgen_tmp.assume_init()
    }
}
#[repr(C)]
#[derive(Debug, Default, Copy, Clone, PartialEq)]
pub struct ReusesNonPod {
    pub x: ::std::os::raw::c_longlong,
    pub y: ::std::os::raw::c_char,
    pub z: ::std::os::raw::c_char,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of ReusesNonPod"][::std::mem::size_of::<ReusesNonPod>() - 16usize];
    ["Alignment of ReusesNonPod"][::std::mem::align_of::<ReusesNonPod>() - 8usize];
    [
        "Offset of field: ReusesNonPod::z",
    ][::std::mem::offset_of!(ReusesNonPod, z) - 9usize];
};
#[repr(C)]
#[derive(Debug, Default, Copy, Clone, PartialEq)]
pub struct Pod {
    pub x: ::std::os::raw::c_longlong,
    pub y: ::std::os::raw::c_char,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of Pod"][::std::mem::size_of::<Pod>() - 16usize];
    ["Alignment of Pod"][::std::mem::align_of::<Pod>() - 8usize];
    ["Offset of field: Pod::x"][::std::mem::offset_of!(Pod, x) - 0usize];
    ["Offset of field: Pod::y"][::std::mem::offset_of!(Pod, y) - 8usize];
};
#[repr(C)]
#[derive(Debug, Default, Copy, Clone, PartialEq)]
pub struct DoesNotReusePod {
    pub _base: Pod,
    pub z: ::std::os::raw::c_char,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of DoesNotReusePod"][::std::mem::size_of::<DoesNotReusePod>() - 24usize];
    ["Alignment of DoesNotReusePod"][::std::mem::align_of::<DoesNotReusePod>() - 8usize];
    [
        "Offset of field: DoesNotReusePod::z",
    ][::std::mem::offset_of!(DoesNotReusePod, z) - 16usize];
};
#[repr(C)]
pub struct BaseWithBitfield__bindgen_vtable(::std::os::raw::c_void);
#[repr(C)]
#[derive(Debug, PartialEq)]
pub struct BaseWithBitfield {
    pub vtable_: *const BaseWithBitfield__bindgen_vtable,
    pub _bitfield_1: __BindgenBitfieldUnit<[u8; 1usize]>,
    pub __bindgen_padding_0: [u8; 7usize],
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of BaseWithBitfield"][::std::mem::size_of::<BaseWithBitfield>() - 16usize];
    [
        "Alignment of BaseWithBitfield",
    ][::std::mem::align_of::<BaseWithBitfield>() - 8usize];
};
impl Default for BaseWithBitfield {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
impl BaseWithBitfield {
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub fn f(&self) -> ::std::os::raw::c_uint {
        unsafe {
            ::std::mem::transmute(self._bitfield_1.get_const::<0usize, 3u8>() as u32)
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub fn set_f(&mut self, val: ::std::os::raw::c_uint) {
        unsafe {
            let val: u32 = ::std::mem::transmute(val);
            self._bitfield_1.set_const::<0usize, 3u8>(val as u64)
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub unsafe fn f_raw(this: *const Self) -> ::std::os::raw::c_uint {
        unsafe {
            ::std::mem::transmute(
                <__BindgenBitfieldUnit<
                    [u8; 1usize],
                >>::raw_get_const::<
                    0usize,
                    3u8,
                >(::std::ptr::addr_of!((*this)._bitfield_1)) as u32,
            )
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub unsafe fn set_f_raw(this: *mut Self, val: ::std::os::raw::c_uint) {
        unsafe {
            let val: u32 = ::std::mem::transmute(val);
            <__BindgenBitfieldUnit<
                [u8; 1usize],
            >>::raw_set_const::<
                0usize,
                3u8,
            >(::std::ptr::addr_of_mut!((*this)._bitfield_1), val as u64)
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub fn new_bitfield_1(
        f: ::std::os::raw::c_uint,
    ) -> __BindgenBitfieldUnit<[u8; 1usize]> {
        let mut __bindgen_bitfield_unit: __BindgenBitfieldUnit<[u8; 1usize]> = Default::default();
        __bindgen_bitfield_unit
            .set_const::<
                0usize,
                3u8,
            >({
                let f: u32 = unsafe { ::std::mem::transmute(f) };
                f as u64
            });
        __bindgen_bitfield_unit
    }
}
unsafe extern "C" {
    #[link_name = "\u{1}_ZN16BaseWithBitfieldD1Ev"]
    pub fn BaseWithBitfield_BaseWithBitfield_destructor(this: *mut BaseWithBitfield);
}
#[repr(C)]
#[derive(Debug, PartialEq)]
pub struct ReusesBitfield {
    pub vtable_: *const BaseWithBitfield__bindgen_vtable,
    pub _bitfield_1: __BindgenBitfieldUnit<[u8; 1usize]>,
    pub g: ::std::os::raw::c_char,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of ReusesBitfield"][::std::mem::size_of::<ReusesBitfield>() - 16usize];
    ["Alignment of ReusesBitfield"][::std::mem::align_of::<ReusesBitfield>() - 8usize];
    [
        "Offset of field: ReusesBitfield::g",
    ][::std::mem::offset_of!(ReusesBitfield, g) - 9usize];
};
impl Default for ReusesBitfield {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
impl ReusesBitfield {
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub fn f(&self) -> ::std::os::raw::c_uint {
        unsafe {
            ::std::mem::transmute(self._bitfield_1.get_const::<0usize, 3u8>() as u32)
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub fn set_f(&mut self, val: ::std::os::raw::c_uint) {
        unsafe {
            let val: u32 = ::std::mem::transmute(val);
            self._bitfield_1.set_const::<0usize, 3u8>(val as u64)
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub unsafe fn f_raw(this: *const Self) -> ::std::os::raw::c_uint {
        unsafe {
            ::std::mem::transmute(
                <__BindgenBitfieldUnit<
                    [u8; 1usize],
                >>::raw_get_const::<
                    0usize,
                    3u8,
                >(::std::ptr::addr_of!((*this)._bitfield_1)) as u32,
            )
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub unsafe fn set_f_raw(this: *mut Self, val: ::std::os::raw::c_uint) {
        unsafe {
            let val: u32 = ::std::mem::transmute(val);
            <__BindgenBitfieldUnit<
                [u8; 1usize],
            >>::raw_set_const::<
                0usize,
                3u8,
            >(::std::ptr::addr_of_mut!((*this)._bitfield_1), val as u64)
        }
    }
    #[inline]
    #[allow(unnecessary_transmutes)]
    pub fn new_bitfield_1(
        f: ::std::os::raw::c_uint,
    ) -> __BindgenBitfieldUnit<[u8; 1usize]> {
        let mut __bindgen_bitfield_unit: __BindgenBitfieldUnit<[u8; 1usize]> = Default::default();
        __bindgen_bitfield_unit
            .set_const::<
                0usize,
                3u8,
            >({
                let f: u32 = unsafe { ::std::mem::transmute(f) };
                f as u64
            });
        __bindgen_bitfield_unit
    }
}
#[repr(C)]
#[repr(align(8))]
#[derive(Debug, Default, Copy, Clone, PartialEq)]
pub struct Shadows {
    pub _bindgen_opaque_blob: __BindgenOpaqueArray8<[u8; 16usize]>,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of Shadows"][::std::mem::size_of::<Shadows>() - 16usize];
    ["Alignment of Shadows"][::std::mem::align_of::<Shadows>() - 8usize];
};
#[repr(C)]
#[derive(Debug, Default, Copy, Clone, PartialEq)]
pub struct TwoBitfieldUnits {
    pub _bindgen_align: [u64; 0],
    pub _bindgen_opaque_blob: __BindgenOpaqueArray8<[u8; 16usize]>,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of TwoBitfieldUnits"][::std::mem::size_of::<TwoBitfieldUnits>() - 16usize];
    [
        "Alignment of TwoBitfieldUnits",
    ][::std::mem::align_of::<TwoBitfieldUnits>() - 8usize];
};
#[repr(C)]
pub struct OtherBase__bindgen_vtable(::std::os::raw::c_void);
#[repr(C)]
#[derive(Debug, PartialEq)]
pub struct OtherBase {
    pub vtable_: *const OtherBase__bindgen_vtable,
    pub a: ::std::os::raw::c_char,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of OtherBase"][::std::mem::size_of::<OtherBase>() - 16usize];
    ["Alignment of OtherBase"][::std::mem::align_of::<OtherBase>() - 8usize];
    ["Offset of field: OtherBase::a"][::std::mem::offset_of!(OtherBase, a) - 8usize];
};
impl Default for OtherBase {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
unsafe extern "C" {
    #[link_name = "\u{1}_ZN9OtherBaseD1Ev"]
    pub fn OtherBase_OtherBase_destructor(this: *mut OtherBase);
}
#[repr(C)]
#[repr(align(8))]
#[derive(Debug, Default, Copy, Clone, PartialEq)]
pub struct NotAtStart {
    pub _bindgen_opaque_blob: __BindgenOpaqueArray8<[u8; 32usize]>,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of NotAtStart"][::std::mem::size_of::<NotAtStart>() - 32usize];
    ["Alignment of NotAtStart"][::std::mem::align_of::<NotAtStart>() - 8usize];
};
#[repr(C)]
pub struct ReusesAnonymous {
    pub vtable_: *const Base__bindgen_vtable,
    pub a: ::std::os::raw::c_int,
    pub __bindgen_anon_1: ReusesAnonymous__bindgen_ty_1,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub union ReusesAnonymous__bindgen_ty_1 {
    pub u: ::std::os::raw::c_char,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    [
        "Size of ReusesAnonymous__bindgen_ty_1",
    ][::std::mem::size_of::<ReusesAnonymous__bindgen_ty_1>() - 1usize];
    [
        "Alignment of ReusesAnonymous__bindgen_ty_1",
    ][::std::mem::align_of::<ReusesAnonymous__bindgen_ty_1>() - 1usize];
    [
        "Offset of field: ReusesAnonymous__bindgen_ty_1::u",
    ][::std::mem::offset_of!(ReusesAnonymous__bindgen_ty_1, u) - 0usize];
};
impl Default for ReusesAnonymous__bindgen_ty_1 {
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
    ["Size of ReusesAnonymous"][::std::mem::size_of::<ReusesAnonymous>() - 16usize];
    ["Alignment of ReusesAnonymous"][::std::mem::align_of::<ReusesAnonymous>() - 8usize];
    [
        "Offset of field: ReusesAnonymous::__bindgen_anon_1",
    ][::std::mem::offset_of!(ReusesAnonymous, __bindgen_anon_1) - 12usize];
};
impl Default for ReusesAnonymous {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
#[repr(C)]
pub struct AnonymousBase__bindgen_vtable(::std::os::raw::c_void);
#[repr(C)]
pub struct AnonymousBase {
    pub vtable_: *const AnonymousBase__bindgen_vtable,
    pub __bindgen_anon_1: AnonymousBase__bindgen_ty_1,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub union AnonymousBase__bindgen_ty_1 {
    pub i: ::std::os::raw::c_int,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    [
        "Size of AnonymousBase__bindgen_ty_1",
    ][::std::mem::size_of::<AnonymousBase__bindgen_ty_1>() - 4usize];
    [
        "Alignment of AnonymousBase__bindgen_ty_1",
    ][::std::mem::align_of::<AnonymousBase__bindgen_ty_1>() - 4usize];
    [
        "Offset of field: AnonymousBase__bindgen_ty_1::i",
    ][::std::mem::offset_of!(AnonymousBase__bindgen_ty_1, i) - 0usize];
};
impl Default for AnonymousBase__bindgen_ty_1 {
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
    ["Size of AnonymousBase"][::std::mem::size_of::<AnonymousBase>() - 16usize];
    ["Alignment of AnonymousBase"][::std::mem::align_of::<AnonymousBase>() - 8usize];
    [
        "Offset of field: AnonymousBase::__bindgen_anon_1",
    ][::std::mem::offset_of!(AnonymousBase, __bindgen_anon_1) - 8usize];
};
impl Default for AnonymousBase {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
unsafe extern "C" {
    #[link_name = "\u{1}_ZN13AnonymousBaseD1Ev"]
    pub fn AnonymousBase_AnonymousBase_destructor(this: *mut AnonymousBase);
}
#[repr(C)]
#[repr(align(8))]
#[derive(Debug, Default, Copy, Clone, PartialEq)]
pub struct ShadowsAnonymous {
    pub _bindgen_opaque_blob: __BindgenOpaqueArray8<[u8; 16usize]>,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub union ShadowsAnonymous__bindgen_ty_1 {
    pub j: ::std::os::raw::c_int,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    [
        "Size of ShadowsAnonymous__bindgen_ty_1",
    ][::std::mem::size_of::<ShadowsAnonymous__bindgen_ty_1>() - 4usize];
    [
        "Alignment of ShadowsAnonymous__bindgen_ty_1",
    ][::std::mem::align_of::<ShadowsAnonymous__bindgen_ty_1>() - 4usize];
    [
        "Offset of field: ShadowsAnonymous__bindgen_ty_1::j",
    ][::std::mem::offset_of!(ShadowsAnonymous__bindgen_ty_1, j) - 0usize];
};
impl Default for ShadowsAnonymous__bindgen_ty_1 {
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
    ["Size of ShadowsAnonymous"][::std::mem::size_of::<ShadowsAnonymous>() - 16usize];
    [
        "Alignment of ShadowsAnonymous",
    ][::std::mem::align_of::<ShadowsAnonymous>() - 8usize];
};
#[repr(C)]
pub struct WideBase__bindgen_vtable(::std::os::raw::c_void);
#[repr(C)]
#[derive(Debug, PartialEq)]
pub struct WideBase {
    pub vtable_: *const WideBase__bindgen_vtable,
    pub w: ::std::os::raw::c_longlong,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of WideBase"][::std::mem::size_of::<WideBase>() - 16usize];
    ["Alignment of WideBase"][::std::mem::align_of::<WideBase>() - 8usize];
    ["Offset of field: WideBase::w"][::std::mem::offset_of!(WideBase, w) - 8usize];
};
impl Default for WideBase {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
unsafe extern "C" {
    #[link_name = "\u{1}_ZN8WideBaseD1Ev"]
    pub fn WideBase_WideBase_destructor(this: *mut WideBase);
}
#[repr(C)]
pub struct DoesNotReuseAnonymous {
    pub _base: WideBase,
    pub __bindgen_anon_1: DoesNotReuseAnonymous__bindgen_ty_1,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub union DoesNotReuseAnonymous__bindgen_ty_1 {
    pub j: ::std::os::raw::c_int,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    [
        "Size of DoesNotReuseAnonymous__bindgen_ty_1",
    ][::std::mem::size_of::<DoesNotReuseAnonymous__bindgen_ty_1>() - 4usize];
    [
        "Alignment of DoesNotReuseAnonymous__bindgen_ty_1",
    ][::std::mem::align_of::<DoesNotReuseAnonymous__bindgen_ty_1>() - 4usize];
    [
        "Offset of field: DoesNotReuseAnonymous__bindgen_ty_1::j",
    ][::std::mem::offset_of!(DoesNotReuseAnonymous__bindgen_ty_1, j) - 0usize];
};
impl Default for DoesNotReuseAnonymous__bindgen_ty_1 {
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
    [
        "Size of DoesNotReuseAnonymous",
    ][::std::mem::size_of::<DoesNotReuseAnonymous>() - 24usize];
    [
        "Alignment of DoesNotReuseAnonymous",
    ][::std::mem::align_of::<DoesNotReuseAnonymous>() - 8usize];
    [
        "Offset of field: DoesNotReuseAnonymous::__bindgen_anon_1",
    ][::std::mem::offset_of!(DoesNotReuseAnonymous, __bindgen_anon_1) - 16usize];
};
impl Default for DoesNotReuseAnonymous {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
/// <div rustbindgen private>
#[repr(C)]
#[derive(Debug, PartialEq)]
pub struct PrivateReuses {
    vtable_: *const Base__bindgen_vtable,
    a: ::std::os::raw::c_int,
    b: bool,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of PrivateReuses"][::std::mem::size_of::<PrivateReuses>() - 16usize];
    ["Alignment of PrivateReuses"][::std::mem::align_of::<PrivateReuses>() - 8usize];
    [
        "Offset of field: PrivateReuses::b",
    ][::std::mem::offset_of!(PrivateReuses, b) - 12usize];
};
impl Default for PrivateReuses {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
#[repr(C)]
pub struct TemplateBase__bindgen_vtable {}
#[repr(C)]
#[derive(Debug, PartialEq)]
pub struct TemplateBase<T> {
    pub _phantom_0: ::std::marker::PhantomData<::std::cell::UnsafeCell<T>>,
    pub vtable_: *const TemplateBase__bindgen_vtable,
    pub t: T,
}
impl<T> Default for TemplateBase<T> {
    fn default() -> Self {
        let mut s = ::std::mem::MaybeUninit::<Self>::uninit();
        unsafe {
            ::std::ptr::write_bytes(s.as_mut_ptr(), 0, 1);
            s.assume_init()
        }
    }
}
#[repr(C)]
#[repr(align(8))]
#[derive(Debug, Default, Copy, Clone, PartialEq)]
pub struct ReusesTemplate {
    pub _bindgen_opaque_blob: __BindgenOpaqueArray8<[u8; 16usize]>,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of ReusesTemplate"][::std::mem::size_of::<ReusesTemplate>() - 16usize];
    ["Alignment of ReusesTemplate"][::std::mem::align_of::<ReusesTemplate>() - 8usize];
};
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    [
        "Size of template specialization: TemplateBase_open0_int_close0",
    ][::std::mem::size_of::<TemplateBase<::std::os::raw::c_int>>() - 16usize];
    [
        "Align of template specialization: TemplateBase_open0_int_close0",
    ][::std::mem::align_of::<TemplateBase<::std::os::raw::c_int>>() - 8usize];
};
