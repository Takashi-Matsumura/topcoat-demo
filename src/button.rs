use topcoat::{
    Result,
    router::page,
    view::{component, view},
};

use crate::layout::source_view;

const SOURCE: &str = include_str!("button.rs");

#[page("/button")]
async fn button_page() -> Result {
    view! {
        <div class="hero">
            counter_button(label: "クリックしてね")
        </div>
        source_view(source: SOURCE)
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
