#![allow(unused)]

use trpl::{Either, Html};

async fn page_title_v1(url: &str) -> Option<String> {
    println!(" > async fn: get_url()");
    let response = trpl::get(url).await;

    println!(" > async fn: get_response()");
    let response_text = response.text().await;

    // chained example
    // let response_text = trpl::get(url).await.text().await;

    println!(" > async fn: get_title()");
    Html::parse(&response_text)
        .select_first("title")
        .map(|title| title.inner_html())
}

fn page_title_v2(url: &str) -> impl Future<Output = Option<String>> {
    println!(" > sync fn: get_title_v2()");
    async move {
        let text = trpl::get(url).await.text().await;
        Html::parse(&text)
            .select_first("title")
            .map(|title| title.inner_html())
    }
}

async fn page_title_v3(url: &str) -> (&str, Option<String>) {
    println!(" > async fn: get_response()");
    let response_text = trpl::get(url).await.text().await;

    println!(" > async fn: get_title()");
    let title = Html::parse(&response_text)
        .select_first("title")
        .map(|title| title.inner_html());

    (url, title)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    println!(" > main: args: {args:?}");

    trpl::block_on(async {
        let title_fut_1 = page_title_v3(&args[1]);
        let title_fut_2 = page_title_v3(&args[2]);

        let (url, maybe_title) = match trpl::select(title_fut_1, title_fut_2).await {
            Either::Left(left) => left,
            Either::Right(right) => right,
        };

        println!(" > main: url '{url}' returned first");

        match maybe_title {
            Some(title) => println!(" > main: its page title was: '{title}'."),
            None => println!(" > main: it had no title."),
        }
    });
}

/*
fn main_v1() {
    let args: Vec<String> = std::env::args().collect();
    println!(" > main: args: {args:?}");

    trpl::block_on(async {
        let url = &args[1];
        println!(" > main: url> {url}");

        match page_title_v1(url).await {
            Some(title) => println!(" > main: url '{url}' had title: {title}."),
            None => println!(" > main: url '{url}' had no title.")
        }
    })
}
 */

/*
This implementation does not set up a runtime.

async fn main() {
    let args: Vec<String> = std::env::args().collect();
    println!(" > main: args: {args:?}");

    let url = &args[1];
    println!(" > main: url> {url}");

    match page_title_v1(url).await {
        Some(title) => println!(" > main: url '{url}' had title: {title}."),
        None => println!(" > main: url '{url}' had no title.")
    }
}
*/
