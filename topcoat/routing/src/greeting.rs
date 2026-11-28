use topcoat::{
    Result,
    context::Cx,
    router::page,
    view::{View, view},
};

// 収集されない。
#[page]
async fn greeting_root(cx: &Cx) -> Result<impl View> {
    let title = "Greeting Root";
    Ok(view! { crate::template(title: title) })
}

// GET /greeting-home
#[page("/greeting-home")]
async fn greeting_home(cx: &Cx) -> Result<impl View> {
    let title = "Greeting Home";
    Ok(view! { crate::template(title: title) })
}
