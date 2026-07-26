use topcoat::{
    Result,
    context::{Cx, app_context},
    router::{Json, route},
};

use crate::todos::TodoStore;

// Next.js の `app/api/todos/route.ts` に相当する API ルート。ページと違い
// HTMLではなくJSONを返すだけなので、#[page]ではなく#[route]を使う。
#[route(GET "/api/todos")]
async fn api_todos(cx: &Cx) -> Result<Json<Vec<crate::todos::Todo>>> {
    let store: &TodoStore = app_context(cx);
    Ok(Json(store.list()))
}
