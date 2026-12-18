//! The library's page, at `/admin/`: the Library and Songs tabs, in the admin page's window.
//!
//! **One client of the routes, and nothing more**, as the app's admin page is: the document and
//! its script (`static/library.js`) read the summary and the packages and change them through the
//! routes in `docs/architecture/library.md`. Its words are a catalog of this crate's, in the
//! language the browser asks for, put in the page as JSON for the script, which says none of its
//! own. The network reaches the page without the code, and the page asks for the code when a
//! route answers that one is needed.

use axum::Router;
use axum::http::{HeaderMap, header};
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum::routing::get;
use pm_api::ApiState;
use sm_locale::{Catalog, Catalogs, Locale};

/// The page's document, with `{{lang}}` and `{{words}}` to fill.
const PAGE_HTML: &str = include_str!("../static/library.html");
/// The page's script.
const PAGE_JS: &str = include_str!("../static/library.js");
/// The page's own stylesheet, over the app's admin page's window (`pm_api::page::PAGE_CSS`).
const PAGE_CSS: &str = include_str!("../static/library.css");

/// The page's words, compiled in.
static CATALOGS: Catalogs = Catalogs::new(
    "pm-library",
    &[
        (Locale::English, include_str!("../i18n/en.ftl")),
        (
            Locale::BrazilianPortuguese,
            include_str!("../i18n/pt-BR.ftl"),
        ),
    ],
);

/// The page's messages for one locale.
#[must_use]
pub fn messages(locale: Locale) -> &'static Catalog {
    CATALOGS.get(locale)
}

/// The page's paths, in place of the app's admin page: `/` and `/admin` lead to `/admin/`, and its
/// files are under `/static/`, which the app's guard lets the network reach.
pub fn routes() -> Router<ApiState> {
    Router::new()
        .route("/", get(|| async { Redirect::to(pm_api::page::PAGE_PATH) }))
        .route(
            "/admin",
            get(|| async { Redirect::to(pm_api::page::PAGE_PATH) }),
        )
        .route(pm_api::page::PAGE_PATH, get(page))
        .route(
            "/static/admin.css",
            get(|| embedded("text/css; charset=utf-8", pm_api::page::PAGE_CSS)),
        )
        .route(
            "/static/ui.js",
            get(|| embedded("text/javascript; charset=utf-8", sm_web_static::UI_JS)),
        )
        .route(
            "/static/library.css",
            get(|| embedded("text/css; charset=utf-8", PAGE_CSS)),
        )
        .route(
            "/static/library.js",
            get(|| embedded("text/javascript; charset=utf-8", PAGE_JS)),
        )
}

/// A file compiled in, checked again by the browser before each use.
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

/// `GET /admin/`: the page, in the browser's language.
async fn page(headers: HeaderMap) -> Response {
    let locale = headers
        .get(header::ACCEPT_LANGUAGE)
        .and_then(|v| v.to_str().ok())
        .map_or(Locale::English, browser_locale);
    ([(header::CACHE_CONTROL, "no-cache")], Html(render(locale))).into_response()
}

/// The first language of an `Accept-Language` the page speaks; English otherwise.
fn browser_locale(accept: &str) -> Locale {
    accept
        .split(',')
        .filter_map(|tag| Locale::parse(tag.split(';').next().unwrap_or_default().trim()))
        .next()
        .unwrap_or(Locale::English)
}

/// The page's document in `locale`.
#[must_use]
pub fn render(locale: Locale) -> String {
    PAGE_HTML
        .replace("{{lang}}", locale.tag())
        .replace("{{title}}", &messages(locale).msg("page-title"))
        .replace("{{words}}", &words_json(locale))
}

/// Every word of the page in `locale`, as JSON safe inside a `<script>` element.
fn words_json(locale: Locale) -> String {
    let catalog = messages(locale);
    let words: serde_json::Map<String, serde_json::Value> = catalog
        .keys()
        .iter()
        .map(|key| (key.clone(), catalog.msg(key).into_owned().into()))
        .collect();
    serde_json::to_string(&words)
        .unwrap_or_else(|_| String::from("{}"))
        .replace('<', "\\u003c")
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    /// Every key the page asks for: each `t("key")` in its script, each `data-t="key"` in its
    /// document, the title, and one for each refusal's code, which the script says by its code.
    fn asked() -> BTreeSet<String> {
        let mut keys = BTreeSet::from(["page-title".to_owned()]);
        for (source, opening) in [
            (PAGE_JS, "t(\""),
            (PAGE_JS, "say(\""),
            (PAGE_HTML, "data-t=\""),
            (PAGE_HTML, "data-t-placeholder=\""),
        ] {
            for (at, _) in source.match_indices(opening) {
                let before = source[..at].chars().next_back();
                if before.is_some_and(|c| c.is_alphanumeric() || "_$.".contains(c)) {
                    continue;
                }
                let rest = &source[at + opening.len()..];
                if let Some(end) = rest.find('"') {
                    keys.insert(rest[..end].to_owned());
                }
            }
        }
        for code in pm_api::ApiError::CODES {
            keys.insert(format!("error-{}", code.replace('_', "-")));
        }
        keys
    }

    #[test]
    fn every_catalog_holds_exactly_the_english_keys() {
        if let Err(fault) = sm_locale::check_catalogs(messages) {
            panic!("{fault}");
        }
    }

    #[test]
    fn every_key_the_page_says_is_in_the_catalog_and_none_is_unused() {
        let english = messages(Locale::English);
        let asked = asked();
        assert!(
            asked.len() > 20,
            "only {} keys found: {asked:?}",
            asked.len()
        );
        for key in &asked {
            assert!(
                english.keys().contains(key),
                "`{key}` is said but not in en.ftl"
            );
        }
        for key in english.keys() {
            assert!(
                asked.contains(key),
                "`{key}` is in the catalog and nothing asks for it"
            );
        }
    }

    #[test]
    fn the_page_speaks_the_browsers_language_and_holds_its_words() {
        assert_eq!(
            browser_locale("pt-BR,pt;q=0.9,en;q=0.8"),
            Locale::BrazilianPortuguese
        );
        assert_eq!(browser_locale("fr-FR,fr;q=0.9"), Locale::English);
        let page = render(Locale::BrazilianPortuguese);
        assert!(page.contains("<html lang=\"pt-BR\">"));
        assert!(!page.contains("{{"), "every placeholder filled");
        assert!(!words_json(Locale::English).contains('<'));
    }
}
