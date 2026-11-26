use scraper::{Html, Selector};
pub fn get_text(html: String) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let mut vec_of_found_text: Vec<String> = Vec::new();
    let document = Html::parse_document(&html);
    let selector_for_parag = Selector::parse("p")?;
    let selector_for_titles = Selector::parse("h1, h2, h3, h4, h5, h6")?;
    let paragraphs = document.select(&selector_for_parag);
    for text in paragraphs {
        let text = text.text().collect::<String>();
        vec_of_found_text.push(text.trim().to_owned());
    }
    let titles = document.select(&selector_for_titles);
    for title in titles {
        let title = title.text().collect::<String>();
        vec_of_found_text.push(title.trim().to_owned());
    }

    Ok(vec_of_found_text)
}
