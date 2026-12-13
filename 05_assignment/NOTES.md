# 05 ノート — 借用の規則

章 05 のワークシート。実行前に予想を書いて、実行後に観察を記録する。

## 1. 予想（実行前に書く）

- C++: 同じオブジェクトへの「参照」と「ポインタ」を同時に持てるか？ コンパイラはチェックするか？
- Rust: 不変参照 &T は何個まで同時持てる？ 可変参照 &mut T は何個まで？
- Rust: &T と &mut T を同時に持とうとするとどうなるか？
- Rust: 関数が局所変数への参照を返しようとするとどうなるか？

## 2. コマンド

**経路 A（Raspberry Pi 5・ネイティブ）**

```bash
cd ~/rust-cpp-handson
g++ -std=c++17 05_assignment/cpp/main.cpp -o /tmp/cpp05 && /tmp/cpp05
rustc 05_assignment/rust/exercise.rs -o /tmp/rust05 && /tmp/rust05
# 実験 1: exercise.rs の【実験 1】の 3 行のコメントを外してから再コンパイル
# 実験 2: exercise.rs の【実験 2】（dangle 関数）のコメントを外してから再コンパイル
```

**経路 B（Windows・Docker）**

```bash
# C++（通常実行）
docker run --rm -v "$(pwd)/05_assignment/cpp:/src" gcc:13 sh -c "g++ -std=c++17 /src/main.cpp -o /tmp/main && /tmp/main"
# Rust
docker run --rm -v "$(pwd)/05_assignment/rust:/src" rust:alpine sh -c "rustc /src/exercise.rs -o /tmp/ex && /tmp/ex"
# 実験 1: exercise.rs の【実験 1】の 3 行のコメントを外してから
docker run --rm -v "$(pwd)/05_assignment/rust:/src" rust:alpine sh -c "rustc /src/exercise.rs -o /tmp/ex"
# 実験 2: exercise.rs の【実験 2】（dangle 関数）のコメントを外してから
docker run --rm -v "$(pwd)/05_assignment/rust:/src" rust:alpine sh -c "rustc /src/exercise.rs -o /tmp/ex"
```

## 3. コードの在処

- C++: `05_assignment/cpp/main.cpp`
- Rust: `05_assignment/rust/exercise.rs`

## 4. 実行して観察

両側を実行し、出力を記録せよ。対応づけて観察せよ:
- C++ `alias`（参照 + ポインタの同居）↔ Rust【実験 1】— C++ は許可する、Rust ではどうなるか？
- Rust: 不変参照 &T は何個同時持てる？ 可変参照 &mut T は何個まで？

## 5. 実験（コンパイル時拒否が観察点）

**実験 1（排他性）**: exercise.rs の【実験 1】の 3 行（`let r = &t;` / `let m = &mut t;` / `println!`）のコメントを外し、再コンパイルする。

- エラーコード: ____________
- エラーメッセージ: ____________
- エラー内の 3 行の注釈（どの借用がどこで起き、どこで使われるか）: ____________

**実験 2（dangling / ライフタイム）**: exercise.rs の【実験 2】（dangle 関数）のコメントを外し、再コンパイルする。

- エラーコード: ____________
- エラーが言う「返す参照の向き先がない」理由: ____________
- コンパイラが示す修正案は何か？ ____________

## 6. 説明（説明できるようになったら記入）

- 借用の規則とは何か？ なぜ &mut T は排他なのか？
- なぜ Rust は局所変数への参照を返すことを拒否するのか？ ライフタイムとは何か？
- C++ とどう違うか？ C++ にこのチェックがないと何が起きうるか？

## 次章

→ [`06_構造体とトレイト.md`](../06_構造体とトレイト.md)