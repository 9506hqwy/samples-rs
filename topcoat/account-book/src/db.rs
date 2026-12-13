use crate::model::{Category, Item, Store};
use jiff::{Zoned, civil::Date};
use topcoat::{
    Result,
    context::{Cx, context},
    router::error,
};

// -----------------------------------------------------------------------------------------------

pub async fn get_category_all(cx: &Cx) -> Result<Vec<Category>> {
    let mut db = context::<toasty::Db>(cx).clone();
    let models = _get_category_all(&mut db).await?;

    Ok(models)
}

pub async fn get_category_by_id(cx: &Cx, id: i32) -> Result<Category> {
    let mut db = context::<toasty::Db>(cx).clone();
    let model = _get_category_by_id(&mut db, id).await?;

    Ok(model)
}

pub async fn get_category_by_name(cx: &Cx, name: &str) -> Result<Vec<Category>> {
    let mut db = context::<toasty::Db>(cx).clone();
    let models = _get_category_by_name(&mut db, name).await?;

    Ok(models)
}

pub async fn create_category(cx: &Cx, name: &str, priority: i32) -> Result<Category> {
    let mut db = context::<toasty::Db>(cx).clone();
    let mut tx = db.transaction().await?;

    let models = _get_category_by_name(&mut tx, name).await?;
    if !models.is_empty() {
        let msg = format!("分類が既に存在します: {}", name);
        return Err(error::bad_request(msg).into());
    }

    let miodel = toasty::create!(Category {
        name: name,
        priority: priority,
    })
    .exec(&mut tx)
    .await?;

    tx.commit().await?;

    Ok(miodel)
}

pub async fn update_category(cx: &Cx, src_name: &str, name: &str, priority: i32) -> Result<()> {
    let mut db = context::<toasty::Db>(cx).clone();
    let mut tx = db.transaction().await?;

    let models = _get_category_by_name(&mut tx, src_name).await?;
    let model = get_category_one(&models)?;

    let models = _get_category_by_name(&mut tx, name).await?;
    if (models.len() == 1 && models[0].key() != model.key()) || models.len() > 1 {
        let msg = format!("分類が既に存在します: {} 件", models.len());
        return Err(error::bad_request(msg).into());
    }

    toasty::update!(
        Category::filter_by_id(model.key())
        {
            name: name,
            priority: priority
        }
    )
    .exec(&mut tx)
    .await?;

    tx.commit().await?;

    Ok(())
}

pub async fn delete_category(cx: &Cx, name: &str) -> Result<()> {
    let mut db = context::<toasty::Db>(cx).clone();
    let mut tx = db.transaction().await?;

    let models = _get_category_by_name(&mut tx, name).await?;
    let model = get_category_one(&models)?;

    let items = Item::filter(Item::fields().category_id().eq(model.key()))
        .exec(&mut tx)
        .await?;
    if !items.is_empty() {
        return Err(error::bad_request("使用中のため削除できません。").into());
    }

    Category::delete_by_id(&mut tx, model.key()).await?;

    tx.commit().await?;

    Ok(())
}

pub fn get_category_one(models: &[Category]) -> Result<&Category> {
    if models.is_empty() {
        return Err(error::not_found().into());
    } else if models.len() > 1 {
        let msg = format!("分類が既に存在します: {} 件", models.len());
        return Err(error::internal_server_error(topcoat::Error::msg(msg)).into());
    }

    Ok(&models[0])
}

pub async fn get_category_name(cx: &Cx) -> Result<Vec<(i32, String)>> {
    let names = get_category_all(cx)
        .await?
        .iter()
        .map(|m| (m.key(), m.name().to_string()))
        .collect::<Vec<(i32, String)>>();
    Ok(names)
}

async fn _get_category_all(tx: &mut impl toasty::Executor) -> Result<Vec<Category>> {
    let models = Category::all()
        .order_by(Category::fields().priority().asc())
        .exec(tx)
        .await?;

    Ok(models)
}

async fn _get_category_by_id(tx: &mut impl toasty::Executor, id: i32) -> Result<Category> {
    let model = Category::get_by_id(tx, id).await?;

    Ok(model)
}

async fn _get_category_by_name(
    tx: &mut impl toasty::Executor,
    name: &str,
) -> Result<Vec<Category>> {
    let models = Category::filter(Category::fields().name().eq(name))
        .exec(tx)
        .await?;

    Ok(models)
}

async fn _check_category_exist(tx: &mut impl toasty::Executor, id: i32) -> Result<bool> {
    match Category::get_by_id(tx, id).await {
        Ok(_) => Ok(true),
        Err(e) if e.is_record_not_found() => Ok(false),
        Err(e) => Err(e.into()),
    }
}

// -----------------------------------------------------------------------------------------------

