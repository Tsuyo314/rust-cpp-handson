// 07 ハンズオン（C++ 側）— コレクションとスマートポインタ
//
// お題: 解放責任の所在はどこか —
//       unique_ptr（ユニーク所有）/ shared_ptr（共有所有・参照カウント）/ vector（所有コレクション）。
//
// ハンズオンコード — 章 07 と同一。そのままコンパイル・実行:
//   g++ -std=c++17 main.cpp -o main && ./main
//
// 実行前に NOTES.md 節 1 に予想を書いてください。

#include <iostream>
#include <memory>
#include <string>
#include <vector>

int main() {
    // 1. unique_ptr — ユニーク所有: move 専用、デストラクタで解放。
    auto up = std::make_unique<std::string>("tokyo");
    std::cout << "unique_ptr: " << *up << std::endl;
    // unique_ptr は move 専用 — コピーできない（auto up2 = up; はコンパイルエラー）。
    // 所有を移すには auto up2 = std::move(up); — up は空になる。

    // 2. shared_ptr — 共有所有: 参照カウント、0 になったら解放。
    auto a = std::make_shared<std::string>("shared");
    std::cout << "shared count (new):   " << a.use_count() << std::endl;   // 1
    auto r1 = a;                       // コピー — カウント +1
    std::cout << "shared count (copy):  " << a.use_count() << std::endl;   // 2
    {
        auto r2 = a;
        std::cout << "shared count (inner): " << a.use_count() << std::endl; // 3
    }   // r2 はここで破棄される
    std::cout << "shared count (scope): " << a.use_count() << std::endl;   // 2
    r1.reset();
    std::cout << "shared count (reset): " << a.use_count() << std::endl;   // 1
    // 最後の shared_ptr が消えるとカウント 0 になり、データが解放される

    // 3. vector — 所有コレクション: 要素を所有し、デストラクタで解放。
    std::vector<int> v = {1, 2, 3};
    v.push_back(4);
    std::cout << "vector size: " << v.size() << std::endl;

    return 0;
}