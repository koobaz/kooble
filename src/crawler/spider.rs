use cliclack::{self, input, intro};
use std::thread;
use std::time::Duration;
use std::{collections::VecDeque, fs};
#[path = "crawler.rs"]
mod crawler;

#[path = "../database/sql.rs"]
mod sql;
pub async fn spider() -> Result<(), Box<dyn std::error::Error>> {
    let mut sites_list_to_visit: VecDeque<String> = VecDeque::new(); //variable holds the value of the site desired to fetch first as a starter page
    let desired_site_to_fetch: String = input("What is the meaning of life?") //this is an input by user to the starter page
        .placeholder("Not sure")
        .validate(|input: &String| {
            if input.is_empty() {
                Err("Value is required!")
            } else {
                Ok(())
            }
        })
        .interact()?;
    sites_list_to_visit.push_back(desired_site_to_fetch);
    thread::sleep(Duration::from_millis(500));
    while let Some(url) = sites_list_to_visit.pop_front() {
        let fetched_site_info = crawler::spider(url).await;
        match fetched_site_info {
            Ok(info) => {
                for site in info.links() {
                    println!("-{}", site);
                    sites_list_to_visit.push_back(site.clone());
                    let database_for_links = String::from("/home/koobaz/code/kooble/src/database/urls.db");
                    let table = String::from("urls");
                    sql::insert_data(database_for_links, table , site.to_owned())?;
                }
                let database_for_content = String::from("/home/koobaz/code/kooble/src/database/site_content.db544");
                let table_for_content = String::from("sites");
                let content = String::from(info.content());
                sql::insert_data(database_for_content, table_for_content, content)?;
            }
            Err(error) => {
                sites_list_to_visit.pop_front();
                fs::write("../error.txt", error.to_string())?;
            }
        }
    }
    Ok(())
}
