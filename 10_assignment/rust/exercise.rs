// 第10章: マクロ — macro_rules!（宣言マクロ）と #[derive]（派生マクロ）
// macro_rules! は「コードを書くコード」: ($x:expr) がパターンで、引数にマッチして展開する。

// 単純なマクロ: greet!(name) → あいさつを出力
macro_rules! greet {
    ($name:expr) => {
        println!("Hello, {}!", $name);
    };
}

// 二乗マクロ: square!(expr) → expr * expr
macro_rules! square {
    ($x:expr) => { $x * $x };
}

// 派生マクロ: #[derive] 付きでトレイト（Debug / Clone）を自動実装
#[derive(Debug, Clone)]
struct Point { x: i32, y: i32 }

fn main() {
    greet!("macro_rules!");                     // マクロ呼び出し（println! に展開される）
    println!("square!(5) = {}", square!(5));    // 25

    // 実験: square!(2 + 3) はどう展開される？（C++ の #define SQUARE(2+3) と対比）
    println!("square!(2 + 3) = {}", square!(2 + 3));

    // #[derive(Debug)] → {:?} で出力、#[derive(Clone)] → .clone() が使える
    let p = Point { x: 1, y: 2 };
    println!("Debug: {:?}", p);
    let q = p.clone();
    println!("Clone: {:?}", q);
    println!("coords: ({}, {})", p.x, p.y);   // fields are directly readable
}