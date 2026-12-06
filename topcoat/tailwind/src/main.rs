use topcoat::{
    Result,
    asset::{AssetBundle, RouterBuilderAssetExt},
    context::Cx,
    router::{RouterBuilderDiscoverExt, Slot, layout, module_router, page},
    tailwind,
    view::{View, view},
};

#[tokio::main]
async fn main() {
    topcoat::start(
        module_router!()
            .discover()
            .assets(AssetBundle::load().unwrap())
            .build(),
    )
    .await
    .unwrap();
}

#[layout]
async fn layout(cx: &Cx, slot: Slot<'_>) -> Result<impl View> {
    Ok(view! {
        <!DOCTYPE html>
        <html>
            <head><link rel="stylesheet" href=(tailwind::stylesheet!())></head>
            <body class="h-screen">(slot)</body>
        </html>
    })
}

#[page]
async fn home(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <h1>"Hello World!"</h1>
        <div class="flex flex-col h-9/10">
            <div class="grow"><span>"Hello"</span></div>
            <div><span>"World!"</span></div>
        </div>
    })
}
