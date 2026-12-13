// 08 ハンズオン（Rust 側）— エラー処理
//
// お題: エラーと欠損を型で表す —
//       Result<T, E> と ? 演算子、Option<T>。
//       C++ の例外（try/catch）と std::optional に対応する。
//
// ハンズオンコード — 章 08 と同一。そのままコンパイル・実行:
//   rustc exercise.rs -o ex && ./ex
//
// 実行前に NOTES.md 節 1 に予想を書いてください。

// 文字列を年齢としてパースする。不正入力なら Err を返す。
fn parse_age(s: &str) -> Result<u32, String> {
    match s.parse::<u32>() {
        Ok(n) => Ok(n),
        Err(_) => Err(format!("invalid age: {s}")),
    }
}

// ? 演算子でエラーを呼び出し元へ伝播する（Err なら早期リターン）。
fn describe_age(s: &str) -> Result<String, String> {
    let age = parse_age(s)?;
    Ok(format!("age is {age}"))
}

// 最初の偶数を探す。偶数がなければ None。
fn find_first_even(nums: &[i32]) -> Option<i32> {
    for &n in nums {
        if n % 2 == 0 {
            return Some(n);
        }
    }
    None
}

fn main() {
    // Result<T, E>: Ok / Err は「値」— match で処理する。
    match parse_age("30") {
        Ok(age) => println!("parse ok: {age}"),
        Err(e) => println!("parse err: {e}"),
    }

    // ? 演算子: エラーを呼び出し元へ伝播（Err なら早期リターン）。
    match describe_age("42") {
        Ok(desc) => println!("describe: {desc}"),
        Err(e) => println!("describe err: {e}"),
    }
    match describe_age("abc") {
        Ok(desc) => println!("describe: {desc}"),
        Err(e) => println!("describe err: {e}"),
    }

    // Option<T>: Some / None — 欠損を型で表す。
    let nums = [1, 3, 4, 6];
    match find_first_even(&nums) {
        Some(n) => println!("first even: {n}"),
        None => println!("no even"),
    }
    println!("unwrap_or: {}", find_first_even(&[1, 3, 5]).unwrap_or(-1));

    // 【実験 1】Err への unwrap = panic（クラッシュ）。
    // println!("{}", parse_age("abc").unwrap());   // ← この行のコメントを外す → panic
}