pub async fn get_store_all(cx: &Cx) -> Result<Vec<Store>> {
    let mut db = context::<toasty::Db>(cx).clone();
    let models = _get_store_all(&mut db).await?;

    Ok(models)
}

pub async fn get_store_by_id(cx: &Cx, id: i32) -> Result<Store> {
    let mut db = context::<toasty::Db>(cx).clone();
    let model = _get_store_by_id(&mut db, id).await?;

    Ok(model)
}

pub async fn get_store_by_name(cx: &Cx, name: &str) -> Result<Vec<Store>> {
    let mut db = context::<toasty::Db>(cx).clone();
    let models = _get_store_by_name(&mut db, name).await?;

    Ok(models)
}

pub async fn create_store(cx: &Cx, name: &str, priority: i32) -> Result<Store> {
    let mut db = context::<toasty::Db>(cx).clone();
    let mut tx = db.transaction().await?;

    let models = _get_store_by_name(&mut tx, name).await?;
    if !models.is_empty() {
        let msg = format!("店舗が既に存在します: {}", name);
        return Err(error::bad_request(msg).into());
    }

    let miodel = toasty::create!(Store {
        name: name,
        priority: priority,
    })
    .exec(&mut tx)
    .await?;

    tx.commit().await?;

    Ok(miodel)
}

pub async fn update_store(cx: &Cx, src_name: &str, name: &str, priority: i32) -> Result<()> {
    let mut db = context::<toasty::Db>(cx).clone();
    let mut tx = db.transaction().await?;

    let models = _get_store_by_name(&mut tx, src_name).await?;
    let model = get_store_one(&models)?;

    let models = _get_store_by_name(&mut tx, name).await?;
    if (models.len() == 1 && models[0].key() != model.key()) || models.len() > 1 {
        let msg = format!("店舗が既に存在します: {} 件", models.len());
        return Err(error::bad_request(msg).into());
    }

    toasty::update!(
        Store::filter_by_id(model.key())
        {
            name: name,
            priority: priority
        }
    )
    .exec(&mut tx)
    .await?;

    tx.commit().await?;

    Ok(())
}

pub async fn delete_store(cx: &Cx, name: &str) -> Result<()> {
    let mut db = context::<toasty::Db>(cx).clone();
    let mut tx = db.transaction().await?;

    let models = _get_store_by_name(&mut tx, name).await?;
    let model = get_store_one(&models)?;

    let items = Item::filter(Item::fields().store_id().eq(model.key()))
        .exec(&mut tx)
        .await?;
    if !items.is_empty() {
        return Err(error::bad_request("使用中のため削除できません。").into());
    }

    Store::delete_by_id(&mut tx, model.key()).await?;

    tx.commit().await?;

    Ok(())
}

pub fn get_store_one(models: &[Store]) -> Result<&Store> {
    if models.is_empty() {
        return Err(error::not_found().into());
    } else if models.len() > 1 {
        let msg = format!("分類が既に存在します: {} 件", models.len());
        return Err(error::internal_server_error(topcoat::Error::msg(msg)).into());
    }

    Ok(&models[0])
}

pub async fn get_store_name(cx: &Cx) -> Result<Vec<(i32, String)>> {
    let names = get_store_all(cx)
        .await?
        .iter()
        .map(|m| (m.key(), m.name().to_string()))
        .collect::<Vec<(i32, String)>>();
    Ok(names)
}

async fn _get_store_all(tx: &mut impl toasty::Executor) -> Result<Vec<Store>> {
    let models = Store::all()
        .order_by(Store::fields().priority().asc())
        .exec(tx)
        .await?;

    Ok(models)
}

async fn _get_store_by_id(tx: &mut impl toasty::Executor, id: i32) -> Result<Store> {
    let model = Store::get_by_id(tx, id).await?;

    Ok(model)
}

async fn _get_store_by_name(tx: &mut impl toasty::Executor, name: &str) -> Result<Vec<Store>> {
    let models = Store::filter(Store::fields().name().eq(name))
        .exec(tx)
        .await?;

    Ok(models)
}

async fn _check_store_exist(tx: &mut impl toasty::Executor, id: i32) -> Result<bool> {
    match Store::get_by_id(tx, id).await {
        Ok(_) => Ok(true),
        Err(e) if e.is_record_not_found() => Ok(false),
        Err(e) => Err(e.into()),
    }
}

// -----------------------------------------------------------------------------------------------

pub async fn get_item_all(cx: &Cx) -> Result<Vec<Item>> {
    let mut db = context::<toasty::Db>(cx).clone();
    let models = _get_item_all(&mut db).await?;

    Ok(models)
}

pub async fn get_item_all_by_month(cx: &Cx, year: i16, month: i8) -> Result<Vec<Item>> {
    let mut db = context::<toasty::Db>(cx).clone();
    let models = _get_item_all_by_month(&mut db, year, month).await?;

    Ok(models)
}

