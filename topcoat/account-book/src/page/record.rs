use crate::component;
use crate::db;
use crate::model::Item;
use jiff::{Span, Zoned, civil::Date};
use serde::{Deserialize, Serialize};
use topcoat::{
    Result,
    context::Cx,
    router::{content::Form, error, href, page, path_param, route},
    view::{self, View, view},
};

path_param!(id: i32 else bad_request);
path_param!(year: i16 else bad_request);
path_param!(month: i8 else bad_request);

#[derive(Serialize, Deserialize)]
struct Request {
    action: String,
    id: i32,
    name: String,
    price: i32,
    category_id: i32,
    store_id: i32,
    description: Option<String>,
    date: Date,
}

#[page(GET "./items")]
pub async fn list(cx: &Cx) -> Result<impl View> {
    let models = db::get_item_all(cx).await?;

    Ok(view! { list_view(models: &models) })
}

#[page(GET "./new")]
pub async fn show_empty(cx: &Cx) -> Result<impl View> {
    let today = Zoned::now().date();

    let categories = db::get_category_name(cx).await?;
    let stores = db::get_store_name(cx).await?;

    Ok(view! {
        <h2 class="text-lg font-bold m-4">"新規登録"</h2>
        <form action=(href!(create)) method="POST">
            <fieldset class="space-x-4 space-y-4">
                component::hidden_id_input()
                component::name_input()
                component::price_input()
                component::category_input(list: &categories)
                component::store_input(list: &stores)
                component::description_input()
                component::date_input(value: &today)
                component::submit_button(label: "登録")
                component::submit_button(label: "連続登録")
            </fieldset>
        </form>
    })
}

#[page(GET "./show/{id}")]
async fn show_item(cx: &Cx) -> Result<impl View> {
    let model = get_item_by_context(cx).await?;

    let categories = db::get_category_name(cx).await?;
    let stores = db::get_store_name(cx).await?;

    let name = model.name().to_string();
    let price = model.price();
    let category_id = model.category_id();
    let store_id = model.store_id();
    let description = model.description().unwrap_or_default().to_string();
    let date = *model.date();

    Ok(view! {
        <h2 class="text-lg font-bold m-4">"編集"</h2>
        <form action=(href!(update, id: model.id)) method="POST">
            <fieldset class="space-y-4">
                component::hidden_id_input(value: model.id)
                component::name_input(value: &name)
                component::price_input(value: price)
                component::category_input(value: category_id, list: &categories)
                component::store_input(value: store_id, list: &stores)
                component::description_input(value: &description)
                component::date_input(value: &date)
                component::submit_button(label: "更新")
            </fieldset>
        </form>
    })
}

#[page(GET "./items/{id}")]
pub async fn get(cx: &Cx) -> Result<impl View> {
    let model = get_item_by_context(cx).await?;

    let name = model.name().to_string();
    let price = model.price();
    let category_id = model.category_id();
    let store_id = model.store_id();
    let description = model.description().unwrap_or_default().to_string();
    let date = *model.date();

    let category = db::get_category_by_id(cx, category_id)
        .await?
        .name()
        .to_string();
    let store = db::get_store_by_id(cx, store_id).await?.name().to_string();

    Ok(view! {
        <nav>
            <menu class="p-2 space-x-2">
                component::link_button(
                    href: href!(show_item, id: model.id).resolve(cx),
                    label: "更新"
                )
                component::link_button(
                    href: href!(confirm_delete, id: model.id).resolve(cx),
                    label: "削除"
                )
            </menu>
        </nav>
        <section>
            <h2 class="text-lg font-bold m-4">"履歴詳細"</h2>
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
                    component::price_row(value: price)
                    component::category_row(value: &category)
                    component::store_row(value: &store)
                    component::description_row(value: &description)
                    component::date_row(value: &date)
                </tbody>
            </table>
        </section>
    })
}

#[page(GET "./items/{id}/confirm")]
async fn confirm_delete(cx: &Cx) -> Result<impl View> {
    let model = get_item_by_context(cx).await?;

    let name = model.name().to_string();
    let price = model.price();
    let category_id = model.category_id();
    let store_id = model.store_id();
    let description = model.description().unwrap_or_default().to_string();
    let date = *model.date();

    let category = db::get_category_by_id(cx, category_id)
        .await?
        .name()
        .to_string();
    let store = db::get_store_by_id(cx, store_id).await?.name().to_string();

    Ok(view! {
        <h2 class="text-lg font-bold m-4">"削除確認"</h2>
        <p class="m-4">"以下の履歴を削除しますか？"</p>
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
                component::price_row(value: price)
                component::category_row(value: &category)
                component::store_row(value: &store)
                component::description_row(value: &description)
                component::date_row(value: &date)
            </tbody>
        </table>
        <form action=(href!(delete, id: model.id)) method="POST">
            component::submit_button(label: "削除")
        </form>
    })
}

#[route(POST "./items")]
async fn create(cx: &Cx, Form(body): Form<Request>) -> Result<error::SeeOther> {
    let _today = Zoned::now().date();

    db::create_item(
        cx,
        &body.name,
        body.price,
        body.category_id,
        body.store_id,
        body.description.as_deref(),
        body.date,
    )
    .await?;

    if body.action == "連続登録" {
        Ok(error::see_other(href!(show_empty).resolve(cx)))
    } else {
        Ok(error::see_other(href!(list).resolve(cx)))
    }
}

