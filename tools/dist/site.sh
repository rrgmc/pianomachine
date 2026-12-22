#!/usr/bin/env bash
#
# Assembles the website into one folder, ready to publish, and checks it.
#
#   bash tools/dist/site.sh                 # stage into dist/site
#   bash tools/dist/site.sh --open          # ...and open it in a browser
#
# Published to https://rrgmc.github.io/pianomachine/ by .github/workflows/pages.yml, which runs
# exactly this script and uploads what it produces, so what a preview shows is what is published.
# KaraokeMachine's `tools/dist/site.sh`, without its manual: PianoMachine's guide stays markdown on
# GitHub (see `site/README.md`).
#
# ** One page per language, and one of everything else. ** English is served at the root and every
# other language one segment down under its own tag, so `site/pt-BR/index.html` reaches the shared
# stylesheet and pictures as `../style.css` and `../images/`. The pages are checked against each
# other: the same sections, the same pictures and the same links out, which is the drift a grep can
# see. Prose is not checked; a page that fell behind in words is found by reading it.
#
# ** The screenshots are staged, never committed twice. ** They are the README's, in `docs/images/`,
# drawn by `task screenshots`. A second copy under `site/` would go stale the first time they are
# redrawn. The cost is that opening a page straight from the checkout shows broken pictures, and
# this script is the preview.
#
# ** Nothing here needs a Rust toolchain **: a checkout and a browser are the whole dependency list,
# so `dist_platform` is not used for opening the page.
#
# ** The output is `dist/site/`**, not `dist/<app>/<platform>/`: a web page has no platform. It is
# still under `dist/`, gitignored.

set -euo pipefail

cd "$(dirname "$0")/../.."

. tools/dist/common.sh
DIST_SCRIPT=site

OUT=dist/site
OPEN=0

# The page, once per language, and the tag each one declares. A path here is relative to `site/` and
# to the staged folder alike. English is first: it is the source language and what `x-default` names.
PAGES=(index.html pt-BR/index.html)
LANGS=(en pt-BR)

# The icons the pages may name, staged under these names from `icon/` (which `task icon` draws).
ICONS=("icon/pianomachine-256.png favicon.png" "icon/pianomachine-1024.png icon.png")

# -- arguments -------------------------------------------------------------------------------------

while [ $# -gt 0 ]; do
  case "$1" in
    --open)    OPEN=1 ;;
    -h|--help) awk 'NR == 1 { next } /^#/ { sub(/^# ?/, ""); print; next } { exit }' "$0"; exit 0 ;;
    *)         echo "$DIST_SCRIPT: unknown argument: $1" >&2; exit 2 ;;
  esac
  shift
done

# -- what has to be here ---------------------------------------------------------------------------

for f in "${PAGES[@]/#/site/}" site/style.css; do
  [ -f "$f" ] || { echo "$DIST_SCRIPT: missing $f" >&2; exit 1; }
done
for pair in "${ICONS[@]}"; do
  src="${pair% *}"
  [ -f "$src" ] || { echo "$DIST_SCRIPT: missing $src (task icon draws it)" >&2; exit 1; }
done

# The one mistake this arrangement exists to prevent: a screenshot committed beside a page, at the
# root or one language down, where copying the pictures in looks like the obvious fix.
while IFS= read -r d; do
  [ -n "$d" ] || continue
  echo "$DIST_SCRIPT: $d exists, and the screenshots are staged rather than committed." >&2
  echo "  They live in docs/images/ because the README shows them too. Remove $d." >&2
  exit 1
done < <(find site -type d -name images)

# A page folder nothing here stages is a language that publishes nowhere, and no other check sees it.
while IFS= read -r d; do
  [ -n "$d" ] || continue
  case " ${PAGES[*]} " in *" $d/index.html "*) continue ;; esac
  echo "$DIST_SCRIPT: site/$d holds a page nothing here stages." >&2
  echo "  Name it in PAGES and LANGS at the top of this script, or it reaches no reader." >&2
  exit 1
done < <(find site -mindepth 1 -maxdepth 1 -type d | sed 's|^site/||' | LC_ALL=C sort)

