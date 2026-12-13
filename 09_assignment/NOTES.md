# 09 ノート — モジュールとテスト

章 09 のワークシート。実行前に予想を書いて、実行後に観察を記録する。

## 1. 予想（実行前に書く）

- `mod greet` 内の `pub fn hello` と `fn secret`（pub なし）は何が違う？ 呼び出し元にそれぞれ何を許すか？
- モジュール外から非公開項目（secret）を呼ぶとどうなるか（Rust と C++ で比べよ）。
- Rust のテストはどのように実行するか？ C++ の `assert` と何が違うか？

## 2. コマンド

**経路 A（Raspberry Pi 5・ネイティブ）**

```bash
cd ~/rust-cpp-handson
g++ -std=c++17 09_assignment/cpp/main.cpp -o /tmp/cpp09 && /tmp/cpp09
rustc 09_assignment/rust/exercise.rs -o /tmp/rust09 && /tmp/rust09
# テスト実行
rustc --test 09_assignment/rust/exercise.rs -o /tmp/rust09t && /tmp/rust09t
# 実験: exercise.rs の `// println!(... greet::secret())` のコメントを外してから再コンパイル・実行
```

**経路 B（Windows・Docker）**

```bash
# C++（C++17）
docker run --rm -v "$(pwd)/09_assignment/cpp:/src" gcc:13 sh -c "g++ -std=c++17 /src/main.cpp -o /tmp/main && /tmp/main"
# Rust（通常実行）
docker run --rm -v "$(pwd)/09_assignment/rust:/src" rust:alpine sh -c "rustc /src/exercise.rs -o /tmp/ex && /tmp/ex"
# Rust（テスト実行）
docker run --rm -v "$(pwd)/09_assignment/rust:/src" rust:alpine sh -c "rustc --test /src/exercise.rs -o /tmp/extest && /tmp/extest"
# 実験: exercise.rs の実験行のコメントを外してから
docker run --rm -v "$(pwd)/09_assignment/rust:/src" rust:alpine sh -c "rustc /src/exercise.rs -o /tmp/ex && /tmp/ex"
```

## 3. コードの在処

- C++: `09_assignment/cpp/main.cpp`（名前空間 + assert）
- Rust: `09_assignment/rust/exercise.rs`（mod / pub / private + #[test]）

## 4. 実行して観察

両側を実行し、出力を記録せよ:
- `pub fn hello` と `fn secret`（pub なし）はそれぞれ、モジュール外からどう扱えるか: ____________
- 通常実行で出力されるもの（Rust 側）: ____________
- C++ 側は `greet::secret()` を直接呼べるか（Rust と比べよ）: ____________
- テストはどのように実行し、何件成功するか（`rustc --test` / `cargo test`）: ____________

## 5. 実験（観察点: コンパイル時拒否 E0603）

**実験 1（非公開項目の呼び出し）**: exercise.rs 29 行目の `// println!(... greet::secret())` のコメントを外し、再コンパイル・実行する。

- 何が起きるか（エラーメッセージ・終了コード）: ____________
- なぜ拒否されるか（可視性の規則 — pub と private）: ____________
- C++ では同じ場面（名前空間内の「非公開」関数を呼ぶ）で何が起きるか: ____________

## 6. 説明（説明できるようになったら記入）

- Rust と C++ で、`main` から `greet::secret()` を呼んだ結果が異なる理由。
- Rust のテスト（#[test] / #[cfg(test)] / cargo test）の仕組みと、C++ の assert との違い。
- クレートとは何か（ビルドの単位 — 二進クレート / ライブラリクレート）。

## 次章

→ [`10_マクロ.md`](../10_マクロ.md)
