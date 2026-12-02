// bindgen-flags: -- -std=gnu11

int _Complex add(int _Complex a, int t);

extern int _Complex global_int_complex;
extern unsigned _Complex global_uint_complex;
extern short _Complex global_short_complex;
extern long _Complex global_long_complex;

struct WithIntComplex {
    int _Complex value;
    unsigned _Complex uvalue;
    short _Complex svalue;
    long _Complex lvalue;
};
