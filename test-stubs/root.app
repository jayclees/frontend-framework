html {
    lang: "en",
    head {
        title { @text("Extends test") }
    }
    body {
        nav { /*@yield("sidebar")*/ }
        //@yield("content")
        main {
            Post {
                h1 [slot: "header"] {
                    @text("Article title...")
                }
                p [slot: "content"] {
                    @text("Content here...")
                }
            }
        }
    }
}
