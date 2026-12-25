@extend("root.app")
ul [section: "sidebar"] {
    li { @text("link 1") }
    li { @text("link 2") }
    li { @text("link 3") }
}
h1 [section: "content"] {
    @text("hello world")
}