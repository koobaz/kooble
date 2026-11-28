use scraper::{Html, Selector};
use std::collections::HashSet;
use tokio;
use ureq;
use url::Url;
pub struct Site {
    links: HashSet<String>,
    content: String,
}
impl Site {
    pub fn links(&self) -> &HashSet<String> {
        &self.links
    }
}
impl Site {
    pub fn content(&self) -> &String {
        &self.content
    }
}

pub async fn spider(site_zero: String) -> Result<Site, Box<dyn std::error::Error>> {
    let body: String = ureq::get(site_zero.clone())
        .header("Example-Header", "header value")
        .header("User-Agent", "KoobleBot/0.1")
        .call()?
        .body_mut()
        .read_to_string()?;
    println!("ok: {}", body);

    let document = Html::parse_document(&body);
    let selector = Selector::parse("a[href]").unwrap();
    let mut return_sites: HashSet<String> = HashSet::new();
    let mut base = Url::parse(&site_zero)?;
    base.set_fragment(None);
    for element in document.select(&selector) {
        if let Some(link) = element.value().attr("href") {
            let owned_link = base.join(&link.to_string())?;
            return_sites.insert(owned_link.to_string());
            println!("{}", link);
        }
    }
    let site_info: Site = Site {
        links: return_sites,
        content: document.html(),
    };
    Ok(site_info)
}
