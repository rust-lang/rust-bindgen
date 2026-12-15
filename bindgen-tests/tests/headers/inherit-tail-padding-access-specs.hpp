// bindgen-flags: --respect-cxx-access-specs -- -std=c++11

// The members of a base class that isn't publicly inherited aren't publicly
// accessible through the derived class, not even when they are inlined into
// it because the tail padding of the base class is reused.

class Base {
public:
    virtual ~Base();
    char a;
};

class Publicly : public Base {
public:
    bool b;
};

class Protectedly : protected Base {
public:
    bool b;
};

class Privately : private Base {
public:
    bool b;
};
