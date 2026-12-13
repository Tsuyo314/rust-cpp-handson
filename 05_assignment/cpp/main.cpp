// 05 ハンズオン（C++ 側）— 借用の規則、Rust との対比
//
// お題: C++ では、同じオブジェクトへの参照とポインタを同時に持てる — コンパイル時のチェックはない。
//       Rust の「排他」規則は C++ には存在しない。
//
// ハンズオンコード — 章 05 と同一。そのままコンパイル・実行:
//   g++ -std=c++17 main.cpp -o main && ./main
//
// 実行前に NOTES.md 節 1 に予想を書いてください。

#include <iostream>
#include <string>

int main() {
    // 1. 不変参照（const &）— 読み取り専用。複数同時に持てる（Rust の &T と同じ）
    std::string s = "tokyo";
    const std::string& r1 = s;
    const std::string& r2 = s;   // OK: const 参照は複数同時に持てる
    std::cout << "immutable: " << r1 << " " << r2 << "\n";

    // 2. 可変参照（&）— 書き込み可（Rust の &mut T に似るが、C++ は複数持てる）
    std::string t = "osaka";
    std::string& rm = t;
    rm += "!";
    std::cout << "mutable: " << t << "\n";

    // 3. 【対比】C++ では「参照で読みつつ、ポインタで書く」を同時に行える — チェックなし
    //    Rust だとこれは拒否される（&T と &mut T の同居 → E0502）
    std::string u = "kyoto";
    const std::string& ro = u;   // 読み取り専用参照
    std::string* pw = &u;        // 書き込み可ポインタ
    *pw += "!";                  // ポインタ経由で書き込む
    std::cout << "alias: " << ro << "（ro と pw は同じ u を向く）\n";

    // 【対比】C++ は局所変数への参照を返すことも可能 — ただしこれは dangling（未定義動作）
    // std::string& dangle() { std::string x = "tokyo"; return x; }  // x は関数終了で破棄 → 未定義動作
}