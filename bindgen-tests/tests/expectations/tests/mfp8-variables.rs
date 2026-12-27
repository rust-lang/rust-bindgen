#![allow(dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals)]
unsafe extern "C" {
    pub static mut scalar: u8;
}
unsafe extern "C" {
    pub static constant: u8;
}
unsafe extern "C" {
    pub static mut values: [u8; 4usize];
}
unsafe extern "C" {
    pub static mut after: ::std::os::raw::c_int;
}
