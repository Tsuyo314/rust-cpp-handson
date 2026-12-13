// ハンズオン（C++ 側）— Rust Book 4.1 との対比
//
// お題: 同じ文字列を別の変数へ代入した後、元と先の両方を使えるか？
//
// ハンズオンコード — 章 §3 と同一。そのままコンパイル・実行:
//   g++ -std=c++17 main.cpp -o main
//   ./main
// 期待出力: tokyo / tokyo（コピー意味論 — 両方とも使える）
//
// 実行前に NOTES.md 節 2 に予想を書いてください。

#include <iostream>
#include <string>

int main() {
    std::string s = "tokyo";      // 1. 文字列を作る
    std::string t = s;            // 2. 代入 — コピー（中身が複製される）
    std::cout << s << std::endl;  // 3. 両方を使う
    std::cout << t << std::endl;
    return 0;
}