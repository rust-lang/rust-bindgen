template <class temp>
class MyClass {
public:
    MyClass(){}
    temp options;
    static MyClass *first;
    static int count;
};
template <class temp> MyClass<temp> *MyClass<temp>::first = nullptr;
template <class temp> int MyClass<temp>::count = 0;

struct Ordinary {
    static int ordinary_value;
};
int Ordinary::ordinary_value;

template<class T>
struct Specialized {
    static T specialized_value;
};
template<> int Specialized<int>::specialized_value = 3;

template<class T> struct Explicit;
template<> struct Explicit<int> {
    static int explicit_value;
};
int Explicit<int>::explicit_value;

extern int global_value;
