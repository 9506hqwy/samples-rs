use jiff::civil::Date;
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};

#[component]
pub async fn hidden_id_input(cx: &Cx, #[default] value: i32) -> Result<impl View> {
    Ok(view! { <div><input type="hidden" id="id" name="id" value=(value) /></div> })
}

#[component]
pub async fn name_input(cx: &Cx, #[default] value: &str) -> Result<impl View> {
    Ok(view! {
        <div>
            <label for="name" class="block text-sm">"名前"</label>
            <input
                type="text"
                id="name"
                name="name"
                required="1"
                class="w-full border border-solid rounded-md p-1"
                value=(value)
            />
        </div>
    })
}

#[component]
pub async fn priority_input(cx: &Cx, #[default] value: i32) -> Result<impl View> {
    Ok(view! {
        <div>
            <label for="priority" class="block text-sm">"優先度"</label>
            <input
                type="number"
                id="priority"
                name="priority"
                required="1"
                class="w-full border border-solid rounded-md p-1"
                value=(value)
            />
        </div>
    })
}

#[component]
pub async fn price_input(cx: &Cx, #[default] value: i32) -> Result<impl View> {
    Ok(view! {
        <div>
            <label for="price" class="block text-sm">"価格"</label>
            <input
                type="number"
                id="price"
                name="price"
                required="1"
                class="w-full border border-solid rounded-md p-1"
                value=(value)
            />
        </div>
    })
}

#[component]
pub async fn category_input(
    cx: &Cx,
    #[default] value: i32,
    list: &Vec<(i32, String)>,
) -> Result<impl View> {
    Ok(view! {
        <div>
            <label for="category_id" class="block text-sm">"分類"</label>
            <select
                id="category_id"
                name="category_id"
                required="1"
                class="border border-solid rounded-md p-1"
            >
                for (key, name) in list {
                    <option value=(key) selected=(*key == value)>(name)</option>
                }
            </select>
        </div>
    })
}

#[component]
pub async fn store_input(
    cx: &Cx,
    #[default] value: i32,
    list: &Vec<(i32, String)>,
) -> Result<impl View> {
    Ok(view! {
        <div>
            <label for="store_id" class="block text-sm">"店舗"</label>
            <select
                id="store_id"
                name="store_id"
                required="1"
                class="border border-solid rounded-md p-1"
            >
                for (key, name) in list {
                    <option value=(key) selected=(*key == value)>(name)</option>
                }
            </select>
        </div>
    })
}

#[component]
pub async fn description_input(cx: &Cx, #[default] value: &str) -> Result<impl View> {
    Ok(view! {
        <div>
            <label for="description" class="block text-sm">"説明"</label>
            <textarea
                id="description"
                name="description"
                class="w-full border border-solid rounded-md p-1"
            >
                (value)
            </textarea>
        </div>
    })
}

#[component]
pub async fn date_input(cx: &Cx, value: &Date) -> Result<impl View> {
    Ok(view! {
        <div>
            <label for="date" class="block text-sm">"日付"</label>
            <input
                type="date"
                id="date"
                name="date"
                required="1"
                class="border border-solid rounded-md p-1"
                value=(value.to_string())
            />
        </div>
    })
}

#[component]
pub async fn back_button(cx: &Cx, label: &str) -> Result<impl View> {
    Ok(view! {
        <button
            type="button"
            class="bg-white border border-solid rounded-md p-1"
            onclick="history.back()"
        >
            (label)
        </button>
    })
}

#[component]
pub async fn submit_button(cx: &Cx, label: &str, #[default] action: &str) -> Result<impl View> {
    let v = if action.is_empty() { label } else { action };

    Ok(view! {
        <button
            type="submit"
            name="action"
            value=(v)
            class="bg-white border border-solid rounded-md p-1"
        >
            (label)
        </button>
    })
}

#[component]
pub async fn link_button(cx: &Cx, href: String, label: &str) -> Result<impl View> {
    Ok(view! {
        <a href=(href) class="bg-white border border-solid rounded-md p-1">(label)</a>
    })
}

#[component]
pub async fn name_row(cx: &Cx, value: String) -> Result<impl View> {
    Ok(view! {
        <tr class="border-t border-solid border-gray-300">
            <td>"名前"</td>
            <td>(value)</td>
        </tr>
    })
}

#[component]
pub async fn priority_row(cx: &Cx, value: i32) -> Result<impl View> {
    Ok(view! {
        <tr class="border-t border-solid border-gray-300">
            <td>"優先度"</td>
            <td>(value)</td>
        </tr>
    })
}

#[component]
pub async fn price_row(cx: &Cx, value: i32) -> Result<impl View> {
    Ok(view! {
        <tr class="border-t border-solid border-gray-300">
            <td>"価格"</td>
            <td>(value)</td>
        </tr>
    })
}

#[component]
pub async fn category_row(cx: &Cx, value: &str) -> Result<impl View> {
    Ok(view! {
        <tr class="border-t border-solid border-gray-300">
            <td>"分類"</td>
            <td>(value)</td>
        </tr>
    })
}

#[component]
pub async fn store_row(cx: &Cx, value: &str) -> Result<impl View> {
    Ok(view! {
        <tr class="border-t border-solid border-gray-300">
            <td>"店舗"</td>
            <td>(value)</td>
        </tr>
    })
}

#[component]
pub async fn description_row(cx: &Cx, value: &str) -> Result<impl View> {
    Ok(view! {
        <tr class="border-t border-solid border-gray-300">
            <td>"説明"</td>
            <td>(value)</td>
        </tr>
    })
}

#[component]
pub async fn date_row(cx: &Cx, value: &Date) -> Result<impl View> {
    Ok(view! {
        <tr class="border-t border-solid border-gray-300">
            <td>"日付"</td>
            <td>(value.strftime("%Y/%m/%d").to_string())</td>
        </tr>
    })
}
