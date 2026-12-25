App {
    div [slot: "head"] [flat] {
        title { @text("Hello world.") }
    }
    div [slot: "body"] [flat] {
        p { @text("hello") }
    }
}
