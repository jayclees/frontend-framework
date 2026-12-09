html {
    lang: "en",
    head {
        title { text: "Extends test" }
    }
    body {
        nav { /*@yield("sidebar")*/ }
        //@yield("content")
        main {
            Post {}
        }
    }
}
