export default {
    handlers: {
        $go_to($event, path) {
            $event.preventDefault()
            window.history.go(path)
        },
    },
}
