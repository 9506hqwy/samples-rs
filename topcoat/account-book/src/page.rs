mod category;
mod record;
mod store;

use crate::component;
use jiff::Zoned;
use topcoat::{
    Result,
    asset::{AssetBundle, RouterBuilderAssetExt},
    context::Cx,
    router::{
        Body, Layer, LayerFuture, Next, Path, Router, RouterBuilderDiscoverExt, Slot, StatusCode,
        error, href, layout, module_router, path_param, response::IntoResponse, route,
    },
    tailwind,
    view::{View, ViewExt, view},
};

path_param!(year: i16 else bad_request);
path_param!(month: i8 else bad_request);

pub fn router(db: toasty::Db) -> Router {
    module_router!()
        .discover()
        .assets(AssetBundle::load().unwrap())
        .layer(ErrorHandling {})
        .with(db)
        .build()
}

#[layout]
async fn layout(cx: &Cx, slot: Slot<'_>) -> Result<impl View> {
    let today = Zoned::now().date();

    Ok(view! {
        <!DOCTYPE html>
        <html>
            <head><link rel="stylesheet" href=(tailwind::stylesheet!())></head>
            <body class="bg-gray-50">
                <header class="bg-blue-500 flex gap-12 items-center text-white p-4">
                    <h1 class="text-xl font-bold">
                        <a href=(href!(root))>"Account Book"</a>
                    </h1>
                    <nav>
                        <menu class="flex gap-4">
                            <li>
                                <a
                                    href=(href!(record::monthly, year: today.year(), month: today.month()))
                                >
                                    "履歴"
                                </a>
                            </li>
                            <li><a href=(href!(store::list))>"店舗"</a></li>
                            <li><a href=(href!(category::list))>"分類"</a></li>
                        </menu>
                    </nav>
                </header>
                <main class="m-2 p-4">(slot)</main>
            </body>
        </html>
    })
}

#[route(GET "/")]
async fn root(cx: &Cx) -> Result<error::SeeOther> {
    Ok(error::see_other(href!(record::summary).resolve(cx)))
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
                    let status_code = if e.is::<error::BadRequestError>() {
                        StatusCode::BAD_REQUEST
                    } else if e.is::<error::NotFoundError>() {
                        StatusCode::NOT_FOUND
                    } else {
                        StatusCode::INTERNAL_SERVER_ERROR
                    };

                    let body = view! {
                        (status_code)
                        layout(
                            slot: Slot::new(
                                view! {
                                    <p>(format!("{e}"))</p>
                                    component::back_button(label: "戻る")
                                },
                            )
                        )
                    };

                    let handle = body.single().await?;
                    handle.into_response(cx)
                }
            }
        })
    }
}
