# 03 ノート — コピーと参照

章 03 のワークシート。実行前に予想を書いて、実行後に観察を記録する。

## 1. 予想（実行前に書く）

- C++: `std::string b = a;`（コピー）と `std::string& r = a;`（参照）は何が違う？ 変更して実体 `a` に反映されるのはどちら？
- Rust: `let b = a.clone();` の後、`b` を変更しても `a` は変わるか？
- Rust: `&e`（不変参照）を関数に渡した後、`e` はまだ使えるか？（ch01 で値渡しは move されたのと比べてみよう）
- 実験: `let r2 = &e; r2.push_str("!");` のコメントを外してコンパイルすると、どうなると思うか？

## 2. コマンド

**経路 A（Raspberry Pi 5・ネイティブ）**

```bash
cd ~/rust-cpp-handson
g++ -std=c++17 03_assignment/cpp/main.cpp -o /tmp/cpp03 && /tmp/cpp03
rustc 03_assignment/rust/exercise.rs -o /tmp/rust03 && /tmp/rust03
```

**経路 B（Windows・Docker）**

```bash
# C++
docker run --rm -v "$(pwd)/03_assignment/cpp:/src" gcc:13 g++ -std=c++17 /src/main.cpp -o /tmp/main && /tmp/main
# Rust
docker run --rm -v "$(pwd)/03_assignment/rust:/src" rust:alpine sh -c "rustc /src/exercise.rs -o /tmp/ex && /tmp/ex"
```

## 3. コードの在処

- C++: `03_assignment/cpp/main.cpp`
- Rust: `03_assignment/rust/exercise.rs`

## 4. 実行して観察

両側を実行し、出力を記録せよ。対応づけて観察せよ:
- C++ `copy`（=）↔ Rust `clone` — 独立したコピー
- C++ `ref`（&）↔ Rust `&mut` 参照 — 別名
- Rust `borrow`（&T）— 読み取り専用 borrow、move されない（C++ に対応する概念なし）

## 5. 実験（コンパイル時エラーが観察点）

Rust 側の最後の行（`let r2 = &e; r2.push_str("!");`）のコメントを外して再コンパイル。
エラーコードとメッセージを記録せよ:

- エラーコード: ____________
- メッセージ: ______________________________________

## 6. 説明（説明できるようになったら記入）

- `clone` と `&T` / `&mut T` は、それぞれいつ使うのか？
- Rust の参照と C++ の参照（`&`）は何が違うのか？
- 参照を渡すと所有権が「move」しないのはなぜか（ch01 との対比）？

## 次章

→ [`04_寿命と解放.md`](../04_寿命と解放.md)
