// bindgen-flags: --with-derive-partialeq -- -std=c++11

// Under the Itanium C++ ABI, the fields of a derived class start right after
// the fields of its base class. If the base class isn't POD, that's inside of
// its tail padding, where a field of the type of the base class can't let them
// be.

class Base {
public:
    virtual ~Base();
    int a;
};

// `b` is in the tail padding of `Base`.
class Reuses : public Base {
public:
    bool b;
};

// Ends where `Base` does.
class Empty : public Base {};

// `c` is in the tail padding of `Base`, by way of `Empty`.
class ReusesThroughEmpty : public Empty {
public:
    char c;
};

// `d` is too big to fit in the tail padding of `Base`.
class DoesNotReuse : public Base {
public:
    long long d;
};

// `e` is in the tail padding of `Reuses`, which still has some left.
class ReusesTwice : public Reuses {
public:
    bool e;
};

// `f` is too big to fit in the tail padding of `Reuses`.
class DoesNotReuseTwice : public Reuses {
public:
    void* f;
};

// Having a constructor is enough to not be POD.
struct NonPod {
    NonPod();
    long long x;
    char y;
};

// `z` is in the tail padding of `NonPod`.
struct ReusesNonPod : NonPod {
    char z;
};

struct Pod {
    long long x;
    char y;
};

// The tail padding of a POD base class is left alone.
struct DoesNotReusePod : Pod {
    char z;
};

class BaseWithBitfield {
public:
    virtual ~BaseWithBitfield();
    unsigned f : 3;
};

// `g` is right after the byte that the bitfield is in, and the bitfield has to
// stay accessible.
class ReusesBitfield : public BaseWithBitfield {
public:
    char g;
};

// `a` is in the tail padding of `Base`, but so is `Base::a`, which is a
// different field. The only way out is to be opaque.
class Shadows : public Base {
public:
    bool a;
};

// The bitfield units of `BaseWithBitfield` and of this class would both be
// called `_bitfield_1`, so this has to be opaque too.
class TwoBitfieldUnits : public BaseWithBitfield {
public:
    unsigned g : 2;
};

class OtherBase {
public:
    virtual ~OtherBase();
    char a;
};

// `c` is in the tail padding of `OtherBase`, which doesn't start at the
// beginning of this class, so it can't be inlined.
class NotAtStart : public Base, public OtherBase {
public:
    char c;
};

// The anonymous union is in the tail padding of `Base`. Clang doesn't report
// an offset for anonymous members, so it's taken from the members of the
// union instead.
class ReusesAnonymous : public Base {
public:
    union {
        char u;
    };
};

class AnonymousBase {
public:
    virtual ~AnonymousBase();
    union {
        int i;
    };
};

// Both anonymous unions are called `__bindgen_anon_1`, so this can't be
// inlined either.
class ShadowsAnonymous : public AnonymousBase {
public:
    union {
        int j;
    };
};

// The anonymous union is after `WideBase`, so nothing needs to be inlined.
class WideBase {
public:
    virtual ~WideBase();
    long long w;
};

class DoesNotReuseAnonymous : public WideBase {
public:
    union {
        int j;
    };
};

// The members of a type that is private are private, including the ones that
// are inlined from its base class.
/** <div rustbindgen private> */
class PrivateReuses : public Base {
public:
    bool b;
};

template <typename T>
class TemplateBase {
public:
    virtual ~TemplateBase();
    T t;
};

// `u` is in the tail padding of a template instantiation, whose fields can't
// be taken out of it. Also has to be opaque.
class ReusesTemplate : public TemplateBase<int> {
public:
    bool u;
};
