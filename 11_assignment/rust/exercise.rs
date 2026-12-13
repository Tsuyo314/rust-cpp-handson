// 11章 安全性の境界 — 実験コード
//
// 実験 1: safe な Rust での論理バグ。
// sum_to(5) は本来 1+2+3+4+5 = 15 になるはずだが、範囲が誤り（0..n は 1..=n のはず）→ 10 を返す。
// これは safe な Rust: 未定義動作なし、panic なし — だが結果は誤り。
// Rust の保証は「未定義動作をしないこと」であって「プログラムが正しいこと」ではない。
fn sum_to(n: u32) -> u32 {
    let mut sum = 0;
    for i in 0..n {   // 論理バグ: 0..n は 1..=n であるべき
        sum += i;
    }
    sum
}

fn main() {
    // 実験 1: 論理バグ — 結果は誤りだがメモリ安全。
    println!("sum_to(5) = {}", sum_to(5));   // 10 と出力（誤り！ 正しくは 15）

    // 実験 2: unsafe — 生ポインタの参照。
    // 参照は借用チェックが管理するが、生ポインタの参照には unsafe が必要。
    let value = 42;
    let ptr = &value as *const i32;
    let through_ptr = unsafe { *ptr };   // unsafe: 生ポインタを参照する
    println!("unsafe deref: {}", through_ptr);   // 42
}
