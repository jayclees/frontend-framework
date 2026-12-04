div [for: post in posts] {
    h1 {
        text: post.title
    }

    span [for: tag in post.tags] {
        text: tag
    }
}