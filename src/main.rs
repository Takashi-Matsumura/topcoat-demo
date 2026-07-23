use topcoat::{
    Result,
    router::{Router, RouterBuilderDiscoverExt, page},
    view::{component, view},
};

#[tokio::main]
async fn main() {
    topcoat::start(Router::builder().discover().build()).await.unwrap();
}

const SOURCE: &str = include_str!("main.rs");

const STYLE: &str = r#"
    body {
        margin: 0;
        height: 100vh;
        display: flex;
        flex-direction: column;
        font-family: system-ui, sans-serif;
    }
    .hero {
        flex: 1;
        display: flex;
        align-items: center;
        justify-content: center;
    }
    .hero h1 {
        font-size: 3rem;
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
