// 第10章: マクロ — C++ の #define（テキスト置換）
// #define は「盲目的なテキスト置換」— 型検査も構文解析もしない。
// 対比: Rust の macro_rules! はパターンマッチ、#[derive] はトレイト自動実装。

#include <iostream>

#define SQUARE(x) x * x          // 注意: x に括弧がない — 典型的なバグ

int main() {
    std::cout << "SQUARE(5) = " << SQUARE(5) << std::endl;               // 25
    std::cout << "SQUARE(2 + 3) = " << SQUARE(2 + 3) << std::endl;       // ← 2 + 3 * 2 + 3 に展開される
    // 修正: #define SQUARE(x) ((x) * (x)) → 括弧で優先順位バグを防ぐ
    return 0;
}