# The website

One hand-written page per language: `index.html`, `pt-BR/index.html` and one `style.css`. GitHub
Actions publishes them to **<https://rrgmc.github.io/pianomachine/>**
([`pages.yml`](../.github/workflows/pages.yml)). It is KaraokeMachine's `site/`, without its manual.

**Opening a page from this folder shows broken pictures.** They are the README's, in
[`docs/images/`](../docs/images), drawn by `task screenshots`; a second tracked copy would be a second
thing to keep right. `task site` (`tools/dist/site.sh`) assembles the pages, the pictures and the
icons into `dist/site` and checks them, and it is what CI runs, so it previews exactly what gets
published.

```sh
task site          # stage into dist/site and check it
task site -- --open  # ...and open it in a browser
```

## Contents

| | |
|---|---|
| `index.html` | the page in English, served at the root. No script, and every link out absolute, to GitHub |
| `pt-BR/index.html` | the same page in Brazilian Portuguese, at `/pt-BR/`, reaching the stylesheet and the pictures as `../` |
| `style.css` | the pages' only stylesheet. No webfont, no CDN, no external request of any kind |

The script stages the rest: `images/` from `docs/images/`, `favicon.png` and `icon.png` from
[`icon/`](../icon) (`pianomachine-256.png` and `pianomachine-1024.png`), and a `.nojekyll`.

A language is a folder named for its tag, holding one whole page. Adding one is that page and one
entry in `PAGES` and in `LANGS` at the top of `tools/dist/site.sh`. The script refuses a page folder
it was not told about, since a page nothing stages reaches no reader.

## Invariants

- **The palette is the app's.** The custom properties at the top of `style.css` are
  `sm_ui::Theme::DARK` (what `pm-display`'s `ui.rs` passes every widget), the icon's plate, and the
  note colors of `pm-display`'s `color.rs`, each named beside its value. Amber is the accent, the
  part you play; teal is the phone's, blue the Package Builder's.
- **Each language is a whole page, and the two say the same things.** The prose is written in its
  own language rather than rendered word for word, but the structure is not free to differ.
  `tools/dist/site.sh` refuses two pages that disagree about their sections, their pictures or
  where they send a reader, a page that does not declare its own `lang`, one that does not name every
  language in a `<link rel="alternate">`, and one with no link a reader can click to the other. It
  cannot see a paragraph that fell behind in words: read both pages.
- **The links out stay English**, because the repository and the documents behind them are. A
  translated page says so beside a link to the guide.
- **The guide stays on GitHub.** The site links [`docs/GUIDE.md`](../docs/GUIDE.md) and carries no
  copy of it, so there is one guide to keep current.
- **Every path is relative.** The site is served one segment down, at `/pianomachine/`, so a path
  starting with `/` would 404 there and nowhere else; the script refuses one. The Open Graph URLs are
  the one exception, since a card scraper reads them with no page around them.
- **Nothing is fetched from another server**: no font, no CDN, no analytics. The script refuses it.
  The one exception, named in the script by its whole address, is the Claude AI Directory badge in
  the footer; see [the decision](../docs/decisions/repository.md#the-website-is-a-page-per-language-that-sends-readers-to-the-release-and-the-guide).
- **It links one download of the app, and that is the release page.** A file's name carries the
  version, so a link to one stops resolving at the next release. The table says what each platform
  gets and links none of them. The sample music packs are linked by the page that lists them,
  never by file, and nothing says that their site is affiliated with PianoMachine.

See [the decision](../docs/decisions/repository.md#the-website-is-a-page-per-language-that-sends-readers-to-the-release-and-the-guide).
