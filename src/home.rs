use topcoat::{
    Result,
    router::page,
    view::{component, view},
};

use crate::layout::source_view;

const SOURCE: &str = include_str!("home.rs");

#[page("/")]
async fn home() -> Result {
    view! {
        <div class="hero">
            hello(name: "World")
        </div>
        source_view(source: SOURCE)
    }
}

#[component]
async fn hello(name: &str) -> Result {
    view! {
        <h1>"Hello, " (name) "!"</h1>
    }
}