SHOTS=$(find docs/images -maxdepth 1 \( -name '*.png' -o -name '*.webp' \) | wc -l | tr -d ' ')
if [ "$SHOTS" -eq 0 ]; then
  echo "$DIST_SCRIPT: no screenshots in docs/images -- run task screenshots" >&2
  exit 1
fi

# -- stage -----------------------------------------------------------------------------------------

dist_step "staging the site into $OUT"
rm -rf "$OUT"
mkdir -p "$OUT/images"

for page in "${PAGES[@]}"; do
  mkdir -p "$OUT/$(dirname "$page")"
  cp "site/$page" "$OUT/$page"
  dist_detail "page      site/$page"
done
cp site/style.css "$OUT/"

# `site/README.md` is for somebody reading the repository, not for the web.
find docs/images -maxdepth 1 \( -name '*.png' -o -name '*.webp' \) -exec cp {} "$OUT/images/" \;
dist_detail "images    $SHOTS from docs/images"

for pair in "${ICONS[@]}"; do
  cp "${pair% *}" "$OUT/${pair#* }"
  dist_detail "icon      ${pair#* } from ${pair% *}"
done

# Free, and it removes the surprise of Jekyll eating files that begin with an underscore should the
# repository ever be switched to "deploy from a branch".
: > "$OUT/.nojekyll"

# -- two things that fail only after publishing ------------------------------------------------------

SOURCES=("${PAGES[@]/#/site/}" site/style.css)

# ** An absolute path 404s here and nowhere else. ** The site is a *project* page, one path segment
# down at /pianomachine/, so `/images/x.png` would resolve to the organization's root. Every path in
# the pages is relative instead, which is why nothing here needs a base URL.
if grep -Eqn '(src|href)="/' "${SOURCES[@]}"; then
  echo "$DIST_SCRIPT: an absolute path -- this is served under /pianomachine/, so it would 404:" >&2
  grep -En '(src|href)="/' "${SOURCES[@]}" >&2
  exit 1
fi

# ** No external request, ever. ** No web font, no CDN, no analytics: the app downloads nothing
# behind anyone's back, and neither does the page that describes it. Ordinary `<a href="https://…">`
# links are navigation and are left alone; this looks for what the browser *fetches*.
FETCH='src="https?:|<link[^>]+href="https?:|url\(\s*["'"'"']?https?:'

# ** One exception, by its whole address **: the badge of the app's listing on Claude AI Directory,
# which accepts a listing only when the page loads the image from there. See
# `docs/decisions/repository.md`. Only this `src` is taken out before the search, so anything else on
# its line is still refused.
BADGE='src="https://www.claudeai.directory/badge/pianomachine"'
FETCHED=0
for f in "${SOURCES[@]}"; do
  if hits=$(sed "s|$BADGE||g" "$f" | grep -En "$FETCH"); then
    [ "$FETCHED" -eq 0 ] && echo "$DIST_SCRIPT: the page would fetch something from another server:" >&2
    echo "$hits" | sed "s|^|$f:|" >&2
    FETCHED=1
  fi
done
[ "$FETCHED" -eq 0 ] || exit 1

# -- every link has to land ------------------------------------------------------------------------

# Each reference is resolved against its own page's folder, so `../style.css` from a language one
# segment down lands on the one staged stylesheet, and a path above the artifact root fails here
# rather than in production.
dist_step "checking relative links"
MISSING=0

check_links() {
  local page="$1" ref path base target
  base="$(dirname "$OUT/$page")"
  while IFS= read -r ref; do
    [ -n "$ref" ] || continue
    case "$ref" in
      http:*|https:*|//*|"#"*|mailto:*|data:*) continue ;;
    esac
    path="${ref%%#*}"; path="${path%%\?*}"
    [ -n "$path" ] || continue
    # A static host serves a folder's `index.html`, so that is what a reference ending in `/` has to
    # reach; an empty folder would otherwise pass.
    target="$base/$path"
    [ -d "$target" ] && target="${target%/}/index.html"
    if [ ! -e "$target" ]; then
      echo "$DIST_SCRIPT: $page asks for '$path', which is not in $OUT" >&2
      MISSING=$((MISSING + 1))
    fi
  done < <(grep -o -E '(src|href)="[^"]*"' "$OUT/$page" | sed -E 's/^[a-z]+="//; s/"$//' | sort -u)
}

