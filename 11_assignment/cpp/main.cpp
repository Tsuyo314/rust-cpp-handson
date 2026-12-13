// 11章 安全性の境界 — C++ 側
// Rust と同じ論理バグ: sum_to(5) は本来 15 だが 10 を返す。
// C++ は未定義動作（メモリエラー）と論理バグの両方を許す。
// Rust の safe コードは未定義動作を防ぐが、論理バグは防がない。
#include <iostream>

int sum_to(int n) {
    int sum = 0;
    for (int i = 0; i < n; i++) {   // 論理バグ: 1 から n まで足すべき（i=1, i<=n）
        sum += i;
    }
    return sum;
}

int main() {
    std::cout << "sum_to(5) = " << sum_to(5) << std::endl;   // 10（誤り）
    // 注: C++ はメモリエラー（未定義動作）も許す — Rust の safe コードはそれを防ぐ。
    return 0;
}
