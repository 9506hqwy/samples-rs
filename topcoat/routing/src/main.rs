#[tokio::main]
async fn main() {
    let router = root::router();
    for route in router.routes() {
        let path = route.path().as_str();
        println!("route: \"{path}\"")
    }
    topcoat::start(router).await.unwrap();
}

mod root {
    // discover で自動収集させるため読み込む。
    #[allow(clippy::single_component_path_imports)]
    #[allow(unused_imports)]
    use topcoat_routing;

    use topcoat::{
        Result,
        context::Cx,
        router::{Router, RouterBuilderDiscoverExt, module_router, page},
        view::{View, view},
    };

    // GET /
    #[page]
    async fn root(cx: &Cx) -> Result<impl View> {
        let title = "Root";
        Ok(view! { topcoat_routing::template(title: title) })
    }

    // GET /home
    #[page("/home")]
    async fn home(cx: &Cx) -> Result<impl View> {
        let title = "Home";
        Ok(view! { topcoat_routing::template(title: title) })
    }

    pub fn router() -> Router {
        // #[page], #[route(GET)], #[layer], #[layout] を自動収集する。
        // 子モジュールも自動的に収集する。greeting_root は収集されない。
        module_router!()
            // #[page(...)], #[route(...)], #[layer(...)], #[layout(...)] を自動収集する。
            // すべてのモジュールから自動的に収集する。
            // bye, greeting が収集される。
            .discover()
            // #[page(...)], #[route(...)], #[layer(...)], #[layout(...)] を明示的に追加する。
            // discover() で自動収集され 2 重登録になるためコメントアウトする。
            //.page(topcoat_routing::bye::bye_root)
            .build()
    }

    pub mod hello {
        use super::*;

        // GET /hello
        #[page]
        async fn root(cx: &Cx) -> Result<impl View> {
            let title = "Hello Root";
            Ok(view! { topcoat_routing::template(title: title) })
        }

        pub mod world {
            use super::*;

            // GET /hello/world
            #[page]
            async fn root(cx: &Cx) -> Result<impl View> {
                let title = "World Root";
                Ok(view! { topcoat_routing::template(title: title) })
            }

            // GET /hello/world/home
            #[page("./home")]
            async fn root_home(cx: &Cx) -> Result<impl View> {
                let title = "World Home";
                Ok(view! { topcoat_routing::template(title: title) })
            }
        }
    }
}
