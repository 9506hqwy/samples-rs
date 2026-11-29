use topcoat::{
    Result,
    asset::{AssetBundle, RouterBuilderAssetExt},
    context::Cx,
    router::{RouterBuilderDiscoverExt, module_router, page},
    runtime::{RuntimeLayer, signal},
    view::{View, component, view},
};

#[tokio::main]
async fn main() {
    topcoat::start(
        module_router!()
            .discover()
            .assets(AssetBundle::load().unwrap())
            .layer(RuntimeLayer::new())
            .build(),
    )
    .await
    .unwrap();
}

#[component]
async fn template(cx: &Cx, title: &str) -> Result<impl View> {
    // $(...) は初期レンダリングの Rust とクライアントサイドの Javascript で実行
    let counter = signal(cx, || 0usize);

    Ok(view! {
        <!DOCTYPE html>
        <html>
            <head>
                <title>(title)</title>
                topcoat::runtime::script()
            </head>
            <body>
                <h1>(title)</h1>
                <div>
                    <button @click=$(|_e| counter.set(counter.get() + 1))>"Add"</button>
                </div>
                <div><span>$(counter.get())</span></div>
            </body>
        </html>
    })
}

#[page]
async fn home(cx: &Cx) -> Result<impl View> {
    let title = "Hello World!";
    Ok(view! { template(title: title) })
}
