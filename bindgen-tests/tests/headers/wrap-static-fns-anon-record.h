// bindgen-flags: --wrap-static-fns

struct Named {
    int x;
    int y;
};

static int take_named(struct Named s, int t) {
    return s.x + s.y + t;
}

static void take_anon_void(struct { int x; } s, int t) {
    (void)s;
    (void)t;
}

static int take_anon_struct(struct { int x; int y; } s, int t) {
    return s.x + t;
}

static int take_anon_union(union { int x; float y; } u, int t) {
    return u.x + t;
}

static int take_nested_anon(struct {
    struct { int x; } inner;
    union { int a; float b; } u;
    int y;
} s, int t) {
    return s.inner.x + s.u.a + s.y + t;
}

static int take_anon_member(struct { struct { int x; }; int y; } s, int t) {
    return s.x + s.y + t;
}

static int take_anon_ptr(struct { int x; int y; } *s, int t) {
    return s->x + t;
}

static int take_anon_array(struct { int x; int y; } s[2], int t) {
    return s[0].x + s[1].y + t;
}

static int take_anon_fields(struct { int arr[2]; int tail; } s, int t) {
    return s.arr[0] + s.arr[1] + s.tail + t;
}

static int take_fn_ptr(int (*cb)(struct { int x; }), int t) {
    return cb ? t : 0;
}

static int take_anon_packed(struct __attribute__((packed)) {
    char c;
    int i;
} s, int t) {
    return s.c + s.i + t;
}
