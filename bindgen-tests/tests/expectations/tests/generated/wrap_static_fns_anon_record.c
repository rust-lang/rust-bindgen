#include "tests/headers/wrap-static-fns-anon-record.h"

// Static wrappers

int take_named__extern(struct Named s, int t) { return take_named(s, t); }
struct _bindgen_ty_1 { int x; };
void take_anon_void__extern(struct _bindgen_ty_1 s, int t) {
    union {
        __typeof__(take_anon_void) *orig;
        __typeof__(take_anon_void__extern) *wrap;
    } __bindgen_wrap;
    __bindgen_wrap.orig = take_anon_void;
    __bindgen_wrap.wrap(s, t);
}
struct _bindgen_ty_2 { int x; int y; };
int take_anon_struct__extern(struct _bindgen_ty_2 s, int t) {
    union {
        __typeof__(take_anon_struct) *orig;
        __typeof__(take_anon_struct__extern) *wrap;
    } __bindgen_wrap;
    __bindgen_wrap.orig = take_anon_struct;
    return __bindgen_wrap.wrap(s, t);
}
union _bindgen_ty_3 { int x; float y; };
int take_anon_union__extern(union _bindgen_ty_3 u, int t) {
    union {
        __typeof__(take_anon_union) *orig;
        __typeof__(take_anon_union__extern) *wrap;
    } __bindgen_wrap;
    __bindgen_wrap.orig = take_anon_union;
    return __bindgen_wrap.wrap(u, t);
}
struct _bindgen_ty_4__bindgen_ty_1 { int x; };
union _bindgen_ty_4__bindgen_ty_2 { int a; float b; };
struct _bindgen_ty_4 { struct _bindgen_ty_4__bindgen_ty_1 inner; union _bindgen_ty_4__bindgen_ty_2 u; int y; };
int take_nested_anon__extern(struct _bindgen_ty_4 s, int t) {
    union {
        __typeof__(take_nested_anon) *orig;
        __typeof__(take_nested_anon__extern) *wrap;
    } __bindgen_wrap;
    __bindgen_wrap.orig = take_nested_anon;
    return __bindgen_wrap.wrap(s, t);
}
struct _bindgen_ty_5__bindgen_ty_1 { int x; };
struct _bindgen_ty_5 { struct _bindgen_ty_5__bindgen_ty_1 __bindgen_anon_1; int y; };
int take_anon_member__extern(struct _bindgen_ty_5 s, int t) {
    union {
        __typeof__(take_anon_member) *orig;
        __typeof__(take_anon_member__extern) *wrap;
    } __bindgen_wrap;
    __bindgen_wrap.orig = take_anon_member;
    return __bindgen_wrap.wrap(s, t);
}
struct _bindgen_ty_6 { int x; int y; };
int take_anon_ptr__extern(struct _bindgen_ty_6 *s, int t) {
    union {
        __typeof__(take_anon_ptr) *orig;
        __typeof__(take_anon_ptr__extern) *wrap;
    } __bindgen_wrap;
    __bindgen_wrap.orig = take_anon_ptr;
    return __bindgen_wrap.wrap(s, t);
}
struct _bindgen_ty_7 { int x; int y; };
int take_anon_array__extern(struct _bindgen_ty_7 s [2], int t) {
    union {
        __typeof__(take_anon_array) *orig;
        __typeof__(take_anon_array__extern) *wrap;
    } __bindgen_wrap;
    __bindgen_wrap.orig = take_anon_array;
    return __bindgen_wrap.wrap(s, t);
}
struct _bindgen_ty_8 { int arr [2]; int tail; };
int take_anon_fields__extern(struct _bindgen_ty_8 s, int t) {
    union {
        __typeof__(take_anon_fields) *orig;
        __typeof__(take_anon_fields__extern) *wrap;
    } __bindgen_wrap;
    __bindgen_wrap.orig = take_anon_fields;
    return __bindgen_wrap.wrap(s, t);
}
struct _bindgen_ty_9 { int x; };
int take_fn_ptr__extern(int (*cb) (struct _bindgen_ty_9), int t) {
    union {
        __typeof__(take_fn_ptr) *orig;
        __typeof__(take_fn_ptr__extern) *wrap;
    } __bindgen_wrap;
    __bindgen_wrap.orig = take_fn_ptr;
    return __bindgen_wrap.wrap(cb, t);
}
struct __attribute__((packed)) _bindgen_ty_10 { char c; int i; };
int take_anon_packed__extern(struct _bindgen_ty_10 s, int t) {
    union {
        __typeof__(take_anon_packed) *orig;
        __typeof__(take_anon_packed__extern) *wrap;
    } __bindgen_wrap;
    __bindgen_wrap.orig = take_anon_packed;
    return __bindgen_wrap.wrap(s, t);
}
