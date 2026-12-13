# 10 ノート — マクロ

章 10 のワークシート。実行前に予想を書いて、実行後に観察を記録する。

## 1. 予想（実行前に書く）

- Rust の `square!(2 + 3)` はどう展開され、結果はいくつ？ 25 か 11 か。
- C++ の `SQUARE(2 + 3)` はどう展開され、結果はいくつ？ なぜそうなるか。
- `macro_rules!` と `#[derive]` はそれぞれ何をする？ どう違うか。

## 2. コマンド

**経路 A（Raspberry Pi 5・ネイティブ）**

```bash
cd ~/rust-cpp-handson
g++ -std=c++17 10_assignment/cpp/main.cpp -o /tmp/cpp10 && /tmp/cpp10
rustc 10_assignment/rust/exercise.rs -o /tmp/rust10 && /tmp/rust10
```

**経路 B（Windows・Docker）**

```bash
# C++（C++17）
docker run --rm -v "$(pwd)/10_assignment/cpp:/src" gcc:13 sh -c "g++ -std=c++17 /src/main.cpp -o /tmp/main && /tmp/main"
# Rust
docker run --rm -v "$(pwd)/10_assignment/rust:/src" rust:alpine sh -c "rustc /src/exercise.rs -o /tmp/ex && /tmp/ex"
```

## 3. コードの在処

- C++: `10_assignment/cpp/main.cpp`（#define — テキスト置換）
- Rust: `10_assignment/rust/exercise.rs`（macro_rules! + #[derive]）

## 4. 実行して観察

両側を実行し、出力を記録せよ:
- Rust の `square!(2 + 3)` の結果: ____________
- C++ の `SQUARE(2 + 3)` の結果: ____________
- それぞれどう展開されるか（Rust の `$x:expr` と C++ のテキスト置換）: ____________
- `#[derive(Debug)]` / `#[derive(Clone)]` は何を自動実装するか（Rust）: ____________

## 5. 実験（観察点: マクロ展開の違い）

**実験 1（テキスト置換の優先順位バグ）**: Rust の `square!(2 + 3)` と C++ の `SQUARE(2 + 3)` の結果を比べる。

- Rust の結果と、その理由（macro_rules! は `$x:expr` を単位として捕まえる）: ____________
- C++ の結果と、その理由（#define は盲目的なテキスト置換 — `2 + 3 * 2 + 3` になる）: ____________
- C++ を直すにはどうするか（括弧を足す — `((x) * (x))`）: ____________
- この観察から、macro_rules! と #define の違いについてどう言えるか: ____________

## 6. 説明（説明できるようになったら記入）

- macro_rules!（パターンマッチ — 「コードを書くコード」）と C++ の #define（テキスト置換）の違い。
- #[derive]（トレイトの自動実装）の役割と、C++ での対応状況。
- マクロを使う場面と、使いすぎのリスク。

## 次章

→ [`11_安全性の境界.md`](../11_安全性の境界.md)