# ワークシート — 代入と所有権

教材: Rust Book 4.1「What Is Ownership?」（所有権の規則、変数のスコープ、String の代入・move）。
このシートは各自が書く（予想・観察・説明）。コードはハンズオン形式（実装済み — 章 §3/§7 とコードファイル参照）。

## コマンド（実機検証済み）

C++ 側（ネイティブ g++）:

    cd <リポジトリの絶対パス>/01_assignment/cpp
    g++ -std=c++17 main.cpp -o main
    ./main

Rust 側（コンテナ、rust:alpine）:

    docker run --rm -v <リポジトリの絶対パス>/01_assignment:/work -w /work rust:alpine sh -c 'rustc rust/exercise.rs -o /tmp/ex && /tmp/ex'

注意: -v のパスにスペースを含む場合はクォートで囲む。Docker Desktop のエンジンが起動していること（docker info で確認）。

### Raspberry Pi 5 でやる場合（ネイティブ経路、Docker 不要）

リポジトリ直下の `setup_pi.sh` + `準備手順_Pi.md` 参照（**実機検証済み**: Pi 5 / Debian 13 trixie / rustc 1.100.1 / g++ 14.2。move 拒否・ASan 検出も実機確認）。インストール後:

    rustc rust/exercise.rs -o /tmp/ex && /tmp/ex        # Rust 側
    cd cpp && g++ -std=c++17 main.cpp -o main && ./main  # C++ 側

演習ファイルは Windows 経路と同一。

## 1. 環境確認

- C++: g++ --version → 期待: g++ 13.2.0 (MinGW-W64)
- Rust: docker run --rm rust:alpine rustc --version → 期待: rustc 1.100.1
- docker info が失敗したら Docker Desktop を起動して待つ

## 2. 予想（コードを書く前に）

お題: 同じ文字列を別の変数へ代入した後、元と先の両方を使えるか？

- C++: s と t の両方は使える？ ── 予想と理由:

  （ここに書く）

- Rust: s と t の両方は使える？ ── 予想と理由:

  （ここに書く）

## 3. コード

コードは準備済み（ハンズオン形式）:
- cpp/main.cpp — C++ コピー版（そのままコンパイル・実行できる）
- rust/exercise.rs — Rust move 版（**コンパイル時拒否が期待される** — それが観察点）

同じコードは章 §3/§7 にある。

## 4. コンパイル・実行

上のコマンドを実行し、結果を記録する:

- C++ の結果:（コンパイル成功/失敗、何が表示されたか、なぜそうなるか）
- Rust の結果:（コンパイル成功/失敗、何が表示されたか、またはどの行でどのエラーか）

## 5. 図と言葉で違いを説明

- 各言語で、値はどこの寿命・所有で動いたか？
- Rust のコンパイラは何を拒否し、どの規則を守らせていたか？
- C++ の挙動と比べて、何が変わり、何が変わらなかったか？

（ここに書く — これがワークシートの終了条件）

## 次章

→ [`02_基本文法と関数.md`](../02_基本文法と関数.md)