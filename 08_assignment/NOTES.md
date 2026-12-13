# 08 ノート — エラー処理

章 08 のワークシート。実行前に予想を書いて、実行後に観察を記録する。

## 1. 予想（実行前に書く）

- `Result<u32, String>` という戻り値の型は、呼び出し元に何を伝えるか？
- `Err` を処理しないとどうなるか（Rust と C++ で比べよ）。
- `Option<T>` は「欠損」をどう表すか？
- `Err` に対して `unwrap()` するとどうなるか？

## 2. コマンド

**経路 A（Raspberry Pi 5・ネイティブ）**

```bash
cd ~/rust-cpp-handson
g++ -std=c++17 08_assignment/cpp/main.cpp -o /tmp/cpp08 && /tmp/cpp08
rustc 08_assignment/rust/exercise.rs -o /tmp/rust08 && /tmp/rust08
# 実験 1: exercise.rs の `// println!(... unwrap())` のコメントを外してから再コンパイル・実行
```

**経路 B（Windows・Docker）**

```bash
# C++（C++17）
docker run --rm -v "$(pwd)/08_assignment/cpp:/src" gcc:13 sh -c "g++ -std=c++17 /src/main.cpp -o /tmp/main && /tmp/main"
# Rust
docker run --rm -v "$(pwd)/08_assignment/rust:/src" rust:alpine sh -c "rustc /src/exercise.rs -o /tmp/ex && /tmp/ex"
# 実験 1: exercise.rs の実験行のコメントを外してから
docker run --rm -v "$(pwd)/08_assignment/rust:/src" rust:alpine sh -c "rustc /src/exercise.rs -o /tmp/ex && /tmp/ex"
```

## 3. コードの在処

- C++: `08_assignment/cpp/main.cpp`（例外 try/catch + std::optional）
- Rust: `08_assignment/rust/exercise.rs`（Result / ? 演算子 / Option）

## 4. 実行して観察

両側を実行し、出力を記録せよ:
- `parse_age("abc")` は何を返すか？ RUST 側は `match` で、C++ 側は `catch` でどう処理したか？
- `describe_age("abc")` は何を返すか（`?` による伝播）: ____________
- 型シグネチャだけから「この関数は失敗しうる」と分かるのはどちらか（Rust / C++）: ____________
- C++ の `stoi("abc")` が投げる例外の `what()` は何か: ____________

## 5. 実験（観察点: 実行時 panic）

**実験 1（Err への unwrap）**: exercise.rs 62 行目の `// println!(... parse_age("abc").unwrap())` のコメントを外し、再コンパイル・実行する。

- 何が起きるか（panic メッセージ・終了コード）: ____________
- なぜ `Err` への `unwrap()` は「クラッシュ」経路になるのか: ____________
- C++ では同じ場面（例外を catch しない）で何が起きるか（`std::terminate`）: ____________
- `panic!` が適切なのはどんなときか（回復不能 vs `Result` で回復可能）: ____________

## 6. 説明（説明できるようになったら記入）

- `Result<T, E>` と `?` 演算子の仕組みと、C++ の例外（try/catch）との違い。
- `Option<T>` が「欠損」を型で表す仕組みと、C++ の `std::optional` との対応。
- `Result` と C++ の例外では、関数の戻り値の型から分かることがどう違うか。

## 次章

→ [`09_モジュールとテスト.md`](../09_モジュールとテスト.md)
