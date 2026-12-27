#![allow(dead_code, non_snake_case, non_camel_case_types, non_upper_case_globals)]
pub struct TestLib {
    __library: ::libloading::Library,
    pub foo: Result<
        unsafe extern "C" fn(x: ::std::os::raw::c_int) -> ::std::os::raw::c_int,
        ::libloading::Error,
    >,
    pub foo1: Result<unsafe extern "C" fn(x: f32) -> f32, ::libloading::Error>,
}
impl TestLib {
    /// Loads a dynamic library and resolves its symbols.
    ///
    /// # Safety
    ///
    /// The library's initialization and termination routines must be safe
    /// to run. The library must also satisfy the requirements of
    /// [`Self::from_library`].
    pub unsafe fn new<P>(path: P) -> Result<Self, ::libloading::Error>
    where
        P: AsRef<::std::ffi::OsStr>,
    {
        let path = path.as_ref();
        let library = ::libloading::Library::new(path)?;
        Self::from_library(library)
    }
    /// Resolves symbols in an existing dynamic library.
    ///
    /// # Safety
    ///
    /// Each resolved symbol must match its declared type and ABI.
    /// Pointers obtained from the library must only be used while
    /// the library is loaded.
    pub unsafe fn from_library<L>(library: L) -> Result<Self, ::libloading::Error>
    where
        L: Into<::libloading::Library>,
    {
        let __library = library.into();
        let foo = __library.get(b"_Z3fooIiET_S0_\0").map(|sym| *sym);
        let foo1 = __library.get(b"_Z3fooIfET_S0_\0").map(|sym| *sym);
        Ok(TestLib { __library, foo, foo1 })
    }
    pub unsafe fn foo(&self, x: ::std::os::raw::c_int) -> ::std::os::raw::c_int {
        (self.foo.as_ref().expect("Expected function, got error."))(x)
    }
    pub unsafe fn foo1(&self, x: f32) -> f32 {
        (self.foo1.as_ref().expect("Expected function, got error."))(x)
    }
}
