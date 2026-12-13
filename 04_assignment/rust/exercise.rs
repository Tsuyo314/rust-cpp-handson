// 04 ハンズオン（Rust 側）— 寿命と解放、C++ との対比
//
// お題: Rust に delete/free は存在しない — 解放は自動（所有権 + Drop）。
//       C++ の double-free は Rust では「書きようがない」。
//
// ハンズオンコード — 章 04 と同一。そのままコンパイル・実行:
//   rustc exercise.rs -o ex && ./ex
//
// 実行前に NOTES.md 節 1 に予想を書いてください。

// Drop = Rust の RAII。スコープを抜けると「解放処理」が自動で呼ばれる。
struct Logger;

impl Drop for Logger {
    fn drop(&mut self) {
        println!("  Logger: 解放（Drop が呼ばれた）");
    }
}

fn main() {
    // 1. Box: ヒープ確保 — スコープを抜けると自動で解放される（free 不要）
    {
        let b = Box::new(String::from("tokyo"));
        println!("box: {b}");
    }   // b がスコープを抜ける → 自動解放（Drop）

    // 2. Drop: スコープを抜けると解放処理が自動で走る（≈ C++ のデストラクタ）
    println!("raii: ブロックに入る");
    {
        let _logger = Logger;
        println!("raii: ブロック内");
    }   // _logger がスコープを抜ける → Drop::drop →「解放」と表示
    println!("raii: ブロック外（解放済み）");

    // 3. C++ との対比: ここに delete/free は 1 つもない — 解放は所有権が保証する。
    //    double-free も use-after-free も「書きようがない」（借用チェックが拒否する、ch05）。
}
