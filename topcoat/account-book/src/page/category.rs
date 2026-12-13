use crate::component;
use crate::db;
use crate::model::Category;
use serde::{Deserialize, Serialize};
use topcoat::{
    Result,
    context::Cx,
    router::{content::Form, error, href, page, path_param, route},
    view::{View, view},
};

path_param!(name: String else bad_request);

#[derive(Serialize, Deserialize)]
struct Request {
    action: String,
    name: String,
    priority: i32,
}

#[page(GET "./items")]
pub async fn list(cx: &Cx) -> Result<impl View> {
    let models = db::get_category_all(cx).await?;

    Ok(view! {
        <nav>
            <menu class="p-2">
                component::link_button(
                    href: href!(show_empty).resolve(cx),
                    label: "新規登録"
                )
            </menu>
        </nav>
        <section>
            <h2 class="text-lg font-bold m-4">"分類一覧"</h2>
            <table class="w-full">
                <thead>
                    <tr class="text-left">
                        <th class="pl-2">"名前"</th>
                        <th class="pl-2">"優先度"</th>
                        <th></th>
                    </tr>
                </thead>
                <tbody>
                    for model in models {
                        <tr class="border-t border-solid border-gray-300">
                            <td class="pl-2">
                                <a href=(href!(get, name: model.name().to_string()))>
                                    (model.name())
                                </a>
                            </td>
                            <td class="pl-2">(model.priority())</td>
                            <td class="pl-2">
                                <a href=(href!(get, name: model.name().to_string()))>
                                    "表示"
                                </a>
                            </td>
                        </tr>
                    }
                </tbody>
            </table>
        </section>
    })
}

#[page(GET "./new")]
async fn show_empty(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <h2 class="text-lg font-bold m-4">"新規登録"</h2>
        <form action=(href!(create)) method="POST">
            <fieldset class="space-x-4 space-y-4">
                component::name_input()
                component::priority_input()
                component::submit_button(label: "登録")
                component::submit_button(label: "連続登録")
            </fieldset>
        </form>
    })
}

#[page(GET "./show/{name}")]
async fn show_item(cx: &Cx) -> Result<impl View> {
    let models = get_category_by_context(cx).await?;
    let model = db::get_category_one(&models)?;

    let name = model.name().to_string();
    let priority = model.priority();

    Ok(view! {
        <h2 class="text-lg font-bold m-4">"編集"</h2>
        <form action=(href!(update, name: name.clone())) method="POST">
            <fieldset class="space-y-4">
                component::name_input(value: &name)
                component::priority_input(value: priority)
                component::submit_button(label: "更新")
            </fieldset>
        </form>
    })
}

#[page(GET "./items/{name}")]
async fn get(cx: &Cx) -> Result<impl View> {
    let models = get_category_by_context(cx).await?;
    let model = db::get_category_one(&models)?;

    let name = model.name().to_string();
    let priority = model.priority();

    Ok(view! {
        <nav>
            <menu class="p-2 space-x-2">
                component::link_button(
                    href: href!(show_item, name: name.clone()).resolve(cx),
                    label: "更新"
                )
                component::link_button(
                    href: href!(confirm_delete, name: name.clone()).resolve(cx),
                    label: "削除"
                )
            </menu>
        </nav>
        <section>
            <h2 class="text-lg font-bold m-4">"分類詳細"</h2>
            <table class="w-full">
                <thead>
                    <tr class="text-left">
                        <th class="pl-2">"項目"</th>
                        <th class="pl-2">"値"</th>
                        <th></th>
                    </tr>
                </thead>
                <tbody>
                    component::name_row(value: name)
                    component::priority_row(value: priority)
                </tbody>
            </table>
        </section>
    })
}

#[page(GET "./items/{name}/confirm")]
async fn confirm_delete(cx: &Cx) -> Result<impl View> {
    let models = get_category_by_context(cx).await?;
    let model = db::get_category_one(&models)?;

    let name = model.name().to_string();
    let priority = model.priority();

    Ok(view! {
        <h2 class="text-lg font-bold m-4">"削除確認"</h2>
        <p class="m-4">"以下の分類を削除しますか？"</p>
        <table class="w-full">
            <thead>
                <tr class="text-left">
                    <th class="pl-2">"項目"</th>
                    <th class="pl-2">"値"</th>
                    <th></th>
                </tr>
            </thead>
            <tbody>
                component::name_row(value: name.clone())
                component::priority_row(value: priority)
            </tbody>
        </table>
        <form action=(href!(delete, name: name)) method="POST">
            component::submit_button(label: "削除")
        </form>
    })
}

#[route(POST "./items")]
async fn create(cx: &Cx, Form(body): Form<Request>) -> Result<error::SeeOther> {
    let _ = db::create_category(cx, &body.name, body.priority).await?;

    if body.action == "連続登録" {
        Ok(error::see_other(href!(show_empty).resolve(cx)))
    } else {
        Ok(error::see_other(href!(list).resolve(cx)))
    }
}

#[route(POST "./items/{name}/replace")]
async fn update(cx: &Cx, Form(body): Form<Request>) -> Result<error::SeeOther> {
    let name = name(cx)?;
    db::update_category(cx, name, &body.name, body.priority).await?;

    Ok(error::see_other(href!(get, name: body.name).resolve(cx)))
}

#[route(POST "./items/{name}/delete")]
async fn delete(cx: &Cx) -> Result<error::SeeOther> {
    let name = name(cx)?;
    db::delete_category(cx, name).await?;

    Ok(error::see_other(href!(list).resolve(cx)))
}

async fn get_category_by_context(cx: &Cx) -> Result<Vec<Category>> {
    let name = name(cx)?;

    db::get_category_by_name(cx, name).await
}
