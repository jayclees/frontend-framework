div {
    h1 [if: false] {
        text: "First title.",
    }
    h1 [elseif: false] {
        text: "Second title.",
    }
    h1 [else] {
        text: "Third title.",
    }
}
