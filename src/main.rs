#[path = "parser/parser.rs"]
mod formatter;
#[path = "crawler/spider.rs"]
mod spider;
use rusqlite::ffi::Error;
use tokio;

#[tokio::main]

async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let string = String::from(
        r#"
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <title>Kooble Crawler Test</title>
</head>
<body>

    <h1>Welcome to the Kooble Test Page</h1>

    <h2>About Programming</h2>

    <p>
        Rust is a systems programming language focused on
        performance, reliability, and memory safety.
    </p>

    <p>
        Python is a popular programming language used for
        automation, artificial intelligence, and web development.
    </p>

    <p>
        JavaScript powers interactive websites and modern
        web applications.
    </p>

    <h2>About Technology</h2>

    <p>
        Artificial intelligence is transforming the world
        by enabling computers to perform increasingly complex tasks.
    </p>

    <p>
        <strong>Machine learning</strong> allows computers to
        learn patterns from data without explicitly programming
        every possible scenario.
    </p>

    <p>
        The internet connects billions of devices around
        the world.
    </p>

    <h2>About Kooble</h2>

    <p>
        Kooble is a web crawler built using Rust.
    </p>

    <p>
        Its purpose is to crawl websites, extract useful
        information, and store the collected data in a database.
    </p>

    <p>
        <strong>Kooble</strong> aims to become a powerful
        information gathering tool.
    </p>

    <h2>Some Lists</h2>

    <ul>
        <li>Rust</li>
        <li>Python</li>
        <li>JavaScript</li>
    </ul>

    <p>
        This is the final paragraph of the test page!
    </p>

</body>
</html>
"#,
    );
    let vec_of_text = formatter::get_text(string)?;
    for text in vec_of_text {
        println!("{}", text);
    }
    Ok(())
}
