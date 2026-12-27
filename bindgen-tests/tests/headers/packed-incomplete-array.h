struct packed_with_tail {
    char *name;
    unsigned char data[];
} __attribute__((packed));

struct outer {
    struct packed_with_tail inner;
};