#[route(POST "./items/{id}/replace")]
async fn update(cx: &Cx, Form(body): Form<Request>) -> Result<error::SeeOther> {
    let id = *id(cx)?;
    db::update_item(
        cx,
        id,
        &body.name,
        body.price,
        body.category_id,
        body.store_id,
        body.description.as_deref(),
        body.date,
    )
    .await?;

    Ok(error::see_other(href!(get, id: id).resolve(cx)))
}

#[route(POST "./items/{id}/delete")]
async fn delete(cx: &Cx) -> Result<error::SeeOther> {
    let id = *id(cx)?;
    db::delete_item(cx, id).await?;

    Ok(error::see_other(href!(list).resolve(cx)))
}

#[page(GET "./monthly")]
pub async fn summary(cx: &Cx) -> Result<impl View> {
    let categories = db::get_category_all(cx).await?;
    let rows = db::get_monthly(cx).await?;

    Ok(view! {
        <table class="w-full">
            <thead>
                <tr class="text-left">
                    <th>"年月"</th>
                    for h in categories {
                        <th>(h.name())</th>
                    }
                    <th>"合計"</th>
                </tr>
            </thead>
            <tbody>
                for row in rows {
                    let record = match row {
                        toasty::stmt::Value::Record(r) => r,
                        _ => unreachable!(),
                    };

                    <tr class="border-t border-solid border-gray-300">
                        for field in record.fields {
                            match field {
                                // Date 型は返却されない(toasty v0.11)。
                                toasty::stmt::Value::String(v) => {
                                    let date = get_date_from(v)?;
                                    let year = date.year();
                                    let month = date.month();
                                    <td>
                                        <a href=(href!(monthly, year: year, month: month))>
                                            (date.strftime("%Y/%m").to_string())
                                        </a>
                                    </td>
                                }
                                toasty::stmt::Value::I64(v) => <td>(v)</td>,
                                _ => <td></td>,
                            }
                        }
                    </tr>
                }
            </tbody>
        </table>
    })
}

#[page(GET "./monthly/{year}/{month}")]
pub async fn monthly(cx: &Cx) -> Result<impl View> {
    let year = *year(cx)?;
    let month = *month(cx)?;

    let models = db::get_item_all_by_month(cx, year, month).await?;

    Ok(view! { list_view(models: &models, year: year, month: month) })
}

#[view::component]
pub async fn list_view(
    cx: &Cx,
    models: &[Item],
    #[default] year: i16,
    #[default] month: i8,
) -> Result<impl View> {
    let categories = db::get_category_name(cx).await?;
    let stores = db::get_store_name(cx).await?;

    Ok(view! {
        <nav>
            <menu class="space-x-2 p-2">
                component::link_button(
                    href: href!(show_empty).resolve(cx),
                    label: "新規登録"
                )

                if year != 0 && month != 0 {
                    let currrent = Date::new(year, month, 1)?;
                    let previous = currrent - Span::new().months(1);
                    let next = currrent + Span::new().months(1);

                    component::link_button(
                        href: href!(monthly, year: previous.year(), month: previous.month()).resolve(
                            cx,
                        ),
                        label: "先月"
                    )
                    component::link_button(
                        href: href!(monthly, year: next.year(), month: next.month()).resolve(
                            cx,
                        ),
                        label: "翌月"
                    )
                }
            </menu>
        </nav>
        <section>
            <h2 class="text-lg font-bold m-4">"履歴一覧"</h2>
            <table class="w-full">
                <thead>
                    <tr class="text-left">
                        <th class="pl-2">"名前"</th>
                        <th class="pl-2">"価格"</th>
                        <th class="pl-2">"分類"</th>
                        <th class="pl-2">"店舗"</th>
                        <th class="pl-2">"日付"</th>
                        <th></th>
                    </tr>
                </thead>
                <tbody>
                    for model in models {
                        let category = categories
                            .iter()
                            .find(|(i, _)| *i == model.category_id())
                            .map(|(_, v)| v.clone())
                            .unwrap_or_default();

                        let store = stores
                            .iter()
                            .find(|(i, _)| *i == model.store_id())
                            .map(|(_, v)| v.clone())
                            .unwrap_or_default();

                        <tr class="border-t border-solid border-gray-300">
                            <td class="pl-2">
                                <a href=(href!(get, id: model.id))>(model.name())</a>
                            </td>
                            <td class="pl-2">(model.price())</td>
                            <td class="pl-2">(category)</td>
                            <td class="pl-2">(store)</td>
                            <td class="pl-2">
                                (model.date().strftime("%Y/%m/%d").to_string())
                            </td>
                            <td class="pl-2">
                                <a href=(href!(get, id: model.id))>"表示"</a>
                            </td>
                        </tr>
                    }
                </tbody>
            </table>
        </section>
    })
}

async fn get_item_by_context(cx: &Cx) -> Result<Item> {
    let id = *id(cx)?;

    db::get_item_by_id(cx, id).await
}

fn get_date_from(value: String) -> Result<Date> {
    let date = Date::strptime("%Y-%m-%d", value)?;
    Ok(date)
}
