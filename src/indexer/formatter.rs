
use scraper::{Html, Selector};
use serde_json::Value::String;
pub fn get_text(html: std::string::String) -> Result<(), Box<dyn std::error::Error>> {
    let document = Html::parse_document(&html);
    let selector = Selector::parse("p")?;
    let hello = document.select(&selector);
    for element in hello {
        println!("{}", element.text().collect::<std::string::String>());
    }
    
    Ok(())
}