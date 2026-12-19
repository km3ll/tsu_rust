// use blog::Post;
use blog::lib_v2::*;

fn main() {
    println!("Rust Post");

    let mut post: DraftPost = Post::new();
    println!(" > main: {post:?}");

    post.add_text("Hello, motto");
    println!(" > main: {post:?}");

    let post: PendingReviewPost = post.request_review();
    println!(" > main: {post:?}");

    let post: Post = post.approve();
    println!(" > main: {post:?}");

    let content = post.content();
    println!(" > main: content: {content}");
}

/*
fn main_v1() {
    let mut post = Post::new();

    println!("Post");

    post.add_text("I ate a salad for lunch today");
    println!(" > main: content: {}", post.content());

    post.request_review();
    println!(" > main: content: {}", post.content());

    post.approve();
    println!(" > main: content: {}", post.content());
}
 */
