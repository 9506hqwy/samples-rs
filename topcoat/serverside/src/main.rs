use topcoat::{
    Result,
    asset::{AssetBundle, RouterBuilderAssetExt},
    context::Cx,
    router::{RouterBuilderDiscoverExt, module_router, page},
    runtime::{RuntimeLayer, Signal, procedure, shard, signal},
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
    let proc_counter = signal(cx, || 0usize);
    let shard_counter = signal(cx, || 0usize);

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
                    <h2>"Procedure "</h2>
                    <div>
                        <button
                            @click=$(async |_e| {
                                let v = show_proc_counter(proc_counter.get()).await;
                                proc_counter.set(v);
                            })
                        >
                            "Add"
                        </button>
                        <div><span>$(proc_counter.get())</span></div>
                    </div>
                </div>
                <div>
                    <h2>"Shard"</h2>
                    <div>
                        <button
                            @click=$(|_e| shard_counter.set(shard_counter.get() + 1))
                        >
                            "Add"
                        </button>
                    </div>
                    show_shard_counter(counter: shard_counter)
                </div>
            </body>
        </html>
    })
}

#[page]
async fn home(cx: &Cx) -> Result<impl View> {
    let title = "Hello World!";
    Ok(view! { template(title: title) })
}

#[procedure]
async fn show_proc_counter(cx: &Cx, value: usize) -> Result<usize> {
    Ok(value + 1)
}

#[shard]
async fn show_shard_counter(cx: &Cx, counter: Signal<usize>) -> Result<impl View> {
    Ok(view! { <div><span>(counter.get())</span></div> })
}
