use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use topcoat::{
    Result,
    context::Cx,
    openapi::{Document, OpenApi, Operation},
    router::{
        RouterBuilderDiscoverExt, StatusCode, content::Json, error::bad_request, module_router,
        route, router,
    },
};

#[tokio::main]
async fn main() {
    topcoat::start(module_router!().discover().build())
        .await
        .unwrap();
}

#[derive(Deserialize, JsonSchema)]
struct RequestModel {
    id: u32,
    value: String,
}

#[derive(Serialize, JsonSchema)]
struct ResponseModel {
    id: u32,
    value: String,
}

#[route(
    POST "/api/v1/method",
    with(Operation::new()
        .summary("Create a value")
        .request::<Json<RequestModel>>()
        .response_with::<Json<ResponseModel>>(StatusCode::CREATED, "The new value.")
        .response(StatusCode::BAD_REQUEST, "value is empty"))
)]
async fn method(
    cx: &Cx,
    Json(req): Json<RequestModel>,
) -> Result<(StatusCode, Json<ResponseModel>)> {
    if req.value.is_empty() {
        return Err(bad_request("value is empty").into());
    }

    let res = ResponseModel {
        id: req.id,
        value: req.value,
    };
    Ok((StatusCode::CREATED, Json(res)))
}

#[route(GET "/openapi.json")]
async fn spec(cx: &Cx) -> Result<Document> {
    Ok(OpenApi::new("Sample API", "0.1.0")
        .description("Sample OpenAPI Schema")
        .server("http://127.0.0.1")
        .generate(&router(cx)))
}
