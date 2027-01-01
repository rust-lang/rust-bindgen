// bindgen-flags: --no-derive-copy

typedef int my_int;

union Primitives {
  int mInt;
  float mFloat;
};

union PointersAndArrays {
  my_int alias;
  void *ptr;
  int (*func)(int);
  char bytes[8];
};

struct NotCopy {
  int x;
};

union WithStruct {
  struct NotCopy s;
  int i;
};
