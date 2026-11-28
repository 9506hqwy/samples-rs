use topcoat::{
    Result,
    context::Cx,
    router::{
        RouterBuilderDiscoverExt, StatusCode,
        content::Html,
        header::{HeaderMap, HeaderName, HeaderValue},
        module_router, page,
        response::try_response_headers,
        route,
    },
    view::{View, view},
};

#[tokio::main]
async fn main() {
    topcoat::start(module_router!().discover().build())
        .await
        .unwrap();
}

// -----------------------------------------------------------------------------------------------

#[route(GET "/status")]
async fn status_get(cx: &Cx) -> Result<(StatusCode, &'static str)> {
    Ok((StatusCode::CREATED, ""))
}

#[page("/status-view")]
async fn status_get_view(cx: &Cx) -> Result<impl View> {
    Ok(view! { (StatusCode::CREATED) })
}

// -----------------------------------------------------------------------------------------------

#[route(GET "/header")]
async fn header_get(cx: &Cx) -> Result<(HeaderMap, &'static str)> {
    let mut header = HeaderMap::new();
    header.append(
        HeaderName::from_static("x-value1"),
        HeaderValue::from_static("hello"),
    );

    try_response_headers(cx).unwrap().append(
        HeaderName::from_static("x-value2"),
        HeaderValue::from_static("world"),
    );

    Ok((header, ""))
}

#[page("/header-view")]
async fn header_get_view(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        ((HeaderName::from_static("x-value1"), HeaderValue::from_static("hello")))
        ((HeaderName::from_static("x-value2"), HeaderValue::from_static("world")))
    })
}

// -----------------------------------------------------------------------------------------------

#[route(GET "/body")]
async fn body_get(cx: &Cx) -> Result<Html<&'static str>> {
    Ok(Html::from("<html></html>"))
}

#[page("/body-view")]
async fn body_get_view(cx: &Cx) -> Result<impl View> {
    Ok(view! { <html></html> })
}

// -----------------------------------------------------------------------------------------------
