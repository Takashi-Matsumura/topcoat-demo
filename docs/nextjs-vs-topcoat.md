# Next.js スタック vs Topcoat 比較レポート

## 目次

1. [はじめに](#1-はじめに)
2. [まず押さえるべき2つの前提](#2-まず押さえるべき2つの前提)
3. [アーキテクチャの違い](#3-アーキテクチャの違い)
4. [概念の読み替え表](#4-概念の読み替え表)
5. [技術スタック要素別の対応と差分](#5-技術スタック要素別の対応と差分)
   - [5.1 ORM・DB（Prisma vs Toasty）](#51-ormdbprisma-vs-toasty)
   - [5.2 マイグレーション](#52-マイグレーション)
   - [5.3 Tailwind CSS](#53-tailwind-css)
   - [5.4 shadcn/ui](#54-shadcnui)
   - [5.5 ローカル LLM 連携](#55-ローカル-llm-連携)
   - [5.6 認証・セッション](#56-認証セッション)
   - [5.7 型安全性](#57-型安全性)
   - [5.8 開発体験](#58-開発体験)
6. [セキュリティ上の注意](#6-セキュリティ上の注意)
7. [今のアプリを Topcoat で作るとどうなるか](#7-今のアプリを-topcoat-で作るとどうなるか)
8. [結論と推奨アクション](#8-結論と推奨アクション)
9. [付録](#9-付録)

---

## 1. はじめに

このレポートは、Next.js (SPA) + Prisma + PostgreSQL + Tailwind CSS + shadcn/ui + ローカル LLM というスタックでバックオフィス業務改善アプリを作ってきた開発者が、[tokio-rs/topcoat](https://github.com/tokio-rs/topcoat) で同種のアプリを作れるかを検討するための資料です。Rust 自体が初めてであることを前提に、Next.js の概念を Topcoat の概念に読み替えながら差分を洗い出します。

情報は **2026-07-26 時点**（Topcoat v0.4.0、Toasty v0.9.0）のものです。このフレームワークは公開されたばかりで開発速度が非常に速く、数ヶ月で状況が変わる可能性があります。

**結論を先に言うと**: Topcoat の設計思想（サーバー駆動 + 部分的リアクティビティ）はバックオフィス業務アプリと相性が良く、Tailwind 統合やセッション設計など既に光る部分があります。しかし ORM の集計クエリ、UI コンポーネントの充実度、認証、LLM ストリーミング UI など、今のスタックが Prisma・shadcn/ui・Vercel AI SDK・NextAuth から得ている実務上の機能の多くが、今日時点ではまだ揃っていません。詳細は [8. 結論と推奨アクション](#8-結論と推奨アクション) を参照してください。

---

## 2. まず押さえるべき2つの前提

比較の前提として、誤解しやすい2点を最初に確認します。

### 前提1: Topcoat は公開されたばかりのプロジェクトです

- tokio-rs（Tokio チーム）が **2026-07-22** に公式ブログ「[Announcing Topcoat](https://tokio.rs/blog/2026-07-22-announcing-topcoat)」で発表。今日（2026-07-26）時点で**公開から4日**です。
- crates.io の CHANGELOG では 0.0.0（2026-04-17）から実質的な開発が始まった 0.0.1（2026-07-14）を経て **0.4.0（2026-07-22）まで8日間**で到達しています。
- README・docs.rs には太字で **"Early-stage and experimental. Expect breaking changes."** と明記されています。ランタイム（後述の `$(...)` 式）については docs.rs 上でさらに踏み込んで **"highly experimental and fairly limited today ... many patterns have no ergonomic answer yet"** とあります。
- GitHub 上は 3,136 ★・10名のコントリビュータですが、実コミット数（約802件）の内訳を見ると **1名（`pikaju`）が773件**を占め、実質的にほぼ一人で書かれているプロジェクトです。crates.io の累計ダウンロード数は1,627件と、star 数に比べるとまだ「様子見」段階の利用実態です。

> 補足: 公式ブログは "Topcoat is ready to use now" とも書いていますが、作者本人（Carl Lerche、Tokio の作者）は Hacker News で「フィードバックを集めるために出荷している」と述べており、README の "experimental" 表記と合わせて読むのが妥当です。

### 前提2: Topcoat は SPA でも WASM でもありません

Next.js の SPA（クライアントサイドで状態を持ち、API 経由でサーバーとやり取りする方式）とは根本的にアーキテクチャが異なります。Rust を書くと Leptos や Dioxus のように WASM にコンパイルされてブラウザで動く、と誤解しがちですが、Topcoat は違います。

Carl Lerche 本人の説明が最も簡潔です（[Hacker News](https://news.ycombinator.com/item?id=48952067)）:

> "Topcoat is entirely server rendered. Reactivity is added using attributes and other signals to a JS 'runtime' shipped with topcoat. It is a similar idea to htmx/datastar/hotwire whereas Leptos uses wasm to run rust in the browser as well as the server, more like nextjs or solidjs"

つまり Topcoat は **htmx / Hotwire / Datastar と同じ系統**の「サーバー駆動 UI」です。ページは毎回サーバーで丸ごとレンダリングされ、クライアント側の即時反応（クリックでカウントアップする、など）だけは `$(...)` という Rust の式が **同時に JavaScript へトランスパイルされて** ページに埋め込まれることで実現されています。WASM バンドルもクライアントビルドステップも存在しません。

**このレポートの意味は「Next.js SPA を Rust に移植する」ではなく、「Next.js SPA を htmx/Rails 的なサーバー駆動アーキテクチャに設計し直す」ということです。** アーキテクチャの詳細は次章で説明します。

---

## 3. アーキテクチャの違い

### Next.js（SPA）

- ブラウザに JS バンドルが送られ、React コンポーネントツリーがクライアントで動く
- 状態は `useState` / Zustand / React Query などクライアント側に持つ
- サーバーとは `/api/*` や Server Actions 経由で JSON をやり取りする
- 画面遷移はクライアントサイドルーティング（プリフェッチ・部分更新あり）

### Topcoat

- すべてのページはリクエストごとにサーバーで HTML として丸ごとレンダリングされる
- コンポーネントは `async fn` なので、**その場で DB に直接クエリできる**（別途 API 層を作る必要がない）
- クライアント側の反応性が必要な部分だけ、`signal`（ブラウザ側の状態）と `$(...)`（Rust として書きサーバーとブラウザの両方で評価される式）で実現する
- サーバーとの再往復が必要な処理は `#[procedure]`（サーバー関数）か `#[shard]`（HTML 断片の差し替え）で行う
- 画面遷移は**通常のフルページ遷移**（クライアントサイドナビゲーションは未実装、[4章](#4-概念の読み替え表)参照）

このリポジトリの実例（`src/button.rs`）で見てみます。

```rust
// クリックするたびにカウントアップするだけの、最小構成のボタンコンポーネント。
#[component]
async fn counter_button(label: &str) -> Result {
    view! {
        signal count = 0.0;

        <button @click=$(|_e| count.set(count.get() + 1.0))>
            (label)
            " ("
            $(count.get())
            " 回)"
        </button>
    }
}
```

- `signal count = 0.0;` — Next.js の `useState(0)` に相当する宣言。ただし初期値はサーバーで一度だけ評価されページに埋め込まれ、以降の状態はブラウザ内で完結する
- `@click=$(...)` — `onClick` に相当。中身はふつうの Rust クロージャとして型チェックされる
- `$(count.get())` — 描画位置に埋め込まれた式。`count` が変わるとその部分だけブラウザ内で再描画される（**サーバーへの問い合わせは発生しない**）

ここで重要なのは、`$(...)` の中身は「本物の Rust」ではなく **Rust 構文を借りた小さな DSL** だという点です。数値は `f64` 限定（`0` ではなく `0.0`）、使えるメソッドも `f64`/`bool`/`String`/`Option`/`Result`/タプル/`Signal` に限定された狭い語彙のみで、`match` や構造体リテラルはコンパイルエラーになります（[topcoat-runtime-macro のドキュメント](https://github.com/tokio-rs/topcoat/blob/main/crates/topcoat-runtime-macro/docs/expr.md)より）。React の `onClick` に慣れていると「なぜ普通の if 文が書けないのか」と戸惑う場面が出てくるはずです。

---

## 4. 概念の読み替え表

Next.js の概念に慣れている前提で、Topcoat 側の対応物をまとめます。

| Next.js | Topcoat | 備考 |
|---|---|---|
| App Router のファイルベースルーティング | `#[page("/path")]` + `.discover()`、または `module_router!()` によるモジュールベースルーティング | コードベースとモジュールベースの2方式が併用可能。動的セグメントは `/users/{id}`、ワイルドカードは `/docs/{*path}` |
| `layout.tsx` | `#[layout]` + `Slot<'_>` | 最も外側から内側の順にネストする点は同じ発想 |
| `middleware.ts` | `#[layer]` | ただし公式ドキュメント `functions_not_middlewares.md` は「横断的関心事以外はミドルウェアでなく `cx: &Cx` を取る通常関数で書け」と明言し、multi-layer 構成をむしろ非推奨としている |
| Server Component（`async function Page()` で直接 DB アクセス） | `#[component] async fn` | 発想はほぼ同じ。コンポーネントが直接 `.await` で DB クエリできる |
| Server Actions（`"use server"`） | `#[procedure]` | ブラウザの `$(...)` から `.await` で呼べるサーバー関数。ただし**サーバーレンダリング中には実行されない**（クライアントでのみ発火）、**引数は spoof 可能**という制約あり（[6章](#6-セキュリティ上の注意)） |
| `useState` | `signal` | `view!` マクロ内でしか宣言できない |
| `onClick={...}` | `@click=$(...)` | イベント名は任意の DOM イベントに対応（`@input` 等） |
| 双方向バインド（`value={x} onChange={...}`） | `:value=$(...)` + `@input` の組み合わせ | `:` 始まりの bind 属性 |
| `<Suspense>` / ローディング UI | **無し** | ストリーミング SSR / Suspense は README ロードマップに未着手項目として記載 |
| `<Link>` によるクライアントサイドナビゲーション・プリフェッチ | **無し** | リンクは常に通常の `<a href>` によるフルページ遷移。ロードマップに「クライアントサイドナビゲーション + プリフェッチ」が未着手で記載 |
| `public/` ディレクトリでの静的配信 | `asset!("./file.png")` マクロ宣言 | ディレクトリ丸ごと配信の仕組みは無く、1ファイルずつ宣言する。宣言忘れは**実行時 panic** |
| `next dev`（Fast Refresh） | `topcoat dev` | 仕組みが違う。詳細は[5.8](#58-開発体験) |
| API Route（`app/api/*/route.ts`） | `#[route(GET "/api/...")]` | `Json<T>` / `Form<T>` 等の content 型で入出力を扱う |

---

## 5. 技術スタック要素別の対応と差分

各節で「Next.js 側」「Topcoat 側」「差分」「判定」の順に整理します。判定は 🟢 現状で問題なし／🟡 動くが手間が増える／🔴 大きく欠けている、の3段階です。

### 5.1 ORM・DB（Prisma vs Toasty）

**Next.js 側**: Prisma + PostgreSQL。`schema.prisma` にスキーマを書き、`prisma migrate dev` でマイグレーション、Prisma Client の型補完付き API でクエリする。

**Topcoat 側**: Topcoat 自体に ORM は含まれていません。tokio-rs が同時期に開発している姉妹プロジェクト **[Toasty](https://github.com/tokio-rs/toasty)**（v0.9.0、2,907★、累計DL 12,416）が公式の組み合わせ相手です。リポジトリには `examples/toasty-todo` という実例が同梱されています（ただし SQLite 例で、PostgreSQL 例ではありません）。

Toasty の特徴:
- スキーマは Prisma のような専用 DSL ファイルではなく、**Rust の struct に `#[derive(toasty::Model)]`** を付ける形（`#[key]` `#[belongs_to]` `#[has_many]` など）
- PostgreSQL ドライバは `tokio-postgres` ベースで、行ロック・ネイティブ配列・ネイティブ日時型・named enum・`ILIKE`・TLS（`sslmode=verify-full` 等）まで対応済み
- マイグレーションも実装済み（[5.2](#52-マイグレーション)で詳述）

**欠けている機能（重要）**: [Toasty のロードマップ](https://github.com/tokio-rs/toasty/blob/main/docs/dev/roadmap.md)によると、**集計関数（`COUNT`/`SUM`/`AVG`/`MIN`/`MAX`/`GROUP BY`/`HAVING`）が未実装**です。実際にガイド全体を確認しても該当する記述は見つかりませんでした。これはバックオフィス業務アプリの「件数集計」「合計金額」「ステータス別グルーピング」といったダッシュボード表示に直撃します。ほかに `DISTINCT`、CTE・再帰クエリ、リレーションを跨いだフィルタ、複合ユニーク制約、手動トランザクション（`BEGIN`/`COMMIT`/分離レベル指定）なども未実装です。回避策として raw SQL（`toasty::sql::query`）を使うことはできますが、Prisma の `$queryRaw` 同様に型チェックの恩恵は失われます。

> ⚠️ 上記ロードマップ自体が一部陳腐化しています（マイグレーションや `LIKE`/`ILIKE`、多対多リレーションは「未実装」として記載されたままですが、実際には実装済みでした）。採用を検討する際は、ロードマップを鵜呑みにせず自分で PoC することを推奨します。

**prisma-client-rust について**: 「Prisma を Rust で使う」という発想自体、コミュニティクライアント [prisma-client-rust](https://github.com/Brendonovich/prisma-client-rust) が **2025年3月にアーカイブ済み**（読み取り専用）になっています。理由は Prisma 本体が Prisma 7 で Query Engine を Rust から TypeScript に書き換えたためで、Rust 版クライアントは技術的に追随できなくなりました。つまり Prisma を Rust の world に持ち込む道はすでに閉じています。

**Toasty 以外の選択肢**: Toasty を使わず、より枯れた Rust エコシステムのクエリビルダ/ORM（sqlx・SeaORM・Diesel）を選ぶことも可能です。これらは Topcoat と直接の統合機能はありませんが、`app_context` に DB プールを登録して `#[component]` から呼ぶだけなので技術的な障害はありません。

| | sqlx | SeaORM | Diesel |
|---|---|---|---|
| GitHub star | 17,345 | 9,817 | 14,128 |
| 直近ダウンロード数 | 31.6M | 3.41M | 5.88M |
| 種別 | クエリビルダ（`query!` マクロが実DB接続でコンパイル時検証） | ActiveRecord 型 ORM | 型安全 DSL ORM |
| 非同期 | ネイティブ | ネイティブ | 標準は同期、`diesel-async` が別途必要 |

判定: 🟡 基本的な CRUD・リレーションは動くが、**集計クエリが必要な画面では raw SQL に頼ることになる**。

### 5.2 マイグレーション

**Next.js 側**: `npx prisma migrate dev` の一行で、スキーマ差分検出・SQL生成・適用・Prisma Client 再生成まで完結する。

**Topcoat 側（Toasty）**: 現在のモデル定義と保存済みスナップショットを diff して SQL を自動生成する仕組み自体はあります（`migration generate` / `migration apply` / `migration snapshot` / `migration reset`）。しかし **`prisma` のようなスタンドアロン CLI バイナリは配布されておらず**、「ツールがあなたのモデル型にアクセスする必要があるから」という理由で、**自分で `src/bin/cli.rs` を書いて `toasty-cli` ライブラリを組み込む**必要があります。`Toasty.toml` で prefix 方式（連番 or タイムスタンプ）やチェックサムを設定します。

判定: 🟡 機能はあるが初期セットアップのコストが Prisma よりかなり高い。マイグレーションだけ枯れたツール（[refinery](https://github.com/rust-db/refinery)、1,688★、直近DL 1.92M、open issue 5件と安定）に任せる構成も選択肢になります。

### 5.3 Tailwind CSS

**Next.js 側**: PostCSS 経由で Tailwind を組み込み、`tailwind.config.js` の `content` でクラス走査対象を指定。

**Topcoat 側**: ここは Topcoat の完成度が高い部分です。**Node.js / PostCSS / Vite を一切使わず**、`build.rs` から standalone Tailwind CLI バイナリを（未取得なら自動ダウンロードして）実行し、生成された CSS を通常の asset パイプラインに乗せてコンテンツハッシュ付き URL で配信します（[tailwind.md](https://github.com/tokio-rs/topcoat/blob/main/crates/topcoat/docs/tailwind.md)）。

```rust
// build.rs での典型的な使い方（ドキュメントより）
topcoat::tailwind::BuildConfig::new().render();
```

Tailwind v4 の `@source "src/**/*.rs";` ディレクティブで `.rs` ファイルをクラス走査対象にします。`topcoat ui init` が生成する `styles.css` には最初からこの設定が入っています。JS 版と同様、**Rust 側で文字列連結によりクラス名を動的に組み立てると検出されません**（`format!("bg-{}-500", color)` は NG）。

判定: 🟢 セットアップの単純さという点でむしろ Next.js より扱いやすい。

### 5.4 shadcn/ui

**Next.js 側**: `npx shadcn add button` でコンポーネントのソースコードを自プロジェクトにコピーし、自由に改変する「vendoring」モデル。約50コンポーネントが揃っている。

**Topcoat 側**: **同じ vendoring モデルを持つ公式 UI レジストリ（Topcoat UI）があります。**

```sh
topcoat ui init          # components.toml とテーマ CSS を設置
topcoat ui add button    # src/components/button.rs にソースをコピー
```

ただし現時点でコンポーネントは以下の **12個のみ**です（[topcoat-ui レジストリ](https://github.com/tokio-rs/topcoat)実測）:

```
badge, button, card, checkbox, dropdown_menu, input,
label, progress, select, spinner, switch, textarea
```

**業務アプリで頻出する `table`（データテーブル）・`dialog`（モーダル）・`form`・`toast`（通知）・`tabs`・`popover`・`command`（コマンドパレット）・`calendar`・`date-picker`・`combobox` が丸ごとありません。** README のロードマップにも「More Topcoat UI components, full 'blocks' e.g. sign-in form」が未着手項目として残っています。

なお他の Rust フレームワーク（Leptos/Dioxus）向けの shadcn ポートも調べましたが、最も本家に近かった `RustForWeb/shadcn-ui` は2026年2月に "unmaintained" としてアーカイブされており、Rust エコシステム全体で見ても shadcn/ui 相当の完成品は今のところ存在しません。

判定: 🔴 「一覧テーブル + 編集ダイアログ + トースト通知」というバックオフィスアプリの定番構成が、UI コンポーネントレベルでほぼ自前実装になります。

### 5.5 ローカル LLM 連携

**Next.js 側**: Vercel AI SDK の `useChat` / `useCompletion` で、ストリーミング・状態管理・エラーハンドリング・tool call 表示までまとめて面倒を見てもらえる。バックエンドは Ollama 等の OpenAI 互換 API を叩く。

**Topcoat 側**: LLM クライアント自体の Rust エコシステムは成熟しています。

| クレート | GitHub star | 備考 |
|---|---|---|
| [rig](https://www.rig.rs/)（rig-core） | 8,048 | 20+ プロバイダをコンストラクタ1行で切替可能。型付き tool calling、pgvector 含む10+ ベクタストア対応 |
| [ollama-rs](https://github.com/pepperoni21/ollama-rs) | 1,049 | Ollama 特化 |
| [async-openai](https://github.com/64bit/async-openai) | 1,970 | OpenAI 互換 API 全般、直近DL最多クラス |

**しかし「Vercel AI SDK の `useChat` に相当するもの」は Rust エコシステムに存在しません。** ストリーム状態管理・自動再描画・エラー時リトライ・楽観的 UI といった部分は自前実装が必要です。

さらに Topcoat 側の制約が重なります。**Topcoat には Server-Sent Events（SSE）も WebSocket も実装されていません**（README ロードマップに両方が未着手項目として記載。vendored クレートを実際に検証しても、公開 API としての実装は見つかりませんでした）。したがってトークンストリーミング UI を作る現実的な選択肢は実質1つです:

`tower` feature で **axum::Router をサブルートとしてマウント**し、そこで `axum::response::sse::Sse` を使う（[tower.md](https://github.com/tokio-rs/topcoat/blob/main/crates/topcoat-router/docs/tower.md) に「既存アプリを1ルートずつ移行する典型構成」として明記されている）。

補足として、`topcoat_router::Body::new` は `http_body::Body<Data = Bytes> + Send + 'static` を受け取れるため、chunked HTTP 配信自体は Topcoat のルーティング層だけでも可能です。ただし SSE のようなフレーミングは自分で実装する必要があり、受け取ったストリームを DOM に流し込むクライアント側プリミティブ（`EventSource` 相当）も存在しないため、実用上は axum マウントに頼ることになります。

判定: 🟡 LLM 呼び出し自体は問題ないが、**ストリーミング UI（チャット画面の見た目や状態管理）は Vercel AI SDK 相当がなく丸ごと自前実装**になります。

### 5.6 認証・セッション

**Next.js 側**: NextAuth.js / Auth.js でプロバイダ（Google, GitHub, credentials 等）を設定ファイルに列挙するだけで OAuth・セッション管理が動く。

**Topcoat 側**: **セッション機構は組み込まれていますが、「認証」自体は roadmap の未着手項目です。**

組み込みセッションの設計は堅実です（[session.md](https://github.com/tokio-rs/topcoat/blob/main/crates/topcoat/docs/session.md)）:
- トークンは32バイトの暗号学的乱数。**サーバーには SHA-256 ハッシュのみ保存**（DB 漏洩時も生トークンは復元不可）
- デフォルトで `__Host-` prefix + `Secure` + `HttpOnly` + `SameSite=Lax` のハードンドクッキー
- ログイン時は常に新トークンを発行（セッション固定攻撃対策）、CSRF 対策の `OriginLayer` も同時に有効化される
- ただしストレージ（セッションテーブル・ユーザーモデル）は完全に自前実装（BYO storage）

一方で以下はすべて自前実装が必要です:
- パスワードハッシュ（argon2 等のクレートを自分で選定）
- OAuth / OIDC プロバイダ連携
- メール認証・パスワードリセット（ロードマップの「Emailing」も未着手）
- ロール・権限管理

axum エコシステムの `axum-login`（1,010★）や `tower-sessions`（418★）もありますが、最終リリースがそれぞれ約12ヶ月・半年近く前で更新頻度は落ちています。Topcoat は独自セッションを持つため、これらとの併用は推奨されません。

判定: 🟡 セッションの土台は堅実だが、NextAuth のような「認証プロバイダをすぐ差し込める」体験はなく、認可・ユーザー管理は全部自前になります。

### 5.7 型安全性

これは Rust 側が明確に優位な領域です。

- Prisma の型安全性は生成された TypeScript 型に依存し、`$queryRaw` を書いた瞬間に失われます。一方 sqlx の `query!` マクロは**実際の DB に接続してコンパイル時に SQL を検証**します（Prisma にはこの機能自体がありません）。
- Topcoat の `view!` マクロ内の Rust 式も、`$(...)` として JS にトランスパイルされる式も、**すべてコンパイル時に型チェック**されます。JSX の中の Tailwind クラス文字列やテンプレートリテラルが型チェックされないのと対照的です。

判定: 🟢 Rust の型システムの恩恵はテンプレート層にも及ぶ。

### 5.8 開発体験

**ビルドループ**: `topcoat dev` は React の Fast Refresh のような「コンポーネント状態を保持したままの差分更新（HMR）」ではなく、**ソース変更を検知してフルリビルド → プロセス再起動 → ブラウザ自動リロード**という方式です（[getting_started.md](https://github.com/tokio-rs/topcoat/blob/main/crates/topcoat/docs/getting_started.md)）。同ドキュメントには "Improving build times" という節があり、ビルド時間が課題であることは公式も認めています。Next.js の Turbopack HMR（数十〜数百ミリ秒）とは体感で1〜2桁の差が出ます。

**AI コーディング支援**: Topcoat の発表ブログで作者は「AI がある今、言語の壁は学習データの量の問題に過ぎない」という趣旨を述べていますが、この主張は**皮肉にも Topcoat 自身には当てはまりにくい**状況です。公開4日のため学習データにほぼ存在せず、`view!`・`$(...)`・`#[shard]`・`#[procedure]` はすべて Topcoat 独自の DSL で、既存の Rust 知識も転用しにくい部分があります。一方でリポジトリ自体は `AGENTS.md` / `CLAUDE.md` / `.agents/skills/` を同梱しており、AI エージェントにドキュメントを読ませて使う前提で設計されている点は明確な救いです。ドキュメント自体の量・質も公開直後としては異例に充実しています（Topcoat 本体だけで16本、姉妹クレートにも複数）。

判定: 🔴 開発ループの速度、🔴 現時点の AI 支援の効きやすさ、🟢 将来的なAIフレンドリー設計への意欲。

---

## 6. セキュリティ上の注意

`#[procedure]`（サーバー関数）と `#[shard]`（HTML 断片の再レンダリング）は、どちらも実体としては**通常の HTTP API エンドポイント**として公開されます。公式ドキュメントはいずれも太字で次のように警告しています:

> "every procedure is exposed as an API endpoint from your server; anyone can call it with any arguments, so inputs can be spoofed and **must not be trusted**"

Next.js の Server Actions も同様の注意が必要ですが、Topcoat では `$(...)` 式の記法が「ふつうの Rust 関数呼び出し」に見えるため、**信頼できないユーザー入力であることを見落としやすい**設計になっている点に注意が必要です。バックオフィス業務アプリは「社内向けだから」と気を緩めがちですが、procedure/shard の引数はサーバー側で必ず権限・妥当性を再検証してください。

---

## 7. 今のアプリを Topcoat で作るとどうなるか

バックオフィス業務改善アプリの典型的な構成要素について、今日時点でどこまで Topcoat だけで作れるかをまとめます。

| 機能 | 今日そのまま作れる | 自前実装が必要 | 備考 |
|---|---|---|---|
| 一覧テーブル表示 | — | ✅ | `table` コンポーネント自体が無い |
| フィルタ・検索フォーム | ✅（基本） | 一部 | `Form<T>` は使えるが、複雑な絞り込みは Toasty のクエリ機能不足で raw SQL になりがち |
| ダイアログでの編集 | — | ✅ | `dialog` コンポーネントが無い |
| トースト通知 | — | ✅ | `toast` コンポーネントが無い |
| 集計・ダッシュボード | — | ✅（raw SQL） | Toasty に集計関数が無い |
| ログイン・セッション | ✅（土台） | 一部 | セッション機構はあるが認証プロバイダ・パスワード管理は自前 |
| LLM への問い合わせ | ✅ | — | rig / ollama-rs で問題なし |
| LLM 応答のストリーミング表示 | — | ✅ | SSE 非対応、`useChat` 相当なし |
| フォームバリデーション | — | ✅ | ロードマップの「Validations」が未着手 |

判定の傾向として、**「型安全に書ける」「Tailwind・セッションの土台は良い」という下地の良さ**と、**「業務アプリの中核となる UI 部品・集計クエリ・認証・LLM ストリーミング UI がごっそり自前実装になる」という現実**が同居しています。

---

## 8. 結論と推奨アクション

### 結論

Topcoat の設計思想自体は的確です。tokio-rs 公式であること、Tailwind 統合やセッションのセキュリティ設計（トークンハッシュ化、`__Host-` cookie、CSRF 対策）の完成度、ドキュメントの充実度は、公開4日のプロジェクトとしては異例です。「サーバー駆動 + 部分的リアクティビティ」という発想は、常時ネットワークが速い社内バックオフィスアプリと本質的に相性が良いでしょう。

一方で、**「Rust で書き直す」ことの実質的な意味は、Prisma・shadcn/ui・Vercel AI SDK・NextAuth という4つの成熟したプロダクトが今提供している機能の多くを、自分で作り直すということです。** 特に UI コンポーネント（table/dialog/toast 等の欠如）と ORM の集計クエリ、LLM ストリーミング UI の3点は、業務改善アプリでは避けて通れない部分です。

### 推奨アクション

1. **今すぐ全面移行はしない**。既存の Next.js 版は維持する。
2. 判断材料として、以下を含む**小さな PoC** を作る:
   - 1テーブルの CRUD + Toasty + PostgreSQL + マイグレーション（`src/bin/cli.rs` の自作コストを実測する）
   - Topcoat UI の button/input/card を使い、table・dialog・toast 相当を自作してみる（不足コストの実測）
   - Ollama への1回の問い合わせを、axum マウント + SSE でストリーミング表示してみる（Topcoat 単体には WebSocket も SSE もない）
   - `topcoat dev` のビルドループを実際に数十回試し、体感速度を確認する
3. **6〜12ヶ月後に再評価する**。特に以下のロードマップ項目が埋まれば評価は大きく変わります: Authentication、SSE、More Topcoat UI components / full blocks、Toasty の集計関数対応。

---

## 9. 付録

### 調査時点のメトリクス（2026-07-26、GitHub API / crates.io API 実測）

| プロジェクト | バージョン | GitHub star | 最終 push | crates.io 累計DL |
|---|---|---|---|---|
| topcoat | v0.4.0（2026-07-22） | 3,136 | 2026-07-25 | 1,627 |
| toasty | v0.9.0（2026-07-24） | 2,907 | 2026-07-24 | 12,416 |
| sqlx | 0.9.0 | 17,345 | 2026-07-10 | 31.6M（直近） |
| sea-orm | 2.0.0 | 9,817 | 2026-07-23 | 3.41M（直近） |
| diesel | 2.3.11 | 14,128 | 2026-07-24 | 5.88M（直近） |
| rig-core | v0.40.0 | 8,048 | 2026-07-25 | 1.19M（直近） |
| prisma-client-rust | — | 1,921 | 2025-03-12（アーカイブ済み） | — |

### 検証済みの事項（デモ実装で実測）

- **Topcoat には WebSocket も SSE も実装されていない**（2026-07-26、vendored クレート `topcoat-0.4.0` を実際に検証）。README ロードマップで両方が `- [ ]` 表記であることに加え、コード中の唯一の WebSocket 実装は `dev.rs` の dev サーバ用ライブリロード内部チャネルで公開 API ではないことを確認した。5.5節の記述はこの検証結果に基づき修正済み。

### 確認できなかった事項（憶測で埋めていません）

- Toasty の集計関数（COUNT/GROUP BY 等）が API レベルで完全に存在しないかどうか — ガイド全体の検索では記述ゼロだったが、100%の断定はできない
- `docs/dev/roadmap.md`（Toasty）が一部陳腐化している点 — マイグレーション・多対多リレーション・`LIKE`/`ILIKE` は「未実装」表記のまま実際には動いた
- Topcoat のマクロ展開時のエラーメッセージの品質（利用者からの報告事例が少ない）
- ワークスペース構成時の Tailwind `@source` 設定の具体的な書き方
- `axum-login` を Topcoat の `tower` feature 経由で使えるかどうか（理論上は可能だが実例は見つからず）
- Reddit 等でのコミュニティの詳しい反応、非公開のベンチマーク数値

### 主要な出典

- [Announcing Topcoat（tokio.rs 公式ブログ, 2026-07-22）](https://tokio.rs/blog/2026-07-22-announcing-topcoat)
- [tokio-rs/topcoat GitHub](https://github.com/tokio-rs/topcoat)
- [topcoat runtime.md](https://github.com/tokio-rs/topcoat/blob/main/crates/topcoat/docs/runtime.md) / [tailwind.md](https://github.com/tokio-rs/topcoat/blob/main/crates/topcoat/docs/tailwind.md) / [ui.md](https://github.com/tokio-rs/topcoat/blob/main/crates/topcoat/docs/ui.md) / [session.md](https://github.com/tokio-rs/topcoat/blob/main/crates/topcoat/docs/session.md) / [functions_not_middlewares.md](https://github.com/tokio-rs/topcoat/blob/main/crates/topcoat/docs/functions_not_middlewares.md)
- [docs.rs/topcoat](https://docs.rs/topcoat/latest/topcoat/)
- [tokio-rs/toasty GitHub](https://github.com/tokio-rs/toasty) / [Toasty roadmap](https://github.com/tokio-rs/toasty/blob/main/docs/dev/roadmap.md) / [schema-management.md](https://github.com/tokio-rs/toasty/blob/main/docs/guide/src/schema-management.md)
- [Hacker News: Topcoat 議論（131pt, 47 comments）](https://news.ycombinator.com/item?id=48952067)
- [prisma-client-rust（アーカイブ済み）](https://github.com/Brendonovich/prisma-client-rust) / [Prisma 7 announcement](https://www.prisma.io/blog/announcing-prisma-orm-7-0-0)
- [rig 公式サイト](https://www.rig.rs/)
