use serde::{Deserialize, Serialize};
use topcoat::{
    Result,
    context::Cx,
    router::{Router, RouterBuilderDiscoverExt, content::Json, route},
};

#[tokio::main]
async fn main() {
    let router = Router::builder().discover().build();
    topcoat::start(router).await.unwrap();
}

#[derive(Serialize, Deserialize)]
struct Greeting {
    title: String,
}

#[route(GET "/")]
async fn get_home(cx: &Cx) -> Result<Json<Greeting>> {
    let greeting = Greeting {
        title: "Hello World!".into(),
    };

    Ok(Json(greeting))
}

#[route(POST "/")]
async fn post_home(cx: &Cx, Json(body): Json<Greeting>) -> Result<Json<Greeting>> {
    Ok(Json(body))
}
