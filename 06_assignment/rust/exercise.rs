// 06 ハンズオン（Rust 側）— 構造体・トレイト・メソッドレシーバ
//
// お題: メソッドレシーバが所有権の扱いを決める —
//       &self（不変借用）/ &mut self（可変借用）/ self（所有を値で取る = move）。
//       トレイト＋ジェネリクスは Rust のコンパイル時インターフェースで、C++ Concept と対応する。
//
// ハンズオンコード — 章 06 と同一。そのままコンパイル・実行:
//   rustc exercise.rs -o ex && ./ex
//
// 実行前に NOTES.md 節 1 に予想を書いてください。

struct User {
    name: String,   // String は Copy でない → User も Copy でない（既定で move される）
    age: u32,
}

impl User {
    // &self — 不変借用: 読み取り専用、複数同時に持てる（ch05 の &T に相当）
    fn greet(&self) -> String {
        format!("Hi, {} ({})", self.name, self.age)
    }

    // &mut self — 可変借用: 書き込み可、排他（ch05 の &mut T に相当）
    fn birthday(&mut self) {
        self.age += 1;
    }

    // self — 所有を値で取る: 呼び出すと構造体が move される（ch01 の move に相当）
    fn describe(self) -> String {
        format!("{} is {} years old", self.name, self.age)
    }
}

// トレイト — 「ある型が提供すべき」メソッドのシグネチャの集合。C++ の Concept / interface に似る。
trait Summary {
    fn summarize(&self) -> String;
}

impl Summary for User {
    fn summarize(&self) -> String {
        format!("[{}] age {}", self.name, self.age)
    }
}

// ジェネリック関数＋トレイト境界: 型引数 T は Summary 実装が必須。
fn notify<T: Summary>(item: &T) {
    println!("notify: {}", item.summarize());
}

fn main() {
    let mut u = User { name: String::from("tokyo"), age: 20 };

    // 1. &mut self — 書き込み
    u.birthday();
    // 2. &self — 読み取り（借用）
    println!("greet: {}", u.greet());
    // 3. トレイト＋ジェネリクス
    notify(&u);

    // 4. 【実験 1】self — move: describe(self) は u の所有を値で取る。
    //    呼び出し後 u は move 済み — 使うとコンパイル時拒否 E0382 になる。
    let desc = u.describe();
    println!("describe: {}", desc);
    // println!("greet after: {}", u.greet());   // ← この行のコメントを外す → E0382
}