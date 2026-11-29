use serde::{Deserialize, Serialize};
use topcoat::{
    Result,
    context::{Cx, context},
    router::{
        RouterBuilderDiscoverExt,
        content::Form,
        error::{SeeOther, see_other},
        href, module_router, page, route,
    },
    view::{View, view},
};

#[tokio::main]
async fn main() {
    let db = toasty::Db::builder()
        .models(toasty::models!(crate::*))
        .connect("sqlite::memory:")
        .await
        .unwrap();

    db.push_schema().await.unwrap();

    topcoat::start(module_router!().discover().with(db).build())
        .await
        .unwrap();
}

#[derive(Debug, toasty::Model)]
struct Record {
    #[key]
    #[auto]
    id: u64,

    value: String,
}

#[page]
async fn home(cx: &Cx) -> Result<impl View> {
    let mut db = context::<toasty::Db>(cx).clone();

    let record = Record::all().first().exec(&mut db).await?;
    let title = record.map(|r| r.value).unwrap_or_default();

    Ok(view! {
        <!DOCTYPE html>
        <html>
            <head><title>(&title)</title></head>
            <body><h1>(&title)</h1></body>
        </html>
    })
}

#[derive(Serialize, Deserialize)]
struct RequestModel {
    value: String,
}

#[route(POST)]
async fn set_title(cx: &Cx, Form(body): Form<RequestModel>) -> Result<SeeOther> {
    let mut db = context::<toasty::Db>(cx).clone();

    toasty::create!(Record { value: body.value })
        .exec(&mut db)
        .await?;

    Ok(see_other(href!(home).resolve(cx)))
}
