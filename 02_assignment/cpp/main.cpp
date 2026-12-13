// 02 ハンズオン（C++ 側）— 基本文法と関数、Rust との対比
//
// お題: C++ の 変数・型・関数・制御構造の書き方 — Rust 側（exercise.rs）と対比して観察する。
//
// ハンズオンコード — 章 02 と同一。そのままコンパイル・実行:
//   g++ -std=c++17 main.cpp -o main
//   ./main
// 期待出力: NOTES.md 節 5（Pi 5 / g++ 14.2 で検証済み）
//
// 実行前に NOTES.md 節 2 に予想を書いてください。

#include <iostream>

// 関数: 戻り値の型を明示する必要がある。Rust のような「最後の式 = 戻り値」は無い
int add(int a, int b) {
    return a + b;
}

int main() {
    // 1. 変数: C++ は デフォルトで mutable。不変にするには const
    int x = 5;
    x = 10;                 // OK — デフォルトで mutable
    const int c = 5;
    // c = 10;              // ← コンパイルエラー: const への代入（Rust の let も同じ — exercise.rs 参照）

    std::cout << "x = " << x << ", c = " << c << "\n";

    // 2. 基本の型
    int i = 42;
    double d = 3.14;
    char ch = 'A';
    std::cout << "i = " << i << ", d = " << d << ", ch = " << ch << "\n";

    // 3. 関数呼び出し
    std::cout << "add(2, 3) = " << add(2, 3) << "\n";

    // 4. switch: 網羅性チェックは無い（default が必要、break で貫通防止）
    int n = 2;
    switch (n) {
        case 1: std::cout << "n is one\n";   break;
        case 2: std::cout << "n is two\n";   break;
        default: std::cout << "n is other\n"; break;
    }

    // 5. for ループ（Rust の for k in 0..5 と対比）
    int total = 0;
    for (int k = 0; k < 5; ++k) total += k;
    std::cout << "sum 0..4 = " << total << "\n";

    return 0;
}