// bindgen-flags: --impl-debug

union Payload {
    unsigned int word;
    unsigned char bytes[4];
};

#pragma pack(push, 1)

struct PackedWithUnion {
    unsigned char tag;
    union Payload payload;
};

#pragma pack(pop)