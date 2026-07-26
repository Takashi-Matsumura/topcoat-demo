mod api_todos;
mod button;
mod form;
mod home;
mod layout;
mod streaming;
mod todos;

use topcoat::{
    asset::{AssetBundle, RouterBuilderAssetExt},
    router::{Router, RouterBuilderDiscoverExt},
};

use todos::TodoStore;

#[tokio::main]
async fn main() {
    topcoat::start(
        Router::builder()
            .assets(AssetBundle::load().unwrap())
            .app_context(TodoStore::new())
            .discover()
            .build(),
    )
    .await
    .unwrap();
}
