// 03 ハンズオン（Rust 側）— コピーと参照、C++ との対比
//
// お題: Rust の clone（明示的コピー）と参照（&T / &mut T）— C++ 側（main.cpp）と対比して観察する。
//
// ハンズオンコード — 章 03 と同一。そのままコンパイル・実行:
//   rustc exercise.rs -o /tmp/ex && /tmp/ex
// このプログラムは コンパイル成功して実行される。ただし「壊す」実験が 1 つある（コンパイル時エラーが観察点）:
//   main の最後の行のコメントを外す → error（&T 不変参照から変更しようとして拒否される）
//
// 実行前に NOTES.md 節 1 に予想を書いてください。

fn main() {
    // 1. clone(): 明示的コピー — 独立した値、変更し合わない（≈ C++ のコピー =）
    let mut a = String::from("tokyo");
    let mut b = a.clone();
    b.push_str("!");
    println!("clone : a={a} b={b}");          // a=tokyo b=tokyo!

    // 2. &mut 参照: 別名 — 参照経由の変更が実体に反映される（≈ C++ の参照 &）
    {
        let r = &mut a;        // 可変 borrow（このブロック内）
        r.push_str("?");
    }                           // borrow はここで終了（NLL）
    println!("ref   : a={a}");                // a=tokyo?

    // 3. 可変参照パラメータ: borrow して変更 — 所有権は移らない、呼び出し後も実体は使える（ch01 の move と対比）
    let mut c = String::from("osaka");
    let n = append_bang(&mut c);
    println!("fn    : c={c} n={n}");         // c=osaka! n=6

    // 4. &T 不変参照: 読み取り専用 borrow — e は move されず、呼び出し後も使える
    let e = String::from("nara");
    let len = length(&e);
    println!("borrow: e={e} len={len}");     // e=nara len=4

    // ← 実験: 次の行のコメントを外す → コンパイルエラー（&T 不変参照からは変更できない）
    // let r2 = &e; r2.push_str("!");
}

// 可変参照パラメータ: borrow して変更（所有権は移らない）
fn append_bang(s: &mut String) -> usize {
    s.push_str("!");
    s.len()
}

// 不変参照パラメータ: 読み取り専用 borrow
fn length(s: &String) -> usize {
    s.len()
}