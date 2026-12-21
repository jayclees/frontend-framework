use crate::config::Config;

pub(super) fn app(config: &mut Config) {
    config.register_component_internal(
        "App",
        r#"@props(["title", "description", "framework_src"])
@raw("<!doctype html>")
html {
    lang: __config.lang,
    head {
        title { @text(title) }
        @slot("head")
    }
    body {
        @slot("body")

        script { src: framework_src, type: "module" }
    }
}"#,
    );
}
