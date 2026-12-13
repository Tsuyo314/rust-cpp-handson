// 04 ハンズオン（C++ 側）— 寿命と解放、Rust との対比
//
// お題: 解放は誰がいつ？ C++ の new/delete（手動）・RAII（デストラクタ）と Rust（自動解放）を対比する。
//
// ハンズオンコード — 章 04 と同一。そのままコンパイル・実行:
//   g++ -std=c++17 main.cpp -o main && ./main
//
// 「壊す」実験が 1 つある（ASan で double-free を実行時検出する）:
//   main の末尾の "// delete p;" の行のコメントを外し、ASan で再コンパイル:
//   g++ -std=c++17 -fsanitize=address main.cpp -o exp && ./exp
//
// 実行前に NOTES.md 節 1 に予想を書いてください。

#include <iostream>

// RAII: コンストラクタで資源を獲得し、デストラクタで解放する。
// スコープを抜けるとデストラクタが自動で呼ばれる — 手動 delete は不要。
struct Counter {
    int* value;
    Counter(): value(new int(0)) { std::cout << "  Counter: 確保（コンストラクタ）\n"; }
    ~Counter() { delete value; std::cout << "  Counter: 解放（デストラクタ・自動）\n"; }
};

int main() {
    // 1. 手動 new/delete: 自分で解放する — 間違いやすい（解放忘れ・二重解放・解放後の使用）
    int* p = new int(42);
    std::cout << "manual: *p=" << *p << "\n";
    delete p;                                  // 手動解放 — ちょうど 1 回
    std::cout << "manual: delete 済み（p は dangling）\n";

    // 2. RAII: スコープを抜けるとデストラクタが自動で解放
    std::cout << "raii: ブロックに入る\n";
    {
        Counter c;                             // コンストラクタで確保
        std::cout << "raii: ブロック内\n";
    }                                          // ここでデストラクタが自動解放
    std::cout << "raii: ブロック外（c は解放済み）\n";

    // ← 実験: 次の行のコメントを外す → double-free（§1 で p は delete 済み）
    // delete p;

    return 0;
}
