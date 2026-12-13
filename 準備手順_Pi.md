# 準備手順: Raspberry Pi 5（ネイティブ経路）

状態: **実機検証済み**（Raspberry Pi 5 / Debian 13 (trixie) / aarch64 上で setup_pi.sh → 演習コンパイル・実行 → move 拒否 → ASan 検出まで確認。詳細は末尾の「実機検証結果」）。

## 方針

Pi 5 では Windows 経路と違って **Docker 不要・ネイティブ実行** が単純:

- C++: build-essential の g++（ASan は arm64 Linux で実機検証済み — 末尾参照）
- Rust: rustup（aarch64-unknown-linux-gnu は公式対応）
- 演習ファイル（01_assignment/cpp/main.cpp、01_assignment/rust/exercise.rs）は Windows 経路と同一。コードの変更は不要。

## 手順

1. **Pi を準備**: Raspberry Pi OS 64bit（Bookworm 以降推奨）、ネットワーク接続、SSH 有効化
   （デスクトップなら `sudo raspi-config` → Interface Options → SSH、または headless なら boot パーティションに `ssh` ファイル）
2. **リポジトリフォルダをコピー**（scp か USB メモリ）:

   ```bash
   scp -r rust-cpp-handson pi@<Piのアドレス>:~/
   ```

3. **環境準備スクリプトを実行**（Pi 上、通常ユーザーで）:

   ```bash
   cd ~/rust-cpp-handson
   bash setup_pi.sh
   ```

   必要なら再ログイン（または `source ~/.cargo/env`）。

4. **確認**:

   ```bash
   g++ --version    # 実機検証時: g++ (Debian 14.2.0-19) 14.2.0
   rustc --version  # 実機検証時: rustc 1.100.1 (20ddd0171 2026-11-25)
   ```

5. **演習の実行**（リポジトリフォルダから）:

   ```bash
   # C++ 側
   g++ -std=c++17 01_assignment/cpp/main.cpp -o /tmp/cpp_ex && /tmp/cpp_ex
   # Rust 側
   rustc 01_assignment/rust/exercise.rs -o /tmp/rust_ex && /tmp/rust_ex
   ```

   期待される結果: C++ 側は `tokyo` / `tokyo` 出力（exit 0）。Rust 側は**コンパイル時拒否**（`error[E0382]`、exit 1）— move 版を同梱しており、それが章 01 の観察点（clone への修正は章 §7 参照）。

   ワークシートは 01_assignment/NOTES.md（Pi 用のコマンドは同ファイルの「Raspberry Pi 5」節）。

## Windows 経路との使い分け

| | Windows | Raspberry Pi 5 |
|---|---|---|
| Rust | コンテナ（rust:alpine、Docker Desktop 起動前提） | ネイティブ（rustup） |
| C++ | ネイティブ（g++ 13.2 MinGW） | ネイティブ（g++ 14.2、Debian 13） |
| ASan（ch04〜） | gcc:13 コンテナ | ネイティブ g++ 14.2（arm64、double-free 検出検証済み） |
| 演習ファイル | 同一 | 同一 |

## クライアントマシンから接続する

コンパイルも実行もすべて Pi 側で行うため、クライアント側の OS は問わない — ssh で入れればよい（ssh 接続で検証済み）。クライアントの場合:

1. **ネットワーク**: クライアントマシンから Pi に到達できること。同じ LAN なら Pi のローカル IP またはホスト名（mDNS、例 `raspberrypi.local`）で可。ネットワークをまたいで繋ぐ場合は Tailscale 等（クライアントに入れ、同じ tailnet にログイン）
2. **クライアントマシンで鍵を生成**（デバイスごとに 1 鍵推奨。パスフレーズは任意）:

   ```bash
   ssh-keygen -t ed25519 -f ~/.ssh/<キー名>
   ```

3. **公開鍵を Pi の authorized_keys に追加**（既に繋がっているマシンから実行）:

   ```bash
   ssh <ホスト名> 'echo "<クライアントの公開鍵（~/.ssh/<キー名>.pub の内容）>" >> ~/.ssh/authorized_keys'
   ```

   - パスフレーズなし鍵 `~/.ssh/<キー名>` の秘密鍵を他のマシンに**コピーしない** — Piにログインできる鍵の複製が増えるため。デバイスごとに鍵を分けた方が失効も簡単
   - 代替: Pi 側で Tailscale SSH を有効化（`sudo tailscale up --ssh` + 管理画面で承認）→ 鍵管理不要
4. **接続**:

   ```bash
   ssh <Piのユーザー名>@<PiのIPアドレス>
   ```

   クライアントの `~/.ssh/config` に登録しておくと便利:

   ```
   Host <ホスト名>
     HostName <PiのIPアドレス>
     User <Piのユーザー名>
     IdentityFile ~/.ssh/<キー名>
   ```

5. **確認**（00_環境準備.md の経路 A コマンド）:

   ```bash
   g++ --version    # 期待: g++ 14.2.0 (Debian)
   rustc --version  # 期待: rustc 1.100.1
   ```

リポジトリを Pi 上に配置したら、SSH で接続し、`cd ~/rust-cpp-handson` で作業ディレクトリに移動してください。ワークシート（NOTES.md）の記入も Pi 上（`nano` 等）で可能。

## 実機検証結果

- 実機: Raspberry Pi 5（aarch64）
- OS: Debian GNU/Linux 13 (trixie)（Raspberry Pi OS ではない — setup_pi.sh のチェックは debian 系なので対応）
- setup_pi.sh: exit 0、エラーなし。g++ 14.2.0 (Debian 14.2.0-19) は元から存在、rustup 新規インストール → rustc 1.100.1 / cargo 1.100.1
- ハンズオンコード（実装済み）: C++ 側コンパイル・実行 OK（exit 0、`tokyo` / `tokyo`）; Rust 側は move 版 → コンパイル時拒否（期待どおり — 詳細は下記）
- Rust move 拒否: `let t = s;` 後に `s` 使用 → `error[E0382]: borrow of moved value: 's'` でコンパイル時拒否（exit 1）
- C++ コピー意味論: 代入後に両方使用 → `tokyo / tokyo` 出力（Rust との対比が実機で確認できる）
- ASan: `g++ -fsanitize=address` で double-free を実行時検出（`ERROR: AddressSanitizer: attempting double-free`、exit 1）— arm64 で動作確認済み