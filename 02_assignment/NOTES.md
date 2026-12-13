# ワークシート — 基本文法と関数（章 02）

教材: Rust Book ch3「Common Programming Concepts」— C++ と対比して読む。
このシートは各自が書く（予想・観察・説明）。コードはハンズオン形式（実装済み — 章とコードファイル参照）。

## コマンド（両経路）

C++ 側（ネイティブ g++）:

    cd 02_assignment/cpp
    g++ -std=c++17 main.cpp -o main
    ./main

Rust 側 — Windows（コンテナ rust:alpine）:

    docker run --rm -v <リポジトリの絶対パス>/02_assignment:/work -w /work rust:alpine sh -c 'rustc rust/exercise.rs -o /tmp/ex && /tmp/ex'

Rust 側 — Raspberry Pi 5（ネイティブ、Docker 不要）:

    rustc rust/exercise.rs -o /tmp/ex && /tmp/ex

注意: Docker Desktop のエンジンが起動していること（docker info で確認）。Pi 経路は `準備手順_Pi.md` 参照。

## 1. 予想（実行する前に）

お題: Rust と C++ で、変数・可変性・関数・制御構造の書き方の違いを観察する。

- C++: `int x` のデフォルトの可変性は？ `const int c` は？ ── 予想と理由:

  （ここに書く）

- Rust: `let x`（デフォルト不変）に代入（`x = 10`）するとどうなる？ ── 予想と理由:

  （ここに書く）

- Rust: `match` から `_` アームを抜く（網羅でない）とどうなる？ ── 予想と理由:

  （ここに書く）

## 2. コード（準備済み — ハンズオン形式）

- cpp/main.cpp — C++ 版（そのままコンパイル・実行できる）
- rust/exercise.rs — Rust 版（コンパイル成功して実行される。「壊す」実験 2 つ付き）

同じコードは章 02 の §コード にある。

## 3. コンパイル・実行 ＋「壊す」実験

上のコマンドを実行し、結果を記録する:

- 通常実行 — C++ の出力:

- 通常実行 — Rust の出力:

- 実験 (a): rust/exercise.rs の 1 番目の代入行のコメントを外す → どのエラー？（エラーコードとメッセージを記録）:

- 実験 (b): rust/exercise.rs の match の `_` アームを 1 本削る → どのエラー？（エラーコードとメッセージを記録）:

## 4. 図と言葉で説明（完了条件）

章の概念図（img/02_let_vs_cpp.svg）を参照。「言葉」側の説明を書く:

- なぜ Rust は デフォルト不変（let）なのか？ C++（デフォルト可変・const が例外）とどう違う？
- なぜ match は網羅性が要るのに switch は要らない？ コンパイラは何を保証する？
- shadowing とは何か？ C++ の 再宣言・再代入 とどう違う？

（ここに書く — これが章の終了条件）

## 次章

→ [`03_コピーと参照.md`](../03_コピーと参照.md)