// 09 モジュールとテスト — mod / pub / private と #[test]
//
// モジュールはコードの整理単位。モジュール内の項目は既定で private。
// 外部から見えるようにするには pub が必要。

mod greet {
    // pub = 公開: モジュール外から呼び出せる
    pub fn hello(name: &str) -> String {
        format!("Hello, {}!", name)
    }

    // pub なし = 非公開: モジュール内からしか見えない
    fn secret() -> String {
        "internal helper".to_string()
    }

    // pub 関数は、同じモジュール内の非公開ヘルパを使える
    pub fn greeting(name: &str) -> String {
        format!("{} ({})", hello(name), secret())
    }
}

fn main() {
    // 公開項目はモジュール外から呼べる（greet::...）
    println!("{}", greet::hello("World"));
    println!("{}", greet::greeting("Rust"));

    // 実験: モジュール外の非公開項目を呼ぶ → コンパイルエラー（E0603）
    // println!("{}", greet::secret());   // ← この行のコメントを外す → E0603
}

// #[cfg(test)]: このモジュールはテストモード（cargo test / rustc --test）でのみ
// コンパイルされる。通常のビルド（rustc exercise.rs）には含まれない。
#[cfg(test)]
mod tests {
    use super::greet;   // テスト対象のモジュールを取り込む

    #[test]
    fn test_hello() {
        assert_eq!(greet::hello("X"), "Hello, X!");
    }

    #[test]
    fn test_greeting() {
        assert!(greet::greeting("Y").contains("Hello, Y!"));
    }
}