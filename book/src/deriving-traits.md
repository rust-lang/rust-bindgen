# Deriving Traits

`bindgen` can add `#[derive(...)]` attributes for the standard traits to the
`struct`s, `union`s and `enum`s it generates. Some of these derives are enabled
by default, others need to be turned on.

| Trait | Default | Library | Command line |
|---|---|---|---|
| `Copy` and `Clone` | on | [`derive_copy()`](https://docs.rs/bindgen/latest/bindgen/struct.Builder.html#method.derive_copy) | `--no-derive-copy` to turn off |
| `Debug` | on | [`derive_debug()`](https://docs.rs/bindgen/latest/bindgen/struct.Builder.html#method.derive_debug) | `--no-derive-debug` to turn off |
| `Default` | off | [`derive_default()`](https://docs.rs/bindgen/latest/bindgen/struct.Builder.html#method.derive_default) | `--with-derive-default` |
| `Hash` | off | [`derive_hash()`](https://docs.rs/bindgen/latest/bindgen/struct.Builder.html#method.derive_hash) | `--with-derive-hash` |
| `PartialEq` | off | [`derive_partialeq()`](https://docs.rs/bindgen/latest/bindgen/struct.Builder.html#method.derive_partialeq) | `--with-derive-partialeq` |
| `Eq` | off | [`derive_eq()`](https://docs.rs/bindgen/latest/bindgen/struct.Builder.html#method.derive_eq) | `--with-derive-eq` |
| `PartialOrd` | off | [`derive_partialord()`](https://docs.rs/bindgen/latest/bindgen/struct.Builder.html#method.derive_partialord) | `--with-derive-partialord` |
| `Ord` | off | [`derive_ord()`](https://docs.rs/bindgen/latest/bindgen/struct.Builder.html#method.derive_ord) | `--with-derive-ord` |

Enabling `Eq` also enables `PartialEq`, and enabling `Ord` also enables
`PartialOrd`, since Rust requires them.

`enum`s generated with the Rust `enum`, newtype or bitfield styles (for example
with `--rustified-enum`) always derive `Clone`, `Hash`, `PartialEq` and `Eq`,
whatever these options say.

### Enabling Non-Default Traits

When using `bindgen` as a library, call the matching `Builder` method:

```rust,ignore
let bindings = bindgen::Builder::default()
    .header("wrapper.h")
    .derive_default(true)
    .derive_eq(true)
    .derive_hash(true)
    .generate()
    .expect("Unable to generate bindings");
```

On the command line, pass the matching flag:

```bash
$ bindgen wrapper.h --with-derive-default --with-derive-eq --with-derive-hash
```

### When a Trait Can't Be Derived

Enabling a trait doesn't mean that every type gets it. `bindgen` works out for
each type whether the derive would compile, and leaves it out when it wouldn't,
including for any type that contains such a type. For example:

* Floating point types don't implement `Hash`, `Eq` or `Ord`, so a `struct`
  with a `float` or `double` field doesn't get them. It can still get
  `PartialEq` and `PartialOrd`.
* Rust `union`s only get `Copy` and `Clone`.
* Raw pointers and references don't implement `Default`.
* C++ classes with a destructor don't get `Copy`.
* Types that `bindgen` doesn't generate, such as blocklisted types, are assumed
  not to implement any of these traits, so types that contain them don't get the
  derives either. The
  [`ParseCallbacks::blocklisted_type_implements_trait()`](https://docs.rs/bindgen/latest/bindgen/callbacks/trait.ParseCallbacks.html#method.blocklisted_type_implements_trait)
  callback can tell `bindgen` otherwise.

When `Default` is enabled but can't be derived for a type, `bindgen` generates
an `impl Default` that zero-initializes the type instead.

### Implementing Traits That Can't Be Derived

For some types, `bindgen` can't derive `Debug` or `PartialEq` but can still
write an implementation itself. To get these implementations, enable:

* `Debug`: [`bindgen::Builder::impl_debug()`](https://docs.rs/bindgen/latest/bindgen/struct.Builder.html#method.impl_debug)
  or `--impl-debug`.
* `PartialEq`: [`bindgen::Builder::impl_partialeq()`](https://docs.rs/bindgen/latest/bindgen/struct.Builder.html#method.impl_partialeq)
  or `--impl-partialeq`. This only has an effect together with
  `derive_partialeq()` or `--with-derive-partialeq`.

### Preventing a Trait for Specific Types

To keep a trait off a few types while the others still get it, list them with a
regular expression, or annotate them in the C/C++ source:

| Trait | Library | Command line | Annotation |
|---|---|---|---|
| `Copy` and `Clone` | [`no_copy()`](https://docs.rs/bindgen/latest/bindgen/struct.Builder.html#method.no_copy) | `--no-copy <regex>` | [`nocopy`](./nocopy.md) |
| `Debug` | [`no_debug()`](https://docs.rs/bindgen/latest/bindgen/struct.Builder.html#method.no_debug) | `--no-debug <regex>` | [`nodebug`](./nodebug.md) |
| `Default` | [`no_default()`](https://docs.rs/bindgen/latest/bindgen/struct.Builder.html#method.no_default) | `--no-default <regex>` | [`nodefault`](./nodefault.md) |
| `Hash` | [`no_hash()`](https://docs.rs/bindgen/latest/bindgen/struct.Builder.html#method.no_hash) | `--no-hash <regex>` | |
| `PartialEq` | [`no_partialeq()`](https://docs.rs/bindgen/latest/bindgen/struct.Builder.html#method.no_partialeq) | `--no-partialeq <regex>` | |

For example, to keep `Copy` and `Clone` off a type that must not be moved:

```c
/// <div rustbindgen nocopy></div>
struct MyMutexWrapper {
    pthread_mutex_t raw;
};
```

Each annotation has its own page with more details:

* [Preventing the Derivation of `Copy` and `Clone`](./nocopy.md)
* [Preventing the Derivation of `Debug`](./nodebug.md)
* [Preventing the Derivation of `Default`](./nodefault.md)

### Deriving Other Traits

To add derives that `bindgen` doesn't know about, such as `serde::Serialize`,
use one of:

* The `derive` annotation, for example `/// <div rustbindgen derive="serde::Serialize"></div>`.
* The `--with-derive-custom <regex>=<derives>` flag, for example
  `--with-derive-custom 'my_.*=serde::Serialize,serde::Deserialize'`. There are
  also `--with-derive-custom-struct`, `--with-derive-custom-enum` and
  `--with-derive-custom-union` variants that only apply to that kind of type.
* The [`ParseCallbacks::add_derives()`](https://docs.rs/bindgen/latest/bindgen/callbacks/trait.ParseCallbacks.html#method.add_derives)
  callback when using `bindgen` as a library.

`bindgen` doesn't check whether these derives compile.
