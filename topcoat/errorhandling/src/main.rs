use topcoat::{
    Result,
    context::Cx,
    router::{
        Body, Layer, LayerFuture, Next, Path, RouterBuilderDiscoverExt, StatusCode, error,
        module_router, page, response::IntoResponse,
    },
    view::{View, ViewExt, component, view},
};

#[tokio::main]
async fn main() {
    topcoat::start(module_router!().discover().layer(ErrorHandling {}).build())
        .await
        .unwrap();
}

#[component]
async fn template(cx: &Cx, title: &str) -> Result<impl View> {
    Ok(view! {
        <!DOCTYPE html>
        <html>
            <head><title>(title)</title></head>
            <body><h1>(title)</h1></body>
        </html>
    })
}

#[page("/ok")]
async fn home(cx: &Cx) -> Result<impl View> {
    let title = "ok";
    Ok(view! { template(title: title) })
}

struct ErrorHandling;

impl Layer for ErrorHandling {
    fn path(&self) -> Option<&Path> {
        None
    }

    fn handle<'a>(&'a self, cx: &'a Cx, body: Body, next: Next<'a>) -> LayerFuture<'a> {
        Box::pin(async move {
            match next.run(cx, body).await {
                Ok(response) => Ok(response),
                Err(e) => {
                    if e.is::<error::NotFoundError>() {
                        let title = "Not Found";
                        let body = view! {
                            (StatusCode::NOT_FOUND)
                            template(title: title)
                        };

                        let handle = body.single().await?;
                        handle.into_response(cx)
                    } else {
                        Err(e)
                    }
                }
            }
        })
    }
}
