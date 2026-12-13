mod component;
mod db;
mod model;
mod page;

use std::env;
use std::path::Path;
use topcoat::{Result, router::Methods};

#[tokio::main]
async fn main() {
    let database = database_location_from_env().unwrap();

    let file = get_databaese_path(&database);
    let is_db_exist = file.map(|f| f.exists()).unwrap_or(false);

    let db = toasty::Db::builder()
        .models(toasty::models!(crate::*))
        .connect(&database)
        .await
        .unwrap();

    if database == "sqlite::memory:" || !is_db_exist {
        db.push_schema().await.unwrap();
    }

    let router = page::router(db.clone());
    for route in router.routes() {
        match route.methods() {
            Methods::Any => {
                let path = route.path().as_str();
                println!("route: ANY \"{path}\"");
            }
            Methods::Only(methods) => {
                for method in methods {
                    let path = route.path().as_str();
                    println!("route: {method} \"{path}\"");
                }
            }
        }
    }

    topcoat::start(router).await.unwrap();
}

fn get_databaese_path(url: &str) -> Option<&Path> {
    if url.starts_with("sqlite:") {
        Some(Path::new(url.trim_start_matches("sqlite:")))
    } else {
        None
    }
}

fn database_location_from_env() -> Result<String, std::io::Error> {
    const SQLITE3_URL_ENV: &str = "SQLITE3_URL";
    const DEFAULT_URL: &str = "sqlite::memory:";

    match env::var(SQLITE3_URL_ENV) {
        Ok(value) => Ok(value),
        Err(env::VarError::NotPresent) => Ok(DEFAULT_URL.to_owned()),
        Err(error) => Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!("{SQLITE3_URL_ENV} must be valid Unicode: {error}"),
        )),
    }
}
