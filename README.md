# topcoat-demo

[tokio-rs/topcoat](https://github.com/tokio-rs/topcoat) を試すための Hello World サンプルです。

Topcoat は Rust 製の full-stack フレームワークで、サーバー側で HTML を描画しつつ、
`view!` マクロと `$(...)` 式によってクライアントの反応性も型安全な Rust コードで書けます。

## 内容

`src/main.rs` で `"/"` にアクセスすると、画面中央に "Hello, World!" を表示し、
画面下部にこの `main.rs` 自身のソースコードを埋め込んで表示します。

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

## 参考

- [Topcoat README](https://github.com/tokio-rs/topcoat)
- [Getting started](https://github.com/tokio-rs/topcoat/blob/main/crates/topcoat/docs/getting_started.md)
