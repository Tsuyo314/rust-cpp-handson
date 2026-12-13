# 07 ノート — コレクションとスマートポインタ

章 07 のワークシート。実行前に予想を書いて、実行後に観察を記録する。

## 1. 予想（実行前に書く）

- `Box` と `unique_ptr` は、所有を何個が持つ？ move した後、元の変数は使えるか？
- `Rc` と `shared_ptr` は、所有の「個数」をどう管理するか？ いつデータが解放されるか？
- `Vec` と `vector` は、要素を誰が所有するか？ いつ解放されるか？
- ユニーク所有と共有所有の一番の違いは何か？

## 2. コマンド

**経路 A（Raspberry Pi 5・ネイティブ）**

```bash
cd ~/rust-cpp-handson
g++ -std=c++17 07_assignment/cpp/main.cpp -o /tmp/cpp07 && /tmp/cpp07
rustc 07_assignment/rust/exercise.rs -o /tmp/rust07 && /tmp/rust07
# 実験 1: exercise.rs の `// println!("box original: ...")` のコメントを外してから再コンパイル
```

**経路 B（Windows・Docker）**

```bash
# C++（C++17 で十分 — 章 06 の Concept は使わない）
docker run --rm -v "$(pwd)/07_assignment/cpp:/src" gcc:13 sh -c "g++ -std=c++17 /src/main.cpp -o /tmp/main && /tmp/main"
# Rust
docker run --rm -v "$(pwd)/07_assignment/rust:/src" rust:alpine sh -c "rustc /src/exercise.rs -o /tmp/ex && /tmp/ex"
# 実験 1: exercise.rs の実験行のコメントを外してから
docker run --rm -v "$(pwd)/07_assignment/rust:/src" rust:alpine sh -c "rustc /src/exercise.rs -o /tmp/ex"
```

## 3. コードの在処

- C++: `07_assignment/cpp/main.cpp`（unique_ptr / shared_ptr / vector）
- Rust: `07_assignment/rust/exercise.rs`（Box / Rc / Vec）

## 4. 実行して観察

両側を実行し、出力を記録せよ。参照カウント対応づけて観察せよ:
- Rust `Rc::strong_count` ↔ C++ `use_count` — カウントは 1→2→3→2→1 と変化する。clone/copy で +1、drop/reset/スコープ end で −1。
- カウントが 0 になったとき、データはどうなるか？
- `Box` / `unique_ptr`（ユニーク所有）と `Rc` / `shared_ptr`（共有所有）は、所有の個数で何が違うか？

## 5. 実験（コンパイル時拒否が観察点）

**実験 1（Box は move 専用）**: exercise.rs 22 行目の `// println!("box original: {b}");` のコメントを外し、再コンパイルする。

- エラーコード: ____________
- なぜ move 後の `b` は使えないのか（`Box` のユニーク所有との関係）: ____________
- エラーの help が提案する `b.clone()` は何をするか: ____________
- C++ では同じ場面（所有を move した後）で何が起きるか（`unique_ptr` は move 専用）: ____________

## 6. 説明（説明できるようになったら記入）

- ユニーク所有（Box / unique_ptr）と共有所有（Rc / shared_ptr）の違いと、解放責任の所在。
- 参照カウントの仕組みと、いつデータが解放されるか。
- Vec / vector が所有コレクションとしてどう振る舞うか（要素の所有と解放）。

## 次章

→ [`08_エラー処理.md`](../08_エラー処理.md)