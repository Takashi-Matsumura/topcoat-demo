use std::sync::Mutex;

use serde::Serialize;
use topcoat::{
    Result,
    context::{Cx, app_context},
    router::{RouterErrorExt, page, path_param},
    runtime::{Event, procedure, shard},
    view::{component, view},
};

use crate::layout::source_view;

const SOURCE: &str = include_str!("todos.rs");

#[derive(Clone, Serialize)]
pub(crate) struct Todo {
    pub(crate) id: u64,
    pub(crate) title: String,
}

struct TodoStoreState {
    todos: Vec<Todo>,
    next_id: u64,
}

pub(crate) struct TodoStore(Mutex<TodoStoreState>);

impl TodoStore {
    pub(crate) fn new() -> Self {
        Self(Mutex::new(TodoStoreState {
            todos: vec![
                Todo { id: 1, title: "topcoatのドキュメントを読む".to_owned() },
                Todo { id: 2, title: "デモページを作る".to_owned() },
            ],
            next_id: 3,
        }))
    }

    pub(crate) fn list(&self) -> Vec<Todo> {
        self.0.lock().unwrap().todos.clone()
    }

    fn add(&self, title: String) {
        let mut state = self.0.lock().unwrap();
        let id = state.next_id;
        state.next_id += 1;
        state.todos.push(Todo { id, title });
    }

    fn remove(&self, id: u64) {
        self.0.lock().unwrap().todos.retain(|todo| todo.id != id);
    }

    fn find(&self, id: u64) -> Option<Todo> {
        self.0.lock().unwrap().todos.iter().find(|todo| todo.id == id).cloned()
    }
}

// procedureの引数・戻り値は $(...) 式と同じ語彙(f64/bool/String/...)に
// 属する必要があり、Errはクライアントから観測できない。バリデーション
// 結果は Ok(bool) としてデータで返す。
#[procedure]
async fn add_todo(cx: &Cx, title: String) -> Result<bool> {
    let title = title.trim();
    if title.is_empty() {
        return Ok(false);
    }
    let store: &TodoStore = app_context(cx);
    store.add(title.to_owned());
    Ok(true)
}

#[procedure]
async fn delete_todo(cx: &Cx, id: f64) -> Result<bool> {
    let store: &TodoStore = app_context(cx);
    store.remove(id as u64);
    Ok(true)
}

#[path_param(error = not_found)]
struct TodoId(u64);

#[page("/todos")]
async fn todos_page() -> Result {
    view! {
        signal version = 0.0;
        signal new_title = String::new();

        <div class="hero">
            <h1>"Todos"</h1>
            <div class="todo-form">
                <input
                    :value=$(new_title.get())
                    @input=$(|e: Event| new_title.set(e.target.value))
                    placeholder="やること"
                >
                <button @click=$(async |_e| {
                    let added = add_todo(new_title.get()).await;
                    if added {
                        new_title.set("".to_owned());
                        version.set(version.get() + 1.0);
                    }
                })>"追加"</button>
            </div>
            todos_list(version: $(version.get()))
            <p>"同じ一覧を "<a href="/api/todos">"JSON API (#[route] + Json<T>)"</a>" でも取得できます"</p>
        </div>
        source_view(source: SOURCE)
    }
}

// 追加はサーバーの最新状態をshardで丸ごと再取得するので確実だが、削除
// ボタンはshardの内側にあり、外側のview!が持つversion signalへは手が
// 届かない(shard外のsignalを読み書きできるのは、そのshardを呼び出す側
// の引数式だけ)。そのためtodo_row自身のローカルsignalで見た目だけ即時
// に隠し、次にversionが変化した際(=次の追加時)にshardが再取得した一覧
// と実データが再び一致する。
#[shard]
async fn todos_list(cx: &Cx, version: f64) -> Result {
    // versionはshard再描画のトリガーとしてのみ使う(値そのものは参照しない)。
    let _ = version;
    let store: &TodoStore = app_context(cx);
    let todos = store.list();
    view! {
        <ul class="todo-list">
            for todo in todos {
                todo_row(id: todo.id as f64, title: todo.title.clone())
            }
        </ul>
    }
}

#[component]
async fn todo_row(id: f64, title: String) -> Result {
    let href = format!("/todos/{}", id as u64);
    view! {
        signal removed = false;
        // コンポーネント引数(id)をそのまま$(...)内でキャプチャすると
        // 借用のライフタイムエラーになるため、一度signalに詰め替える。
        signal todo_id = id;

        <li :hidden=$(removed.get())>
            <a href=(href)>(title)</a>
            <button @click=$(async |_e| {
                delete_todo(todo_id.get()).await;
                removed.set(true);
            })>"削除"</button>
        </li>
    }
}

#[page("/todos/{todo_id}")]
async fn todo_detail_page(cx: &Cx) -> Result {
    let id = *path_param::<TodoId>(cx)?;
    let store: &TodoStore = app_context(cx);
    let todo = store.find(id).ok_or_not_found()?;

    view! {
        <div class="hero">
            <h1>(todo.title)</h1>
            <a href="/todos">"一覧へ戻る"</a>
        </div>
    }
}
