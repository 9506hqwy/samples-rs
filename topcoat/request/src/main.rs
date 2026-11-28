use serde::{Deserialize, Serialize};
use topcoat::{
    Result,
    context::Cx,
    router::{
        RouterBuilderDiscoverExt, content::Form, module_router, page, path_param, query_params,
        request::try_headers,
    },
    view::{View, component, view},
};

#[tokio::main]
async fn main() {
    topcoat::start(module_router!().discover().build())
        .await
        .unwrap();
}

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

// -----------------------------------------------------------------------------------------------

#[page(QUERY "/")]
async fn method_get(cx: &Cx) -> Result<impl View> {
    let title = "Hello World!";
    Ok(view! { template(title: title) })
}

// -----------------------------------------------------------------------------------------------

#[page("/header")]
async fn header_get(cx: &Cx) -> Result<impl View> {
    let n = try_headers(cx)
        .unwrap()
        .get("User-Agent")
        .unwrap()
        .to_str()?;
    let title = format!("Header: {n}");
    Ok(view! { template(title: &title) })
}

// -----------------------------------------------------------------------------------------------

// モジュールのパスパラメータは module_param!() を使用する。
path_param!(name: String else bad_request);

#[page("/path/{name}")]
async fn path_get(cx: &Cx) -> Result<impl View> {
    // ? 演算子を利用する場合は else ... を設定する。
    let n = name(cx)?;
    let title = format!("Path: {n}");
    Ok(view! { template(title: &title) })
}

// -----------------------------------------------------------------------------------------------

#[query_params(error = bad_request)]
struct QueryParam {
    o: Option<u32>,
}

#[page("/query")]
async fn query_get(cx: &Cx) -> Result<impl View> {
    // ? 演算子を利用する場合は error = ... を設定する。
    let query = query_params::<QueryParam>(cx)?;
    let option = query.o.unwrap_or_default();
    let title = format!("Qeury: {option}");
    Ok(view! { template(title: &title) })
}

// -----------------------------------------------------------------------------------------------

#[derive(Serialize, Deserialize)]
struct BodyParam {
    o: Option<u32>,
}

#[page(POST "/body")]
async fn body_get(cx: &Cx, Form(body): Form<BodyParam>) -> Result<impl View> {
    let option = body.o.unwrap_or_default();
    let title = format!("Body: {option}");
    Ok(view! { template(title: &title) })
}
