// 06 ハンズオン（C++ 側）— 構造体・トレイト・メソッドレシーバ
//
// お題: C++ の struct/class — メソッドに Rust の self/&self/&mut self のような所有権の別はない。
//       メソッドを呼んでもオブジェクトは move されない。C++20 の Concept が Rust のトレイトと対応する。
//
// ハンズオンコード — 章 06 と同一。そのままコンパイル・実行（C++20 が必要）:
//   g++ -std=c++20 main.cpp -o main && ./main
//
// 実行前に NOTES.md 節 1 に予想を書いてください。

#include <iostream>
#include <string>

// struct — メンバは既定で public（class は既定で private）。メソッドは本体に書く。
// 対比: Rust の struct はフィールドが既定で private、メソッドは impl で別途書く。
struct User {
    std::string name;
    int age = 0;

    // 読み取りメソッド（const）— Rust の &self に対応
    std::string greet() const { return "Hi, " + name + " (" + std::to_string(age) + ")"; }

    // 書き込みメソッド — Rust の &mut self に対応
    void birthday() { age += 1; }

    // C++ に「所有を値で取る」レシーバはない — これはオブジェクトを move しない（Rust の self は move する）。
    std::string describe() const { return name + " is " + std::to_string(age) + " years old"; }
};

// C++20 の Concept — 型引数へのコンパイル時制約。Rust のトレイト境界（T: Summary）に対応する。
template<typename T>
concept HasDescribe = requires(const T& t) {
    { t.describe() };
};

// ジェネリック関数＋Concept 制約 — Rust の fn notify<T: Summary>(item: &T) に対応。
template<HasDescribe T>
void notify(const T& item) {
    std::cout << "notify: " << item.describe() << std::endl;
}

int main() {
    User u;
    u.name = "tokyo";
    u.age = 20;

    u.birthday();
    std::cout << "greet: " << u.greet() << std::endl;
    notify(u);   // Concept のチェックはコンパイル通過
    std::cout << "describe: " << u.describe() << std::endl;

    // 【対比】C++: describe() を呼んだ後も u は使える（move 意味論はない）。
    // Rust では fn describe(self) が u を move するため、その後使うと E0382 になる。
    std::cout << "greet after: " << u.greet() << std::endl;   // C++: 問題なし

    return 0;
}