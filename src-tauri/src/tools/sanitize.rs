use std::collections::HashSet;

use ammonia::Builder;

/// Sanitizes LLM-generated mockup HTML before it's stored or rendered.
///
/// This is the first of two layers (the other being the sandboxed, scriptless
/// iframe on the frontend) — the stored HTML is already clean, the client
/// sandbox is defense-in-depth rather than the only control. Strips
/// `<script>`, event-handler attributes, and anything that could load
/// external content (`<iframe>`, `<object>`, `<embed>`, `<link>`, `<meta>`,
/// `<base>`), while allowing the structural/style vocabulary a static
/// wireframe actually needs (inline `<style>`, layout tags, form controls
/// for visual presentation only — form submission is still blocked by the
/// iframe sandbox regardless).
pub fn sanitize_mockup_html(html: &str) -> String {
    let mut builder = Builder::default();
    builder
        .add_tags([
            "style", "html", "head", "body", "title", "form", "input", "button", "select",
            "option", "textarea", "label", "nav", "header", "footer", "section", "article",
            "aside", "main", "figure", "figcaption",
        ])
        // ammonia's defaults treat `<style>` as a "clean_content_tag" — its
        // content is stripped rather than kept, which conflicts with also
        // allowing it as a normal tag above and panics at clean()-time.
        .rm_clean_content_tags(["style"])
        .add_generic_attributes(["style", "class", "id"])
        .add_tag_attributes("input", ["type", "placeholder", "value", "disabled", "checked", "name"])
        .add_tag_attributes("button", ["type", "disabled"])
        .add_tag_attributes("select", ["disabled", "name"])
        .add_tag_attributes("option", ["value", "selected"])
        .add_tag_attributes("img", ["src", "alt", "width", "height"])
        .rm_tags(["script", "iframe", "object", "embed", "link", "base", "meta"])
        .url_schemes(HashSet::from(["https", "data"]));

    builder.clean(html).to_string()
}
