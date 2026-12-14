//! The admin page: the app's page for a phone's, a tablet's or a computer's browser, at `/admin/`,
//! in the spirit of KaraokeMachine's owner's page at the same path.
//!
//! **One client of the API, and nothing more**: the page is a single document and its script
//! (`static/admin.js`), which draws the song list, the bottom bar and the panels from what the
//! routes under `/api/v1` answer and the live channel tells, and changes nothing but through them.
//! No route here does anything; they serve the page's files and its words, which is where an API
//! makes no sense (`docs/decisions/interface.md`, the admin page's entry).
//!
//! **In the app's language**: its words are a catalog of this crate's ([`crate::words`]), read for
//! the language the app speaks ([`crate::dto::AppDto::locale`]) and put in the page as JSON for the
//! script, which says none of its own. When the app's language changes, the live channel says so
//! and the page loads again in it.
//!
//! **The network sees the page without the code**: it holds no state, and asks for the code
//! itself when the API answers that one is needed ([`crate::server::guard`] lets these paths
//! through).

use axum::Router;
use axum::extract::State;
use axum::http::header;
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum::routing::get;
use sm_locale::Locale;

use crate::server::ApiState;
use crate::words;

/// The page's document, with `{{lang}}`, `{{title}}` and `{{words}}` to fill.
const PAGE_HTML: &str = include_str!("../static/admin.html");
/// The page's script.
const PAGE_JS: &str = include_str!("../static/admin.js");
/// The page's own stylesheet, over `sm-web-static`'s.
const PAGE_CSS: &str = include_str!("../static/admin.css");

/// Where the page is.
pub const PAGE_PATH: &str = "/admin/";

/// Where its files are.
pub const STATIC_PATH: &str = "/static/";

/// The page's paths: `/` and `/admin` lead to [`PAGE_PATH`], and its files are under
/// [`STATIC_PATH`].
pub fn routes() -> Router<ApiState> {
    Router::new()
        .route("/", get(|| async { Redirect::to(PAGE_PATH) }))
        .route("/admin", get(|| async { Redirect::to(PAGE_PATH) }))
        .route(PAGE_PATH, get(page))
        .route(
            "/static/style.css",
            get(|| embedded("text/css; charset=utf-8", sm_web_static::STYLE_CSS)),
        )
        .route(
            "/static/ui.js",
            get(|| embedded("text/javascript; charset=utf-8", sm_web_static::UI_JS)),
        )
        .route(
            "/static/admin.css",
            get(|| embedded("text/css; charset=utf-8", PAGE_CSS)),
        )
        .route(
            "/static/admin.js",
            get(|| embedded("text/javascript; charset=utf-8", PAGE_JS)),
        )
}

/// Whether `path` is one of the page's, which the network reaches without the code.
#[must_use]
pub fn is_page_path(path: &str) -> bool {
    matches!(path, "/" | "/admin" | PAGE_PATH) || path.starts_with(STATIC_PATH)
}

/// A file compiled in, kept by the browser no longer than it takes to check it again: a new
/// build of the app serves new files at the same paths.
async fn embedded(kind: &'static str, body: &'static str) -> Response {
    (
        [
            (header::CONTENT_TYPE, kind),
            (header::CACHE_CONTROL, "no-cache"),
        ],
        body,
    )
        .into_response()
}

/// `GET /admin/`: the page, in the app's language.
async fn page(State(state): State<ApiState>) -> Response {
    let app = state.live().state().app;
    let locale = Locale::parse(&app.locale).unwrap_or(Locale::English);
    let name = if app.name.is_empty() {
        "PianoMachine".to_owned()
    } else {
        app.name
    };
    let html = render(locale, &name);
    ([(header::CACHE_CONTROL, "no-cache")], Html(html)).into_response()
}

/// The page's document in `locale`, titled `name`.
#[must_use]
pub fn render(locale: Locale, name: &str) -> String {
    PAGE_HTML
        .replace("{{lang}}", locale.tag())
        .replace("{{title}}", &escape(name))
        .replace("{{words}}", &words_json(locale))
}

/// Every word of the page in `locale`, as a JSON object of key and sentence, safe inside a
/// `<script>` element: no `<` in it can close the element.
fn words_json(locale: Locale) -> String {
    let catalog = words::messages(locale);
    let words: serde_json::Map<String, serde_json::Value> = catalog
        .keys()
        .iter()
        .map(|key| (key.clone(), catalog.msg(key).into_owned().into()))
        .collect();
    serde_json::to_string(&words)
        .unwrap_or_else(|_| String::from("{}"))
        .replace('<', "\\u003c")
}

/// `text` safe in an HTML element or attribute.
fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_page_is_in_the_language_asked_with_its_words_inside() {
        let page = render(Locale::BrazilianPortuguese, "PianoMachine");
        assert!(page.contains("<html lang=\"pt-BR\">"));
        assert!(page.contains("<title>PianoMachine</title>"));
        assert!(!page.contains("{{"), "every placeholder filled");
        let start = page.find("id=\"words\"").expect("the words");
        let json = &page[page[start..].find('>').expect("tag") + start + 1..];
        let json = &json[..json.find("</script>").expect("its end")];
        let words: serde_json::Map<String, serde_json::Value> =
            serde_json::from_str(json).expect("json");
        assert_eq!(words["views-apply"], "Restaurar");
    }

    #[test]
    fn nothing_in_the_words_can_end_their_script() {
        assert!(!words_json(Locale::English).contains('<'));
        assert_eq!(escape("<a & \"b\">"), "&lt;a &amp; &quot;b&quot;&gt;");
    }

    /// A kind the page does not listen for leaves a gap in the versions, and every gap has it ask
    /// for the whole state and draw every panel anew, closing an open list as it plays.
    #[test]
    fn the_page_listens_for_every_kind_the_channel_sends() {
        let start = PAGE_JS.find("const kinds = [").expect("the page's kinds");
        let listened = &PAGE_JS[start..];
        let listened = &listened[..listened.find(']').expect("their end")];
        let sent = include_str!("live.rs")
            .split("self.send(&mut inner, \"")
            .skip(1)
            .map(|rest| &rest[..rest.find('"').expect("the kind's end")])
            .collect::<Vec<_>>();
        assert!(sent.len() >= 9, "the channel's kinds: {sent:?}");
        for kind in sent {
            assert!(
                listened.contains(&format!("\"{kind}\"")),
                "the page misses `{kind}`"
            );
        }
    }

    #[test]
    fn only_the_page_and_its_files_are_its_paths() {
        for path in ["/", "/admin", "/admin/", "/static/admin.js"] {
            assert!(is_page_path(path), "{path}");
        }
        for path in ["/api/v1/state", "/admin/x", "/staticx"] {
            assert!(!is_page_path(path), "{path}");
        }
    }
}
