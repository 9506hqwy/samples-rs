use std::env;

use topcoat::{
    Result,
    asset::{AssetBundle, RouterBuilderAssetExt, asset},
    context::Cx,
    router::{RouterBuilderDirectoryExt, RouterBuilderDiscoverExt, module_router, page},
    view::{View, component, view},
};

#[tokio::main]
async fn main() {
    let cur_exe = env::current_exe().unwrap();
    let exe_dir = cur_exe.parent().unwrap();
    let public_dir = exe_dir.join("public");

    topcoat::start(
        module_router!()
            .discover()
            // asset はコンテンツハッシュ付きのファイル名に置換され出力される。
            .assets(AssetBundle::load().unwrap())
            // public_dir / serve_dir は出力先に複製されない。
            .public_dir(public_dir)
            .build(),
    )
    .await
    .unwrap();
}

#[component]
async fn template(cx: &Cx, title: &str) -> Result<impl View> {
    Ok(view! {
        <!DOCTYPE html>
        <html>
            <head>
                <title>(title)</title>
                <link rel="stylesheet" href=(asset!("./assets/style.css")) />
                <script src="func.js"></script>
            </head>
            <body><h1>(title)</h1></body>
        </html>
    })
}

#[page]
async fn home(cx: &Cx) -> Result<impl View> {
    let title = "Hello World!";
    Ok(view! { template(title: title) })
}
