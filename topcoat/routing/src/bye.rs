use topcoat::{
    Result,
    context::Cx,
    router::page,
    view::{View, view},
};

// GET /bye
#[page("/bye")]
async fn bye_root(cx: &Cx) -> Result<impl View> {
    let title = "Bye Root";
    Ok(view! { crate::template(title: title) })
}

// 収集されない。
#[page("./home")]
async fn bye_home(cx: &Cx) -> Result<impl View> {
    let title = "Bye Home";
    Ok(view! { crate::template(title: title) })
}
