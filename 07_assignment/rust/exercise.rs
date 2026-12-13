// 07 ハンズオン（Rust 側）— コレクションとスマートポインタ
//
// お題: 解放責任の所在はどこか —
//       Box（ユニーク所有）/ Rc（共有所有・参照カウント）/ Vec（所有コレクション）。
//       C++ の unique_ptr / shared_ptr / vector に対応する。
//
// ハンズオンコード — 章 07 と同一。そのままコンパイル・実行:
//   rustc exercise.rs -o ex && ./ex
//
// 実行前に NOTES.md 節 1 に予想を書いてください。

use std::rc::Rc;

fn main() {
    // 1. Box — ユニーク所有: ヒープ確保、Drop で解放。move 専用。
    let b = Box::new(String::from("tokyo"));
    println!("box: {b}");

    // 【実験 1】Box は move 専用: move 後は元は使えない（E0382）。
    let c = b;                          // move — b の所有が c へ移る
    println!("box after move: {c}");
    // println!("box original: {b}");   // ← この行のコメントを外す → E0382

    // 2. Rc — 共有所有: 参照カウント、0 になったら解放。
    let a = Rc::new(String::from("shared"));
    println!("Rc count (new):       {}", Rc::strong_count(&a));
    let r1 = Rc::clone(&a);
    println!("Rc count (clone):     {}", Rc::strong_count(&a));
    {
        let _r2 = Rc::clone(&a);   // 参照は保持するが読まない（_ 前置 = 意図的）
        println!("Rc count (inner):     {}", Rc::strong_count(&a));
    }   // _r2 はここで drop される
    println!("Rc count (scope end): {}", Rc::strong_count(&a));
    drop(r1);
    println!("Rc count (drop r1):   {}", Rc::strong_count(&a));
    // a も drop されるとカウント 0 になり、データが解放される

    // 3. Vec — 所有コレクション: 要素を所有し、Drop で解放。
    let mut v = vec![1, 2, 3];
    v.push(4);
    println!("vec: {v:?} (len {})", v.len());
}