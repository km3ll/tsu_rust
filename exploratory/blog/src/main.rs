use blog::Post;

fn main() {
    let mut post = Post::new();

    println!("Post");

    post.add_text("I ate a salad for lunch today");
    println!(" > main: content: {}", post.content());

    post.request_review();
    println!(" > main: content: {}", post.content());

    post.approve();
    println!(" > main: content: {}", post.content());

}
