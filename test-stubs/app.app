@html("<!doctype html>")
html {
    lang: "en",
    head {
        @slot("head")
    }
    body {
        @slot("body")
    }
}
