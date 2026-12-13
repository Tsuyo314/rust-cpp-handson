// 05 ハンズオン（Rust 側）— 借用の規則、C++ との対比
//
// お題: &T（読み取り専用）と &mut T（書き込み可）を、同じデータに同時には持てない —
//       借用チェックがコンパイル時に強制する。C++ にこのチェックはない。
//
// ハンズオンコード — 章 05 と同一。そのままコンパイル・実行:
//   rustc exercise.rs -o ex && ./ex
//
// 実行前に NOTES.md 節 1 に予想を書いてください。

fn main() {
    // 1. 不変参照 &T — 読み取り専用。複数同時に持てる
    let s = String::from("tokyo");
    let r1 = &s;
    let r2 = &s;   // OK: &T は読み取り専用なので、複数同時に持てる
    println!("immutable: {r1} {r2}");

    // 2. 可変参照 &mut T — 書き込み可。排他なので、同時に 1 つだけ
    let mut t = String::from("osaka");
    let rm = &mut t;
    rm.push_str("!");   // 参照経由で書き込む
    println!("mutable: {t}");

    // 3. 【実験 1】排他性: &T と &mut T は同時には持てない。
    //    次の 3 行のコメントを外す → コンパイル時拒否 E0502。
    // let r = &t;
    // let m = &mut t;
    // println!("{r} / {m}");
}

// 【実験 2】ライフタイムと dangling: 局所変数への参照を返すと拒否される。
// この関数のコメントを外す → コンパイル時拒否 E0106（ライフタイム指定子の欠落）。
// fn dangle() -> &String {
//     let s = String::from("tokyo");
//     &s   // s は関数を抜けると破棄され、返す参照の向き先がなくなる
// }