pub async fn get_item_by_id(cx: &Cx, id: i32) -> Result<Item> {
    let mut db = context::<toasty::Db>(cx).clone();
    let model = _get_item_by_id(&mut db, id).await?;

    Ok(model)
}

pub async fn create_item(
    cx: &Cx,
    name: &str,
    price: i32,
    category_id: i32,
    store_id: i32,
    description: Option<&str>,
    date: Date,
) -> Result<Item> {
    let today = Zoned::now().date();

    let mut db = context::<toasty::Db>(cx).clone();
    let mut tx = db.transaction().await?;

    if !_check_category_exist(&mut tx, category_id).await? {
        return Err(error::not_found().into());
    }

    if !_check_store_exist(&mut tx, store_id).await? {
        return Err(error::not_found().into());
    }

    let description = description.map(|v| v.to_string());

    let model = toasty::create!(Item {
        name: name,
        price: price,
        category_id: category_id,
        store_id: store_id,
        description: description,
        date: date,
        modified_date: today,
    })
    .exec(&mut tx)
    .await?;

    tx.commit().await?;

    Ok(model)
}

#[allow(clippy::too_many_arguments)]
pub async fn update_item(
    cx: &Cx,
    id: i32,
    name: &str,
    price: i32,
    category_id: i32,
    store_id: i32,
    description: Option<&str>,
    date: Date,
) -> Result<()> {
    let today = Zoned::now().date();

    let mut db = context::<toasty::Db>(cx).clone();
    let mut tx = db.transaction().await?;

    if !_check_category_exist(&mut tx, category_id).await? {
        return Err(error::not_found().into());
    }

    if !_check_store_exist(&mut tx, store_id).await? {
        return Err(error::not_found().into());
    }

    let description = description.map(|v| v.to_string());

    toasty::update!(
        Item::filter_by_id(id)
        {
            name: name,
            price: price,
            category_id: category_id,
            store_id: store_id,
            description: description,
            date: date,
            modified_date: today,
        }
    )
    .exec(&mut tx)
    .await?;

    tx.commit().await?;

    Ok(())
}

pub async fn delete_item(cx: &Cx, id: i32) -> Result<()> {
    let mut db = context::<toasty::Db>(cx).clone();
    let mut tx = db.transaction().await?;

    Item::delete_by_id(&mut tx, id).await?;

    tx.commit().await?;

    Ok(())
}

async fn _get_item_all(tx: &mut impl toasty::Executor) -> Result<Vec<Item>> {
    let models = Item::all()
        .order_by(Item::fields().date().asc())
        .exec(tx)
        .await?;

    Ok(models)
}

async fn _get_item_all_by_month(
    tx: &mut impl toasty::Executor,
    year: i16,
    month: i8,
) -> Result<Vec<Item>> {
    let start = Date::new(year, month, 1)?;
    let end = if month == 12 {
        Date::new(year + 1, 1, 1)
    } else {
        Date::new(year, month + 1, 1)
    }?;

    let models = Item::filter(
        Item::fields()
            .date()
            .ge(start)
            .and(Item::fields().date().lt(end)),
    )
    .order_by(Item::fields().date().asc())
    .exec(tx)
    .await?;

    Ok(models)
}

async fn _get_item_by_id(tx: &mut impl toasty::Executor, id: i32) -> Result<Item> {
    let model = Item::get_by_id(tx, id).await?;

    Ok(model)
}

// -----------------------------------------------------------------------------------------------

pub async fn get_monthly(cx: &Cx) -> Result<Vec<toasty::stmt::Value>> {
    let mut db = context::<toasty::Db>(cx).clone();

    let categories = _get_category_all(&mut db).await?;

    let mut sum_by_category_stmt = vec![];
    // Do not working `toasty::stmt::Type::Date` ?
    let mut column_types = vec![toasty::stmt::Type::Date, toasty::stmt::Type::I64];
    for category in &categories {
        let id = category.key();
        sum_by_category_stmt.push(format!(
            "SUM(CASE WHEN category_id = {id} THEN price ELSE 0 END) AS c{id}"
        ));
        column_types.push(toasty::stmt::Type::I64);
    }

    let mut sum_by_category_stmts = sum_by_category_stmt.join(",");
    if !sum_by_category_stmts.is_empty() {
        sum_by_category_stmts += ",";
    }

    let sql = format!(
        "
        SELECT
            DATE(date, 'start of month') AS month,
            {sum_by_category_stmts}
            SUM(price)
        FROM item
        GROUP BY month
        ORDER BY month
        ;
    "
    );

    let value = toasty::sql::query(sql)
        .column_types(column_types)
        .exec(&mut db)
        .await?;

    Ok(value)
}
