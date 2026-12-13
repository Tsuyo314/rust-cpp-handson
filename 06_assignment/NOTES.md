# 06 ノート — 構造体とトレイト

章 06 のワークシート。実行前に予想を書いて、実行後に観察を記録する。

## 1. 予想（実行前に書く）

- Rust のメソッドレシーバ `&self` / `&mut self` / `self` は、それぞれ所有権をどう扱うか？
- `self`（所有を値で取る）メソッドを呼んだ後、その構造体はまだ使えるか？
- C++ のメソッドを呼んだ後、オブジェクトは使えるか？ 2 言語どう違うか？
- Rust のトレイトと C++20 の Concept は、なぜ似ていると言われるか？

## 2. コマンド

**経路 A（Raspberry Pi 5・ネイティブ）**

```bash
cd ~/rust-cpp-handson
g++ -std=c++20 06_assignment/cpp/main.cpp -o /tmp/cpp06 && /tmp/cpp06
rustc 06_assignment/rust/exercise.rs -o /tmp/rust06 && /tmp/rust06
# 実験 1: exercise.rs 末尾の `// println!("greet after: ...")` のコメントを外してから再コンパイル
```

**経路 B（Windows・Docker）**

```bash
# C++（C++20 が必要 — Concept を使うため）
docker run --rm -v "$(pwd)/06_assignment/cpp:/src" gcc:13 sh -c "g++ -std=c++20 /src/main.cpp -o /tmp/main && /tmp/main"
# Rust
docker run --rm -v "$(pwd)/06_assignment/rust:/src" rust:alpine sh -c "rustc /src/exercise.rs -o /tmp/ex && /tmp/ex"
# 実験 1: exercise.rs 末尾の実験行のコメントを外してから
docker run --rm -v "$(pwd)/06_assignment/rust:/src" rust:alpine sh -c "rustc /src/exercise.rs -o /tmp/ex"
```

## 3. コードの在処

- C++: `06_assignment/cpp/main.cpp`（C++20 Concept 付き）
- Rust: `06_assignment/rust/exercise.rs`

## 4. 実行して観察

両側を実行し、出力を記録せよ。対応づけて観察せよ:
- C++ `greet after` ↔ Rust の実験 — C++ は `describe()` の後も `u` が使える。Rust ではどうなるか？
- Rust: `&self` / `&mut self` / `self` の 3 レシーバは、それぞれ何をする？
- トレイト `Summary` と Concept `HasDescribe` は、なぜ同じ役割とえられるか？

## 5. 実験（コンパイル時拒否が観察点）

**実験 1（self は move する）**: exercise.rs 末尾の `// println!("greet after: {}", u.greet());` のコメントを外し、再コンパイルする。

- エラーコード: ____________
- なぜ move されるのか（`Copy` トレイトとの関係）: ____________
- エラーの note が指すレシーバ（`fn describe(self)`）: ____________
- C++ では同じ場面で何が起きるか（main.cpp の `greet after` 参照）: ____________

## 6. 説明（説明できるようになったら記入）

- `&self` / `&mut self` / `self` の 3 レシーバの違いと、所有権の扱い。
- なぜ Rust の構造体は既定で move されるのか（C++ との対比）。
- トレイトとジェネリクス（C++20 Concept / テンプレート）の対応と、コンパイル時チェックの位置。

## 次章

→ [`07_コレクションとスマートポインタ.md`](../07_コレクションとスマートポインタ.md)