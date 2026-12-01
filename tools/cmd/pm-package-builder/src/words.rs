//! The tests that hold the catalog to the pages, as KaraokeMachine's `words` module does: every key
//! the markup or the code says is in the English catalog, which `pm-curation`'s own test holds every
//! other catalog to. The catalog itself is `pm_curation::words`.

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::path::Path;

    use pm_locale::Locale;

    /// Every quoted string in `source` that follows one of `openers`, up to its closing quote.
    fn quoted_after(source: &str, openers: &[&str]) -> BTreeSet<String> {
        let mut keys = BTreeSet::new();
        for opener in openers {
            for (at, _) in source.match_indices(opener) {
                let rest = &source[at + opener.len()..];
                if let Some(end) = rest.find('"') {
                    keys.insert(rest[..end].to_owned());
                }
            }
        }
        keys
    }

    fn files(dir: &Path, extension: &str) -> Vec<String> {
        std::fs::read_dir(dir)
            .unwrap()
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|e| e == extension))
            .map(|p| std::fs::read_to_string(p).unwrap())
            .collect()
    }

    #[test]
    fn every_key_in_the_markup_and_the_code_is_in_the_catalog() {
        let english = pm_curation::words::messages(Locale::English);
        let here = Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut keys = BTreeSet::new();
        for template in files(&here.join("templates"), "html") {
            // `{{ "nav-songs"|t }}`: the key is the quoted string just before `|t`.
            for (at, _) in template.match_indices("\"|t") {
                if let Some(start) = template[..at].rfind('"') {
                    keys.insert(template[start + 1..at].to_owned());
                }
            }
            keys.extend(quoted_after(&template, &["counted(\"", "said_named(\""]));
        }
        let openers = ["Said::new(\"", "say(\"", "count(\"", "counted(\""];
        for source in files(&here.join("src"), "rs") {
            keys.extend(quoted_after(&source, &openers));
        }
        let curation = here.join("../../../crates/song/pm-curation/src");
        for source in files(&curation, "rs")
            .into_iter()
            .chain(files(&curation.join("db"), "rs"))
        {
            keys.extend(quoted_after(&source, &openers));
        }
        for (_, key) in pm_curation::scan::STEPS {
            keys.insert((*key).to_owned());
        }
        for status in ["unreadable", "not_midi", "no_notes", "other"] {
            keys.insert(pm_curation::scan::failure_reason(status).to_owned());
        }
        let missing: Vec<&String> = keys
            .iter()
            .filter(|k| !k.is_empty() && !k.contains(' ') && !english.keys().contains(*k))
            .collect();
        assert!(
            missing.is_empty(),
            "keys said but not in en.ftl: {missing:?}"
        );
    }
}
