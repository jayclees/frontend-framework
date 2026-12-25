Post {
    h1 [slot: "header"] {
        @text("hello world"),
    }
    div [slot: "content"] [flat] {
        p {@text("this is a paragraph")}
    }
}