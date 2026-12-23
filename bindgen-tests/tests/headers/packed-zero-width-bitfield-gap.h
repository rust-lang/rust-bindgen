// bindgen-flags: -- --target=x86_64-unknown-linux-gnu

struct __attribute__((packed)) Packed {
    char a;
    int : 0;
    char b;
};

#pragma pack(push, 2)
struct PackTwo {
    short a;
    char b;
    long long : 0;
    long long c;
};
#pragma pack(pop)
