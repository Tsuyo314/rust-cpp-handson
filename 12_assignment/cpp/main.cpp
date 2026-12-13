// 12 性能観察: コピーと確保のコスト
//
// 観察点:
//   (1) コピー: 深いコピー（vector コピー）にはコストがかかる。参照によるアクセスは
//       それを免れる。
//   (2) 確保: 大小さまの個別確保は、一つの連続確保よりも遅い。
// これらは速度ランキングではない — コストは両言語に共通する。
//
// コンパイル / 実行（デフォルト最適化 -O0）:
//   g++ -std=c++17 main.cpp -o /tmp/ex12 && /tmp/ex12
#include <chrono>
#include <cstddef>
#include <cstdio>
#include <vector>

int main() {
    // (1) コピーのコスト
    const std::size_t n = 1'000'000; // 100万 long long = 8 MB
    const int m = 50;
    std::vector<long long> v(n, 1);

    // ウォームアップ
    for (int i = 0; i < 3; i++) {
        auto c = v;
        volatile long long s = c[0];
        (void)s;
    }

    long long sink = 0;
    auto a0 = std::chrono::steady_clock::now();
    for (int i = 0; i < m; i++) {
        auto c = v; // 深いコピー: 確保 + 全要素コピー
        sink += (long long)c.size();
    }
    auto a1 = std::chrono::steady_clock::now();

    auto b0 = std::chrono::steady_clock::now();
    for (int i = 0; i < m; i++) {
        const auto& r = v; // 参照: コピーなし
        volatile std::size_t sz = r.size();
        (void)sz;
    }
    auto b1 = std::chrono::steady_clock::now();

    double copy_ms = std::chrono::duration<double, std::milli>(a1 - a0).count();
    double ref_ms  = std::chrono::duration<double, std::milli>(b1 - b0).count();

    std::printf("(1) コピーのコスト（%zu MB, x%d）\n", n * sizeof(long long) / 1000000, m);
    std::printf("  コピー（深いコピー）: %.1f ms（平均 %.2f ms/コピー）\n", copy_ms, copy_ms / m);
    std::printf("  参照:               %.1f ms（平均 %.4f ms/アクセス）\n", ref_ms, ref_ms / m);

    // (2) 確保のコスト
    const std::size_t n2 = 100'000; // small sample count
    const int k = 5;

    // ウォームアップ
    for (int i = 0; i < 2; i++) {
        std::vector<long long*> b;
        b.reserve(n2);
        for (std::size_t j = 0; j < n2; j++) b.push_back(new long long(1));
        for (long long* p : b) delete p;
    }

    long long keep = 0;
    auto c0 = std::chrono::steady_clock::now();
    for (int i = 0; i < k; i++) {
        std::vector<long long*> boxes; // n2 個の個別確保
        boxes.reserve(n2);
        for (std::size_t j = 0; j < n2; j++) boxes.push_back(new long long(1));
        keep += (long long)boxes.size();
        for (long long* p : boxes) delete p; // n2 個の解放
    }
    auto c1 = std::chrono::steady_clock::now();

    auto d0 = std::chrono::steady_clock::now();
    for (int i = 0; i < k; i++) {
        std::vector<long long> one(n2, 1); // 一つの連続確保
        keep += (long long)one.size();
    }
    auto d1 = std::chrono::steady_clock::now();

    double many_ms = std::chrono::duration<double, std::milli>(c1 - c0).count();
    double one_ms  = std::chrono::duration<double, std::milli>(d1 - d0).count();

    std::printf("(2) 確保のコスト（%zu 小サンプル・x%d 回）\n", n2, k);
    std::printf("  個別確保（new x%zu）: %.1f ms\n", n2, many_ms);
    std::printf("  連続確保（vector）:   %.1f ms\n", one_ms);

    volatile long long used = sink + keep;
    (void)used;
    return 0;
}
