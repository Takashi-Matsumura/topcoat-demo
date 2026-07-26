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
    .contact-form {
        display: flex;
        flex-direction: column;
        gap: 0.75rem;
        width: min(24rem, 90vw);
    }
    .contact-form label {
        display: flex;
        flex-direction: column;
        gap: 0.25rem;
    }
    .contact-form input {
        font-size: 1rem;
        padding: 0.5rem;
        border-radius: 0.375rem;
        border: 1px solid #ccc;
    }
    .error {
        color: #c00;
        margin: 0;
        font-size: 0.9rem;
    }
    .success {
        color: #0a7a2f;
        margin: 0;
    }
    .todo-form {
        display: flex;
        gap: 0.5rem;
    }
    .todo-form input {
        font-size: 1rem;
        padding: 0.5rem;
        border-radius: 0.375rem;
        border: 1px solid #ccc;
    }
    .todo-list {
        list-style: none;
        padding: 0;
        width: min(24rem, 90vw);
        display: flex;
        flex-direction: column;
        gap: 0.5rem;
    }
    .todo-list li {
        display: flex;
        justify-content: space-between;
        align-items: center;
        padding: 0.5rem 0.75rem;
        border: 1px solid #ddd;
        border-radius: 0.375rem;
    }
    .streaming-note {
        width: min(32rem, 90vw);
        color: #555;
        font-size: 0.9rem;
        line-height: 1.6;
    }
    .streaming-box {
        width: min(32rem, 90vw);
        min-height: 4rem;
        padding: 1rem;
        border: 1px solid #ddd;
        border-radius: 0.5rem;
        background: #fafafa;
    }
    .streaming-controls {
        display: flex;
        gap: 0.5rem;
    }
"#;

struct NavItem {
    url: &'static str,
    label: &'static str,
}

const NAV_ITEMS: &[NavItem] = &[
    NavItem { url: "/", label: "hello" },
    NavItem { url: "/button", label: "button" },
    NavItem { url: "/form", label: "form" },
    NavItem { url: "/todos", label: "todos" },
    NavItem { url: "/streaming", label: "streaming" },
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
