use topcoat::{
    Result,
    asset::{AssetBundle, RouterBuilderAssetExt},
    router::{Router, RouterBuilderDiscoverExt, page},
    view::{component, view},
};

#[tokio::main]
async fn main() {
    topcoat::start(
        Router::builder()
            .assets(AssetBundle::load().unwrap())
            .discover()
            .build(),
    )
    .await
    .unwrap();
}

const SOURCE: &str = include_str!("main.rs");

const STYLE: &str = r#"
    body {
        margin: 0;
        min-height: 100vh;
        display: flex;
        flex-direction: column;
        font-family: system-ui, sans-serif;
    }
    nav {
        padding: 0.75rem 1rem;
        border-bottom: 1px solid #ddd;
    }
    nav a {
        margin-right: 1rem;
        color: #333;
    }
    .hero {
        flex: 1;
        display: flex;
        flex-direction: column;
        gap: 1.5rem;
        align-items: center;
        justify-content: center;
    }
    .hero h1 {
        font-size: 3rem;
        margin: 0;
    }
    .hero button {
        font-size: 1.1rem;
        padding: 0.6rem 1.5rem;
        border-radius: 0.5rem;
        border: 1px solid #ccc;
        background: #f5f5f5;
        cursor: pointer;
    }
    .hero button:hover {
        background: #e8e8e8;
    }
    .source {
        margin: 0;
        padding: 1rem;
        background: #1e1e1e;
        color: #d4d4d4;
        max-height: 35vh;
        overflow: auto;
        font-size: 0.85rem;
        box-sizing: border-box;
    }
"#;

#[component]
async fn nav_bar() -> Result {
    view! {
        <nav>
            <a href="/">"hello"</a>
            <a href="/button">"button"</a>
        </nav>
    }
}

#[page("/")]
async fn home() -> Result {
    view! {
        <!DOCTYPE html>
        <html>
            <head>
                <title>"Hello world"</title>
                topcoat::dev::script()
                <style>(STYLE)</style>
            </head>
            <body>
                nav_bar()
                <div class="hero">
                    hello(name: "World")
                </div>
                <pre class="source"><code>(SOURCE)</code></pre>
            </body>
        </html>
    }
}

#[component]
async fn hello(name: &str) -> Result {
    view! {
        <h1>"Hello, " (name) "!"</h1>
    }
}

#[page("/button")]
async fn button_page() -> Result {
    view! {
        <!DOCTYPE html>
        <html>
            <head>
                <title>"Button"</title>
                topcoat::dev::script()
                topcoat::runtime::script()
                <style>(STYLE)</style>
            </head>
            <body>
                nav_bar()
                <div class="hero">
                    counter_button(label: "クリックしてね")
                </div>
                <pre class="source"><code>(SOURCE)</code></pre>
            </body>
        </html>
    }
}

// クリックするたびにカウントアップするだけの、最小構成のボタンコンポーネント。
//
// `signal` でブラウザ側の状態(count)を宣言し、`@click` イベントハンドラに
// `$(...)` 式(サーバーとブラウザの両方で解釈される、型チェック付きの
// Rust/JS 共有コード)を渡す。クリックされるとブラウザ内だけで
// `count` が更新され、それを読んでいる `$(count.get())` も
// サーバーに問い合わせず即座に再描画される。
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
