// 02 ハンズオン（Rust 側）— 基本文法と関数、C++ との対比
//
// お題: Rust の 変数・型・関数・制御構造の書き方 — C++ 側（main.cpp）と対比して観察する。
//
// ハンズオンコード — 章 02 と同一。そのままコンパイル・実行:
//   rustc exercise.rs -o /tmp/ex && /tmp/ex
// このプログラムは コンパイル成功して実行される（ch01 のようなコンパイル時拒否は here では無い）。
// ただし「壊してみる」実験が 2 つある（コンパイル時エラーが観察点）:
//   (a) 1 番目の代入行のコメントを外す → error[E0384]: cannot assign twice to immutable variable
//   (b) match の `_` アームを 1 本削る     → error[E0004]: non-exhaustive patterns
//
// 実行前に NOTES.md 節 2 に予想を書いてください。

fn main() {
    // 1. 変数: Rust は デフォルトで不変（let）。可変にするには let mut
    let x = 5;
    // x = 10;                    // ← 実験 (a): コメントを外す → コンパイルエラー E0384（x は不変）
    let mut m = 5;
    m = m + 5;                    // OK — let mut なら再代入できる（前の値を読むので警告なし）
    println!("x = {x}, m = {m}"); // x = 5, m = 10

    // shadowing: 同じ名前の新しい束縛 — 型も変えられる
    let s = "hello";              // s は &str
    let s = s.len();              // shadow: 前の s を読んで usize に（&str -> usize）
    println!("s = {s} (shadowing: &str -> usize)");

    // 2. 基本の型: 幅固定の整数（i32/u32...）、f64、bool、char
    let i: i32 = 42;
    let d: f64 = 3.14;
    let b: bool = true;
    let ch: char = 'A';
    println!("i = {i}, d = {d}, b = {b}, ch = {ch}");

    // 3. 関数: セミコロンなしの 最後の式 が戻り値（下の add 参照）
    println!("add(2, 3) = {}", add(2, 3));

    // 4. match: 網羅性が必須（コンパイル時に検査）— C++ の switch との対比
    let n = 2;
    let word = match n {
        1 => "one",
        2 => "two",
        _ => "other",             // ← 実験 (b): この `_` アームを削る → コンパイルエラー E0004
    };
    println!("n = {n} -> {word}");

    // 5. if は 式（結果を変数に代入できる）
    let big = if add(2, 3) > 4 { "big" } else { "small" };
    println!("add(2,3) is {big}");

    // 6. for-range
    let mut total = 0;
    for k in 0..5 {
        total += k;
    }
    println!("sum 0..4 = {total}");
}

// 関数: 型注釈が必須。セミコロンなしの 最後の式 が戻り値
fn add(a: i32, b: i32) -> i32 {
    a + b
}