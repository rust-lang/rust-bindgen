// bindgen-flags: -- --target=x86_64-unknown-linux-gnu

struct Foo {
    static const Foo instance;
    int x;
};
