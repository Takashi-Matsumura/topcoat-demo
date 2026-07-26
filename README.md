# topcoat-demo

[tokio-rs/topcoat](https://github.com/tokio-rs/topcoat) を試すための Hello World サンプルです。

Topcoat は Rust 製の full-stack フレームワークで、サーバー側で HTML を描画しつつ、
`view!` マクロと `$(...)` 式によってクライアントの反応性も型安全な Rust コードで書けます。

## 内容

ページごとに `src/*.rs` としてモジュール分割しています。共通の HTML シェル・
ナビゲーション・スタイルは `src/layout.rs` の `#[layout("/")]` に集約し、
各ページは画面下部にそのページ自身のソースコードを埋め込んで表示します。

- `/` (`src/home.rs`) — 画面中央に "Hello, World!" を表示するだけの Hello World ページ
- `/button` (`src/button.rs`) — クリックのたびにカウントアップするボタンコンポーネントのサンプル。
  `signal` と `@click=$(...)` によるクライアント側リアクティビティ（サーバー
  通信なしの状態更新）を実演します。

## 必要なもの

- Rust（[rustup](https://rustup.rs/) でインストール）
- Topcoat CLI（開発サーバー用）

```sh
cargo install topcoat-cli
```

## 起動方法

```sh
topcoat dev
```

<http://127.0.0.1:3000> を開くと確認できます。ソースを保存すると自動でリビルド・再読み込みされます。

`cargo run` でも起動できますが、ホットリロードは効きません。

## ドキュメント

- [Next.js スタック vs Topcoat 比較レポート](docs/nextjs-vs-topcoat.md)

## 参考

- [Topcoat README](https://github.com/tokio-rs/topcoat)
- [Getting started](https://github.com/tokio-rs/topcoat/blob/main/crates/topcoat/docs/getting_started.md)
- [Runtime（signal / `$(...)` / イベントハンドラ）](https://docs.rs/topcoat/latest/topcoat/runtime/index.html)
