// 03 ハンズオン（C++ 側）— コピーと参照、Rust との対比
//
// お題: C++ のコピー（=）と参照（&）— Rust の clone・参照と対比して観察する。
//
// ハンズオンコード — 章 03 と同一。そのままコンパイル・実行:
//   g++ -std=c++17 main.cpp -o main && ./main
//
// 実行前に NOTES.md 節 1 に予想を書いてください。

#include <iostream>
#include <string>

// 参照パラメータ: コピーされない。s は引数の別名 — 変更すると実体に反映される
int append_bang(std::string& s) {
    s += "!";
    return (int)s.size();
}

int main() {
    // 1. C++ コピー: = で独立したコピーができる — 両方使えて、変更し合わない（≈ Rust の clone）
    std::string a = "tokyo";
    std::string b = a;       // コピー（独立）
    b += "!";
    std::cout << "copy  : a=" << a << " b=" << b << "\n";   // a=tokyo b=tokyo!

    // 2. C++ 参照: 別名 — 参照経由の変更が実体に反映される（≈ Rust の &mut 参照）
    std::string& r = a;
    r += "?";
    std::cout << "ref   : a=" << a << "\n";                  // a=tokyo?

    // 3. 参照パラメータ: コピーされない、呼び出し後も実体は使える（≈ Rust の参照パラメータ）
    std::string c = "osaka";
    int n = append_bang(c);
    std::cout << "fn    : c=" << c << " n=" << n << "\n";    // c=osaka! n=6

    return 0;
}