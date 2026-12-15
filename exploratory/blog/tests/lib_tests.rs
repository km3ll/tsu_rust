#[cfg(test)]
mod lib_tests {
    use blog::Post;

    #[test]
    fn draft_state_does_not_return_content() {
        let mut post = Post::new();
        post.add_text("I ate a salad for lunch today");
        assert_eq!("", post.content())
    }

    #[test]
    fn pending_review_state_does_not_return_content() {
        let mut post = Post::new();
        post.add_text("I ate a salad for lunch today");
        post.request_review();
        assert_eq!("", post.content())
    }

    #[test]
    fn published_state_returns_content() {
        let mut post = Post::new();
        let text = "I ate a salad for lunch today";

        post.add_text(text);
        post.request_review();
        post.approve();
        assert_eq!(text, post.content())
    }
}
