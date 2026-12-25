div {
    @text(counter),
    br {}
    button {
        class: "test-class",
        id: "myid",
        @text("increment")
    }
}
/*
'''js
$host.addEventListener('click', () => {
    console.log('clicked')
    $set('counter', $get('counter') + 1)
})
*/