html {

    head {
        title { text: "Extends test" }
    }
    body {
        nav { @yield("sidebar") }
        @yield("content")
        div {}
    }
}
