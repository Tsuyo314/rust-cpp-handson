// ハンズオン（Rust 側）— Rust Book 4.1
//
// お題: 同じ文字列を別の変数へ代入した後、元と先の両方を使えるか？
//
// ハンズオンコード — 章 §3 と同一。そのままコンパイル:
//   rustc exercise.rs -o /tmp/ex && /tmp/ex
//
// **コンパイル時拒否が期待される** — それがこの章の観察点:
//   error[E0382]: borrow of moved value: `s`
// `let t = s;` は move — 所有権が t へ移り、その後 s を使うと拒否される。
// 修正（clone）は章 §7: 3行目を `let t = s.clone();` に変える。
//
// 実行前に NOTES.md 節 2 に予想を書いてください。

fn main() {
    let s = String::from("tokyo");  // 1. 文字列を作る
    let t = s;                      // 2. 代入 — move（所有権が t へ移る）
    println!("{}", s);              // 3. ← この行で E0382
    println!("{}", t);
}