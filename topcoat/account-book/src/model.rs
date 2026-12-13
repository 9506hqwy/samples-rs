use jiff::civil::Date;

#[derive(Debug, toasty::Model)]
#[table = "category"]
pub struct Category {
    #[key]
    #[auto]
    id: i32,
    name: String,
    priority: i32,
}

impl Category {
    pub fn key(&self) -> i32 {
        self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn priority(&self) -> i32 {
        self.priority
    }
}

#[derive(Debug, toasty::Model)]
#[table = "store"]
pub struct Store {
    #[key]
    #[auto]
    id: i32,
    name: String,
    priority: i32,
}

impl Store {
    pub fn key(&self) -> i32 {
        self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn priority(&self) -> i32 {
        self.priority
    }
}

#[derive(Debug, toasty::Model)]
#[table = "item"]
pub struct Item {
    #[key]
    #[auto]
    pub id: i32,
    pub name: String,
    pub price: i32,
    pub category_id: i32,
    pub store_id: i32,
    pub description: Option<String>,
    pub date: Date,
    pub modified_date: Date,
}

impl Item {
    pub fn key(&self) -> i32 {
        self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn price(&self) -> i32 {
        self.price
    }

    pub fn category_id(&self) -> i32 {
        self.category_id
    }

    pub fn store_id(&self) -> i32 {
        self.store_id
    }

    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    pub fn date(&self) -> &Date {
        &self.date
    }

    pub fn modified_date(&self) -> &Date {
        &self.modified_date
    }
}
