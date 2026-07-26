use topcoat::{
    Result,
    context::Cx,
    router::{NotFoundError, Slot, StatusCode, layout, uri},
    view::{component, view},
};

pub(crate) const STYLE: &str = r#"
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
        text-decoration: none;
    }
    nav a[aria-current="page"] {
        color: #000;
        font-weight: 600;
        text-decoration: underline;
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

struct NavItem {
    url: &'static str,
    label: &'static str,
}

const NAV_ITEMS: &[NavItem] = &[
    NavItem { url: "/", label: "hello" },
    NavItem { url: "/button", label: "button" },
];

#[component]
async fn nav_bar(cx: &Cx) -> Result {
    let current = uri(cx).path();
    view! {
        <nav>
            for item in NAV_ITEMS {
                <a href=(item.url) if item.url == current { aria-current="page" }>
                    (item.label)
                </a>
            }
        </nav>
    }
}

// 各ページモジュールが `include_str!("<自ファイル名>.rs")` で自身のソースを
// 定数化し、ここへ渡してレイアウト共通の見た目でソース表示を行う。
#[component]
pub(crate) async fn source_view(source: &str) -> Result {
    view! {
        <pre class="source"><code>(source)</code></pre>
    }
}

#[layout("/")]
async fn root_layout(slot: Slot<'_>) -> Result {
    let content = match slot.await {
        Err(error) if error.downcast_ref::<NotFoundError>().is_some() => view! {
            (StatusCode::NOT_FOUND)
            <div class="hero">
                <h1>"404"</h1>
                <p>"ページが見つかりませんでした"</p>
            </div>
        },
        content => content,
    }?;

    view! {
        <!DOCTYPE html>
        <html>
            <head>
                <title>"Topcoat demo"</title>
                topcoat::dev::script()
                topcoat::runtime::script()
                <style>(STYLE)</style>
            </head>
            <body>
                nav_bar()
                (content)
            </body>
        </html>
    }
}
