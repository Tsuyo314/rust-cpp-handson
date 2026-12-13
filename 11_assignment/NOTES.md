# 11 ノート — 安全性の境界

章 11 のワークシート。実行前に予想を書いて、実行後に観察を記録する。

## 1. 予想（実行前に書く）

- Rust の `sum_to(5)` はどうなる？ 10 か 15 か。
- この誤った結果を Rust は防いでくれるのか？ 防がないとすれば、なぜか。
- `unsafe` の例（生ポインタの参照）はどうなる？
- C++ の `sum_to(5)` はどうなる？

## 2. コマンド

**経路 A（Raspberry Pi 5・ネイティブ）**

```bash
cd ~/rust-cpp-handson
g++ -std=c++17 11_assignment/cpp/main.cpp -o /tmp/cpp11 && /tmp/cpp11
rustc 11_assignment/rust/exercise.rs -o /tmp/rust11 && /tmp/rust11
```

**経路 B（Windows・Docker）**

```bash
# C++（C++17）
docker run --rm -v "$(pwd)/11_assignment/cpp:/src" gcc:13 sh -c "g++ -std=c++17 /src/main.cpp -o /tmp/main && /tmp/main"
# Rust
docker run --rm -v "$(pwd)/11_assignment/rust:/src" rust:alpine sh -c "rustc /src/exercise.rs -o /tmp/ex && /tmp/ex"
```

## 3. コードの在処

- C++: `11_assignment/cpp/main.cpp`（Rust と同じ論理バグ）
- Rust: `11_assignment/rust/exercise.rs`（論理バグ + unsafe の例）

## 4. 実行して観察

両側を実行し、出力を記録せよ:
- Rust の `sum_to(5)` の結果: ____________
- C++ の `sum_to(5)` の結果: ____________
- その結果は正しいか。誤っているなら、なぜ誤りか: ____________
- Rust の `unsafe` の例（生ポインタの参照）の結果: ____________
- panic やエラー（未定義動作）は起きたか: ____________

## 5. 実験（観察点: メモリ安全の境界）

**実験 1（論理バグ — メモリ安全は論理バグを防がない）**: `sum_to(5)` は本来 15 になるはずだが、実際はどうなるか。

- Rust の結果と、それが誤っている理由（range の `0..n` は `1..=n` であるべき）: ____________
- Rust はこの誤りを防いでくれるか？ 防がないとすれば、なぜか: ____________
- Rust の保証「未定義動作をしないこと」とは何か。「プログラムが正しいこと」とはなぜ違うか: ____________
- `unsafe` の例 — なぜ `unsafe` が必要で、どんな責任を伴うか: ____________
- この観察から、メモリ安全の境界についてどう言えるか: ____________

## 6. 説明（説明できるようになったら記入）

- メモリ安全は何を防ぎ（未定義動作）、何は防がないのか（論理バグ）。
- Rust の保証が「未定義動作をしないこと」であって「プログラムが正しいこと」ではない、という意味。
- `unsafe` の役割と、それが伴う責任。
- メモリ安全 ≠ セキュリティ全体 — 論理バグがセキュリティ問題になり得る理由。

## 次章

→ [`12_性能観察.md`](../12_性能観察.md)
