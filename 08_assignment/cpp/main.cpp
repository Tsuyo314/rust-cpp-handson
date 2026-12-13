// 08 ハンズオン（C++ 側）— エラー処理
//
// お題: 例外（try / catch）と std::optional —
//       Rust の Result / Option と対比する。
//
// ハンズオンコード — 章 08 と同一。そのままコンパイル・実行:
//   g++ -std=c++17 main.cpp -o main && ./main
//
// 実行前に NOTES.md 節 1 に予想を書いてください。

#include <iostream>
#include <optional>
#include <stdexcept>
#include <string>
#include <vector>

// 失敗しうる関数: 例外を投げる（C++ スタイル）。
// 注意: 戻り値の型（int）だけからは「失敗しうる」が分からない。
int parse_age(const std::string& s) {
    return std::stoi(s);   // 不正入力なら std::invalid_argument を投げる
}

// 「無さ」を返す関数: std::optional を返す。
std::optional<int> find_first_even(const std::vector<int>& nums) {
    for (int n : nums) {
        if (n % 2 == 0) {
            return n;
        }
    }
    return std::nullopt;
}

int main() {
    // 例外: try / catch で処理する。
    try {
        int age = parse_age("30");
        std::cout << "parse ok: " << age << std::endl;
    } catch (const std::exception& e) {
        std::cout << "parse err: " << e.what() << std::endl;
    }

    // 例外が飛ぶ: catch しないと std::terminate（プログラム終了）になる。
    try {
        int age = parse_age("abc");   // 投げる
        std::cout << "parse ok: " << age << std::endl;
    } catch (const std::invalid_argument& e) {
        std::cout << "parse err: " << e.what() << std::endl;
    }

    // optional: has_value / value_or で確認する。
    std::vector<int> nums = {1, 3, 4, 6};
    auto first = find_first_even(nums);
    if (first.has_value()) {
        std::cout << "first even: " << *first << std::endl;
    } else {
        std::cout << "no even" << std::endl;
    }
    std::cout << "value_or: " << find_first_even({1, 3, 5}).value_or(-1) << std::endl;

    return 0;
}