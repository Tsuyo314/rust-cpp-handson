// 09 モジュールとテスト — C++ 側: 名前空間と assert
//
// C++ の名前空間は関連する名前をまとめる。
// この例では main から hello と secret の両方が見える。
#include <iostream>
#include <string>
#include <cassert>

namespace greet {
    // 名前空間にはクラスのような private 指定がない。
    std::string hello(const std::string& name) {
        return "Hello, " + name + "!";
    }
    std::string secret() {
        return "internal helper";
    }
    std::string greeting(const std::string& name) {
        return hello(name) + " (" + secret() + ")";
    }
}

int main() {
    std::cout << greet::hello("World") << std::endl;
    std::cout << greet::greeting("Rust") << std::endl;
    // C++ では secret() を直接呼べる — 言語は止めない（対比: Rust は E0603）
    std::cout << greet::secret() << std::endl;

    // テスト: C++ には標準のテストフレームワークがないため assert を使う
    // （対比: Rust は #[test] / cargo test）
    assert(greet::hello("X") == "Hello, X!");
    std::cout << "assert: ok" << std::endl;
    return 0;
}
