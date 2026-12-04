use cliclack::{self, input, intro};
use std::thread;
use std::time::Duration;
use std::{collections::VecDeque, fs};
use serde_json;
#[path = "crawler.rs"]
mod crawler;

pub async fn spider() -> Result<(), Box<dyn std::error::Error>> {
    //queue that is like to do list for the crawler for sites to crawl
    let mut sites_list_to_visit: VecDeque<String> = VecDeque::new(); 

    //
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

    //add the inputted site to the queue
    sites_list_to_visit.push_back(desired_site_to_fetch);
    
    //rate limiter so i don't just spam sites and they block me
    thread::sleep(Duration::from_millis(500));

    //while the queue isn't empty and when you iterate pop
    while let Some(url) = sites_list_to_visit.pop_front() {
        //use the crawler thingie to fetch the site content and urls in it
        let fetched_site_info = crawler::spider(&url).await;

        //print each link in the fetched site and add it to the queue
        match fetched_site_info {
            // if it goes OK do this 
            Ok(info) => {
                let the_current_json_urls = fs::read_to_string("~/code/kooble/src/database/urls.jsonl")?;
                for site in info.links() {
                    println!("-{}", site);
                    sites_list_to_visit.push_back(site.clone());
                }
            }

            //if an error appears do this
            Err(error) => {
                fs::write("../error.txt", error.to_string())?;
            }
        }
    }
    Ok(())
}
