# 04 ノート — 寿命と解放

章 04 のワークシート。実行前に予想を書いて、実行後に観察を記録する。

## 1. 予想（実行前に書く）

- C++: `delete p;` の後に、もう一度 `delete p;` するとどうなると思うか？ ASan をつけると何が起きる？
- C++: RAII（Counter）の例では、`value` の解放は誰がやるか？ 手動で `delete` を書くのは必要か？
- Rust: Rust のコードに `delete` / `free` の呼び出しはどこにあるか？ `b`（Box）はいつ解放されるか？
- Rust: なぜ Rust では「double-free（二重解放）」を書きようがないのか？

## 2. コマンド

**経路 A（Raspberry Pi 5・ネイティブ）**

```bash
cd ~/rust-cpp-handson
g++ -std=c++17 04_assignment/cpp/main.cpp -o /tmp/cpp04 && /tmp/cpp04
rustc 04_assignment/rust/exercise.rs -o /tmp/rust04 && /tmp/rust04
# 実験: main.cpp 末尾の "// delete p;" のコメントを外してから ASan 付きで再コンパイル
g++ -std=c++17 -fsanitize=address 04_assignment/cpp/main.cpp -o /tmp/exp04 && /tmp/exp04
```

**経路 B（Windows・Docker）**

```bash
# C++（通常実行）
docker run --rm -v "$(pwd)/04_assignment/cpp:/src" gcc:13 sh -c "g++ -std=c++17 /src/main.cpp -o /tmp/main && /tmp/main"
# Rust
docker run --rm -v "$(pwd)/04_assignment/rust:/src" rust:alpine sh -c "rustc /src/exercise.rs -o /tmp/ex && /tmp/ex"
# 実験: main.cpp 末尾の "// delete p;" のコメントを外してから（ASan 付き）
docker run --rm -v "$(pwd)/04_assignment/cpp:/src" gcc:13 sh -c "g++ -std=c++17 -fsanitize=address /src/main.cpp -o /tmp/exp && /tmp/exp"
```

## 3. コードの在処

- C++: `04_assignment/cpp/main.cpp`
- Rust: `04_assignment/rust/exercise.rs`

## 4. 実行して観察

両側を実行し、出力を記録せよ。対応づけて観察せよ:
- C++ `manual`（new/delete）↔ Rust `box` — 解放の呼び出しは誰が書くか？
- C++ `raii`（Counter デストラクタ）↔ Rust `raii`（Logger の Drop）— 解放はいつ走るか？
- Rust: 解放処理はコードのどこにあるか？（`delete`/`free` は存在しない — 自動）

## 5. 実験（ASan の実行時検出が観察点）

main.cpp 末尾の `// delete p;` のコメントを外し、ASan 付きで再コンパイルして実行する（コマンドは節 2 参照）。
ASan が報告するものを記録せよ:

- エラーの種類: ____________
- レポートの SUMMARY 行: ______________________________________
- レポートには 3 つのスタックが出る:「どこで二重解放したか / どこで最初に解放したか / どこで確保したか」— それぞれ は何を指しているか？ ______________________________________

## 6. 説明（説明できるようになったら記入）

- C++ では解放の責任は誰にあるか？ 手動 new/delete の落とし穴は何か？
- RAII（デストラクタ）は手動 new/delete をどう改善するか？
- なぜ Rust では「double-free」を書きようがないのか？ 何が保証しているのか？
- ASan のレポート（確保スタック / 解放元スタックトレース）はどのように読むか？

## 次章

→ [`05_借用の規則.md`](../05_借用の規則.md)
