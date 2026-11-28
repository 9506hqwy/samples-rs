pub mod bye;
pub mod greeting;

use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn template(cx: &Cx, title: &str) -> Result<impl View> {
    Ok(view! {
        <!DOCTYPE html>
        <html>
            <head><title>(title)</title></head>
            <body><h1>(title)</h1></body>
        </html>
    })
}
