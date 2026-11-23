use topcoat::{
    Result,
    context::Cx,
    router::{module_router, page},
    view::{View, view},
};

#[tokio::main]
async fn main() {
    topcoat::start(module_router!().build()).await.unwrap();
}

#[page]
async fn home(cx: &Cx) -> Result<impl View> {
    let title = "Hello World!";

    Ok(view! {
        <!DOCTYPE html>
        <html>
            <head><title>(title)</title></head>
            <body><h1>(title)</h1></body>
        </html>
    })
}
