use topcoat::{
    Result,
    router::page,
    runtime::shard,
    view::view,
};

use crate::layout::source_view;

const SOURCE: &str = include_str!("streaming.rs");

// 本物のLLM応答の代わりに、あらかじめ用意した固定の文章を単語単位で
// 少しずつ返す。「サーバーが生成しながらプッシュする」体験自体は
// Topcoatには無いので、ここではボタンを押すたびに次の単語までを
// #[shard] で取り直す形でシミュレートする。
const RESPONSE_WORDS: &[&str] = &[
    "Topcoat", "には", "Server-Sent", "Events", "も", "WebSocket", "も",
    "まだ", "実装されていません。", "そのため", "LLMの", "トークンが",
    "自動的に", "増えていく", "ストリーミング表示は、", "サーバー側の",
    "コードだけでは", "作れません。", "実現するには", "axumマウント",
    "+", "SSEなど、", "別の仕組みを", "組み込む必要があります。",
];

fn joined_up_to(count: usize) -> String {
    RESPONSE_WORDS.iter().take(count).copied().collect::<Vec<_>>().join(" ")
}

#[page("/streaming")]
async fn streaming_page() -> Result {
    let total_chunks = RESPONSE_WORDS.len() as f64;

    view! {
        signal chunk_count = 0.0;
        // 関数のローカル変数(total_chunks)をそのまま$(...)内でキャプチャ
        // すると借用のライフタイムエラーになるため、一度signalに詰め替える。
        signal total = total_chunks;

        <div class="hero">
            <h1>"ロードマップの壁: ストリーミングUI"</h1>
            <p class="streaming-note">
                "「次のチャンク」を押すたびに "
                <code>"#[shard]"</code>
                " を呼び直し、サーバーに保存した固定の応答文を少しずつ返します。"
                "本物のLLMストリーミングのように自動でトークンが増えていく見た目は、"
                "SSE も WebSocket も無い Topcoat 単体では作れません。"
            </p>
            <div class="streaming-box">
                partial_response(chunk_count: $(chunk_count.get()))
            </div>
            <div class="streaming-controls">
                <button @click=$(|_e| {
                    if chunk_count.get() < total.get() {
                        chunk_count.set(chunk_count.get() + 1.0);
                    }
                })>"次のチャンク"</button>
                <button @click=$(|_e| chunk_count.set(0.0))>"リセット"</button>
            </div>
        </div>
        source_view(source: SOURCE)
    }
}

#[shard]
async fn partial_response(chunk_count: f64) -> Result {
    let text = joined_up_to(chunk_count as usize);
    view! {
        <p>(text)</p>
    }
}
