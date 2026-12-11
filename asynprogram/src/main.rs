use trpl::Html;

async fn fetch(url: &str) -> Option<String> {
    let response = trpl::get(url).await;
    let response_text = response.text().await;

    Html::parse(&response_text)
        .select_first("title")
        .map(|title| title.inner_html())
}

fn main() {
    trpl::run(async {
        let args: Vec<String> = std::env::args().collect();

        let url = &args[1];

        match fetch(url).await {
            Some(title) => println!("The title for {url} was {title}"),
            None => println!("{url} had no title"),
        }
    });
}
