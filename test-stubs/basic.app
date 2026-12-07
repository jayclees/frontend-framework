main [extends: "root.app"] {
    div [section: "sidebar"] {
        ul {
            li { text: "link 1"}
            li { text: "link 2"}
        }
    }
    div [section: "content"] {
        p {
            text: "Welcome to this website."
        }
    }
}
