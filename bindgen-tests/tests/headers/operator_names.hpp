// bindgen-flags: --represent-cxx-operators -- -x c++ -std=c++17

struct S {
    int x;
    int operator()(int t) const;
    int operator[](int i) const;
    S& operator=(const S& other);
    S& operator+=(const S& other);
    S operator+(const S& other) const;
    S operator-() const;
    S operator-(const S& other) const;
    S& operator++();
    S operator++(int);
    bool operator==(const S& other) const;
    bool operator!=(const S& other) const;
};

bool operator<(const S& a, int b);
S operator*(const S& a, const S& b);
unsigned long long operator""_km(unsigned long long value);
