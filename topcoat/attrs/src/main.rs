use topcoat::{
    Result,
    asset::{AssetBundle, RouterBuilderAssetExt},
    context::Cx,
    router::{RouterBuilderDiscoverExt, module_router, page},
    runtime::{RuntimeLayer, signal},
    view::{View, attributes, class, view},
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

#[page]
async fn home(cx: &Cx) -> Result<impl View> {
    let title = "Hello World!";

    let classed = signal(cx, || false);

    let disabled = signal(cx, || false);

    // attributes! / class! はサーバサイドで処理されるため通信が発生する。
    let attrs = attributes! {
        type="text"
        placeholder="input text ..."
        class=(class!("classed" if classed.get()))
        if disabled.get() {
            disabled="disabled"
        }
    };

    Ok(view! {
        <!DOCTYPE html>
        <html>
            <head>
                <title>(title)</title>
                <style>
                    r#"
                    .classed {
                        background-color: green;
                    }
                    "#
                </style>
                topcoat::runtime::script()
            </head>
            <body>
                <h1>(title)</h1>
                <div>
                    <div>
                        <input
                            id="kind-chk"
                            type="checkbox"
                            @change=$(|_e| { classed.set(!classed.get()) })
                        />
                        <label for="kind-chk">"色"</label>

                        <input
                            id="disable-chk"
                            type="checkbox"
                            @change=$(|_e| { disabled.set(!disabled.get()) })
                        />
                        <label for="disable-chk">"無効化"</label>
                    </div>
                    <div><input (attrs) /></div>
                </div>
            </body>
        </html>
    })
}