for page in "${PAGES[@]}"; do
  check_links "$page"
done

if [ "$MISSING" -gt 0 ]; then
  echo "$DIST_SCRIPT: $MISSING broken relative link(s); the page would publish with holes in it" >&2
  exit 1
fi

# -- the pages have to say the same thing ------------------------------------------------------------

dist_step "checking the pages against each other"

# `../images/x.png` and `images/x.png` name one staged file, so the step up comes off first.
page_set() {
  case "$2" in
    id)    grep -o -E 'id="[^"]*"' "$OUT/$1" ;;
    image) grep -o -E 'src="[^"]*"' "$OUT/$1" | sed -E 's|"\.\./|"|' ;;
    link)  grep -o -E 'href="https://[^"]*"' "$OUT/$1" ;;
  esac | sort -u
}

page_langs() {
  grep -o -E '<link rel="alternate" hreflang="[^"]*"' "$OUT/$1" | sed -E 's/.*hreflang="//; s/"$//' | sort -u
}

WANT_LANGS=$(printf '%s\n' "${LANGS[@]}" x-default | sort -u)
DRIFT=0

for i in "${!PAGES[@]}"; do
  page="${PAGES[$i]}"
  lang="${LANGS[$i]}"

  if ! grep -q "^<html lang=\"$lang\">" "$OUT/$page"; then
    echo "$DIST_SCRIPT: $page has to declare <html lang=\"$lang\">" >&2
    DRIFT=$((DRIFT + 1))
  fi

  if ! diff_out=$(diff <(echo "$WANT_LANGS") <(page_langs "$page")); then
    echo "$DIST_SCRIPT: $page does not name every language in a <link rel=\"alternate\">:" >&2
    echo "$diff_out" | sed -e 's|^<|  wanted |' -e "s|^>|  $page has |" >&2
    DRIFT=$((DRIFT + 1))
  fi

  # The link a reader clicks, naming the other language in that language.
  for other in "${LANGS[@]}"; do
    [ "$other" = "$lang" ] && continue
    if ! grep -q "hreflang=\"$other\" lang=\"$other\"" "$OUT/$page"; then
      echo "$DIST_SCRIPT: $page offers the reader no way to reach $other" >&2
      DRIFT=$((DRIFT + 1))
    fi
  done

  [ "$i" -eq 0 ] && continue
  for what in id image link; do
    if ! diff_out=$(diff <(page_set "${PAGES[0]}" "$what") <(page_set "$page" "$what")); then
      echo "$DIST_SCRIPT: ${PAGES[0]} and $page do not carry the same ${what}s:" >&2
      echo "$diff_out" | sed -e "s|^<|  ${PAGES[0]} |" -e "s|^>|  $page |" >&2
      DRIFT=$((DRIFT + 1))
    fi
  done
done

if [ "$DRIFT" -gt 0 ]; then
  echo "$DIST_SCRIPT: the pages have drifted apart in $DRIFT way(s)" >&2
  exit 1
fi

# -- report ----------------------------------------------------------------------------------------

FILES=$(find "$OUT" -type f | wc -l | tr -d ' ')
KIB=$(du -sk "$OUT" | cut -f1)
printf '\n%s\n' "staged $FILES files (${KIB} KiB) in $OUT"

open_it() {
  case "$(uname -s)" in
    Darwin)               open "$OUT/index.html" ;;
    MINGW*|MSYS*|CYGWIN*) start "" "$(cygpath -w "$OUT/index.html")" ;;
    *)                    xdg-open "$OUT/index.html" ;;
  esac
}

if [ "$OPEN" -eq 1 ]; then
  open_it >/dev/null 2>&1 || echo "$DIST_SCRIPT: could not open a browser; the page is at $OUT/index.html"
else
  echo "now:  open $OUT/index.html"
fi
