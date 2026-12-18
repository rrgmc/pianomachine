// The admin page's script: one client of the app's API, and nothing more.
//
// Everything it shows it reads from a route under /api/v1 or the live channel (/api/v1/events),
// and everything it changes it changes through a route, each listed in docs/architecture/api.md.
// The app is the one state: a change sent here is applied on the app's own frame, and comes back
// on the live channel like a change made with the app's own keys, so this draws what the channel
// says rather than what it sent.
//
// Every word is the app's: the page's own come from its catalog (the JSON in #words, said with
// t with its key), and the panels' words come from the app's descriptions of them.
(() => {
  "use strict";

  const API = "/api/v1";
  const WORDS = JSON.parse(document.getElementById("words").textContent || "{}");
  const t = (key) => (key in WORDS ? WORDS[key] : key);
  const $ = (id) => document.getElementById(id);

  // The page is a window, as KaraokeMachine's owner's page: a sidebar of tabs (the song open, the
  // song list, and the View and Settings panels, which set the app up with no song open), and on
  // the Song tab a strip of the song's panels: Lanes and Parts, drawn from the Stage; Practice,
  // which the app describes; and the song's views.
  const PAGES = ["song", "songs", "view", "settings"];
  const LANES = "lanes";
  const PARTS = "parts";
  const VIEWS = "views";
  const STRIP = [LANES, PARTS, "practice", VIEWS];

  let state = null; // the app's StateDto, as the channel last told it
  let version = 0; // the version of the last change applied
  let told = 0; // when the transport was last told (performance.now())
  // The tab shown, kept in the address so a reload comes back to it; none until the state says
  // whether a song is open.
  let page = PAGES.includes(location.hash.slice(1)) ? location.hash.slice(1) : null;
  // The Song tab's panel, kept for the next visit.
  let sub = localStorage.getItem("pm-admin-strip");
  if (!STRIP.includes(sub)) sub = LANES;
  let seeking = false;
  let songs = { total: 0, songs: [] };
  let packages = [];
  let source = null;
  let drag = null; // a lane or a divider held on the Stage

  // -- Talking to the app ----------------------------------------------------------------------

  // What a refusal says: the app's own sentence when it gave one, else the page's for its code.
  function refusal(status, body) {
    const code = body && body.error ? body.error : status === 0 ? "unavailable" : "internal";
    if ((code === "rejected" || code === "password_needed") && body.message) return body.message;
    const key = "error-" + code.replace(/_/g, "-");
    return key in WORDS ? WORDS[key] : t("error-internal");
  }

  // Sends a request to a route; resolves with its JSON (or null), or rejects with the sentence
  // that says why not. A 401 shows the code's form.
  async function api(method, path, body) {
    const options = { method, credentials: "same-origin", headers: {} };
    if (body instanceof FormData) {
      options.body = body;
    } else if (body !== undefined) {
      options.headers["Content-Type"] = "application/json";
      options.body = JSON.stringify(body);
    }
    let response;
    try {
      response = await fetch(API + path, options);
    } catch (_) {
      throw new Error(t("js-unreachable"));
    }
    let answer = null;
    const type = response.headers.get("Content-Type") || "";
    if (type.includes("json")) {
      try {
        answer = await response.json();
      } catch (_) {
        answer = null;
      }
    }
    // No code, or one out of date: a password chosen since, or a new code made on the app.
    if (response.status === 401 && answer && (answer.error === "code_needed" || answer.error === "wrong_code")) {
      showLogin();
    }
    if (!response.ok) {
      const error = new Error(refusal(response.status, answer));
      error.code = answer && answer.error;
      throw error;
    }
    return answer;
  }

  function toast(text, bad) {
    if (!text) return;
    if (window.smUi) window.smUi.toast(text, bad ? "toast-bad" : "toast-good");
  }

  // Runs a request, saying what the app answered (a report) or why it did not: resolves with its
  // answer (true for one with no body), or null when it was refused.
  async function act(method, path, body) {
    try {
      const answer = await api(method, path, body);
      if (answer && typeof answer.report === "string") toast(answer.report, false);
      return answer === null ? true : answer;
    } catch (error) {
      toast(error.message, true);
      return null;
    }
  }

  // -- The live channel ------------------------------------------------------------------------

  function follow() {
    if (source) source.close();
    source = new EventSource(API + "/events");
    // Every kind the channel sends: one not listened for is a gap in the versions, and a gap asks
    // for the whole state again, which draws every panel anew and closes an open list.
    const kinds = ["state", "song", "transport", "setup", "stage", "panel", "library", "midi", "sounding", "app"];
    for (const kind of kinds) {
      source.addEventListener(kind, (event) => heard(kind, JSON.parse(event.data)));
    }
    source.onopen = () => ($("live").hidden = true);
    source.onerror = () => {
      $("live").hidden = false;
      // A channel refused (the code changed, the app gone) is not retried by the browser.
      if (source.readyState === EventSource.CLOSED) setTimeout(start, 3000);
    };
  }

  // An event from the channel: applied when it is the next version, ignored when already seen,
  // and the whole state asked for again at a gap.
  function heard(kind, data) {
    if (kind === "state") return take(data);
    if (data.version <= version) return;
    if (data.version !== version + 1) return refetch();
    version = data.version;
    switch (kind) {
      case "song": {
        const before = state.song;
        state.song = data.song;
        followScreen(before);
        drawPages();
        drawSong();
        drawRowsOpen();
        drawTabs();
        drawPanel();
        drawStage();
        drawBar();
        break;
      }
      case "transport":
        state.transport = data.transport;
        told = performance.now();
        drawBar();
        break;
      case "setup":
        state.setup = data.setup;
        break;
      case "stage":
        state.stage = data.stage;
        drawStage();
        if (shown() === LANES || shown() === PARTS) drawPanel();
        break;
      case "panel": {
        const at = state.panels.findIndex((p) => p.id === data.panel.id);
        if (at >= 0) state.panels[at] = data.panel;
        else state.panels.push(data.panel);
        drawTabs();
        if (shown() === data.panel.id) drawPanel();
        if (data.panel.id === "practice") drawBarPractice();
        break;
      }
      case "midi":
        state.midi = data.midi;
        drawMidi();
        break;
      case "library":
        state.library = data.library;
        relist();
        break;
      case "sounding":
        state.sounding = data.sounding;
        drawLights();
        break;
      case "app":
        // The app speaks another language now: the page's words are in the document.
        if (data.app.locale && data.app.locale !== document.documentElement.lang) location.reload();
        break;
    }
  }

  async function refetch() {
    try {
      take(await api("GET", "/state"));
    } catch (_) {
      // Said by the channel's own state when it comes back.
    }
  }

  // The whole state: everything drawn again.
  function take(whole) {
    const songChanged = !state || (state.song && state.song.key) !== (whole.song && whole.song.key);
    const libraryChanged = !state || JSON.stringify(state.library) !== JSON.stringify(whole.library);
    const before = state ? state.song : undefined;
    state = whole;
    version = whole.version;
    told = performance.now();
    if (whole.app.locale && whole.app.locale !== document.documentElement.lang) {
      location.reload();
      return;
    }
    $("app-name").textContent = whole.app.name || document.title;
    $("app-device").textContent = whole.app.device || "";
    if (page === null) {
      page = onSong() ? "song" : "songs";
      history.replaceState(null, "", "#" + page);
    } else if (before !== undefined) {
      followScreen(before);
    }
    drawPages();
    drawSong();
    drawTabs();
    drawPanel();
    drawStage();
    drawBar();
    drawBarPractice();
    if (libraryChanged) {
      relist();
    } else if (songChanged) {
      drawRowsOpen();
    }
  }

  // -- The code --------------------------------------------------------------------------------

  function showLogin() {
    document.body.className = "centered";
    $("login").hidden = false;
    $("side").hidden = true;
    $("content").hidden = true;
    $("bar").hidden = true;
    if (source) source.close();
  }

  async function login(event) {
    event.preventDefault();
    const code = event.target.code.value.replace(/\s/g, "");
    try {
      await api("POST", "/admin/login", { code });
      location.reload();
    } catch (error) {
      $("login-said").textContent = error.message;
    }
  }

  // -- The password ------------------------------------------------------------------------------

  // What the home network is asked for, as GET /admin/password says: the code the app made and
  // shows, or a password of the person's own, never shown here either.
  async function drawPassword() {
    const card = $("password-card");
    card.hidden = page !== "settings";
    if (card.hidden) return;
    let chosen = false;
    try {
      chosen = (await api("GET", "/admin/password")).chosen;
    } catch (_) {
      // A host with no password of its own to set (a song library): no card.
      card.hidden = true;
      return;
    }
    $("password-now").textContent = chosen ? t("password-own") : t("password-made");
    $("password-now-hint").textContent = chosen ? t("password-own-hint") : t("password-made-hint");
  }

  // A password of the person's own: typed twice, the same, four signs or more with no space.
  // This browser keeps it as its cookie; every other browser and remote asks for it again.
  async function setPassword(event) {
    event.preventDefault();
    const said = $("password-said");
    const typed = $("password-new").value;
    said.textContent = "";
    if (typed.length < 4 || /\s/.test(typed) || /[^\x21-\x7e]/.test(typed)) {
      said.textContent = t("password-rules");
      return;
    }
    if (typed !== $("password-again").value) {
      said.textContent = t("password-mismatch");
      return;
    }
    try {
      await api("POST", "/admin/password", { password: typed });
    } catch (error) {
      said.textContent = error.message;
      return;
    }
    event.target.reset();
    toast(t("password-set-done"), false);
    drawPassword();
  }

  // -- The window: its tabs, the song open --------------------------------------------------------

  // Whether the app's screen shows the song open, rather than the song list.
  const onSong = () => !!(state && state.song && !state.song.browsing);

  // The panel drawn now: the strip's on the Song tab while a song is open, View or Settings on
  // their own tabs, else none.
  function shown() {
    if (page === "song") return state && state.song ? sub : null;
    return page === "view" || page === "settings" ? page : null;
  }

  // Where that panel is drawn.
  function panelBox() {
    return page === "song" ? $("song-panel") : $("page-panel");
  }

  // Shows tab `next`, keeping it in the address.
  function goTo(next) {
    if (!PAGES.includes(next) || next === page) return;
    page = next;
    history.replaceState(null, "", "#" + next);
    // A name half typed in the panel left is dropped, as Esc would.
    if (naming && naming.redraw === drawPanel) naming = null;
    drawPages();
    drawTabs();
    drawPanel();
    window.scrollTo(0, 0);
  }

  // The page follows the app's screen between the song and the song list, as the app's own
  // ‹ Songs and Back to the song move it, from its window, a remote or this page: a song opened
  // or gone back to shows the Song tab, the list shown over the song the Songs tab. On the View
  // and Settings tabs the page stays where it is.
  function followScreen(before) {
    if (page !== "song" && page !== "songs") return;
    const after = state.song;
    if (!after) return;
    const same = before && (before.key || "") === (after.key || "") && before.title === after.title;
    if (!same && !after.browsing) goTo("song");
    else if (same && before.browsing && !after.browsing) goTo("song");
    else if (same && !before.browsing && after.browsing) goTo("songs");
  }

  // The tab shown, and nothing of the others.
  function drawPages() {
    $("page-song").hidden = page !== "song";
    $("page-songs").hidden = page !== "songs";
    $("page-panel").hidden = page !== "view" && page !== "settings";
    drawPassword();
  }

  // The MIDI ports' tags, under the song's title as on the app's title row: a click on one that
  // lists ports opens the Settings tab at that row, whose list of ports is the page's own;
  // nothing opens on the app's screen.
  function drawMidi() {
    const box = $("midi");
    const midi = state.midi;
    box.textContent = "";
    box.hidden = !state.song || !midi || midi.tags.length === 0;
    if (box.hidden) return;
    const dot = document.createElement("span");
    dot.className = "dot" + (midi.connected ? " lit" : "");
    box.append(dot);
    for (const tag of midi.tags) {
      if (tag.opens) {
        box.append(button(tag.text, () => showRow("settings", tag.opens), "tag"));
      } else {
        const said = document.createElement("span");
        said.className = "tag";
        said.textContent = tag.text;
        box.append(said);
      }
    }
  }

  // The song open: its title, artist and star on the Song tab, with ‹ Songs while the app shows
  // it, or what the app's screen shows instead; and on the Songs tab, a way back to it.
  function drawSong() {
    drawMidi();
    const song = state.song;
    $("song-none").hidden = !!song;
    $("songs-back").hidden = !onSong();
    $("song-browsing").hidden = !song || !song.browsing;
    const name = $("song-name");
    name.hidden = !song;
    name.textContent = song ? song.title : "";
    if (song && song.artist) {
      const artist = document.createElement("small");
      artist.textContent = song.artist;
      name.append(artist);
    }
    $("now-open").hidden = !song;
    $("now-open-name").textContent = song
      ? song.artist
        ? song.title + "  ·  " + song.artist
        : song.title
      : "";
    const star = $("song-star");
    star.hidden = !song || !song.key;
    if (song && song.key) {
      const starred = song.folders && song.folders.length > 0;
      star.textContent = starred ? "★" : "☆";
      star.classList.toggle("on", starred);
      star.title = t("star-title");
      star.onclick = (event) => openStars(event.currentTarget, song.key, song.folders || []);
    }
  }

  // The sidebar, View and Settings named as the app names its panels, the tab shown marked; and
  // the Song tab's strip of its panels, while a song is open.
  function drawTabs() {
    for (const link of $("tabs").querySelectorAll("a[data-page]")) {
      const name = link.dataset.page;
      if (name === "view" || name === "settings") {
        const panel = state.panels.find((p) => p.id === name);
        link.hidden = !panel;
        if (panel) $("tab-" + name).textContent = panel.title;
      }
      if (name === page) link.setAttribute("aria-current", "page");
      else link.removeAttribute("aria-current");
    }
    const strip = $("strip");
    strip.textContent = "";
    strip.hidden = !state.song;
    if (!state.song) return;
    const add = (id, label) => {
      const b = button(label, () => {
        if (sub === id) return;
        sub = id;
        localStorage.setItem("pm-admin-strip", sub);
        if (naming && naming.redraw === drawPanel) naming = null;
        drawTabs();
        drawPanel();
      });
      if (sub === id) b.setAttribute("aria-current", "true");
      strip.append(b);
    };
    add(LANES, t("lanes-title"));
    add(PARTS, t("parts-title"));
    const practice = state.panels.find((p) => p.id === "practice");
    if (practice) add("practice", practice.title);
    add(VIEWS, t("views-title"));
  }

  // -- The panels, drawn from their descriptions -----------------------------------------------

  function drawPanel() {
    keepingNaming(drawPanelIn);
    drawLights();
  }

  function drawPanelIn() {
    $("song-panel").textContent = "";
    $("page-panel").textContent = "";
    const id = shown();
    if (!id) return;
    const box = panelBox();
    if (id === VIEWS) return drawViews(box);
    if (id === LANES) return drawLanes(box);
    if (id === PARTS) return drawParts(box);
    const panel = state.panels.find((p) => p.id === id);
    if (!panel) return;
    // A section of the panel is a heading over its rows; one with no section has no heading.
    for (const group of panel.groups) {
      const part = document.createElement("section");
      part.className = "card";
      const head = document.createElement("h2");
      if (group.section) {
        head.textContent = group.section.title;
        head.title = group.section.hint;
      }
      part.append(head);
      for (const row of group.rows) part.append(drawRow(panel.id, row));
      box.append(part);
    }
  }

  // Opens `panel`'s tab at the row whose control is `control`, and puts the focus on it.
  function showRow(panel, control) {
    goTo(panel);
    const line = panelBox().querySelector('[data-control="' + control + '"]');
    if (!line) return;
    line.scrollIntoView({ block: "center" });
    const field = line.querySelector("select, button");
    if (field) field.focus();
  }

  // A row: what it is on the left (its words, its hint under them), its control on the right.
  function drawRow(panel, row) {
    const line = document.createElement("div");
    line.className = "row";
    if (row.id) line.dataset.control = row.id;
    const words = document.createElement("div");
    words.className = "what";
    const label = document.createElement("b");
    label.textContent = row.label;
    words.append(label);
    if (row.hint) {
      const hint = document.createElement("small");
      hint.textContent = row.hint;
      words.append(hint);
    }
    line.append(words);
    const control = drawControl(panel, row);
    control.classList.add("how");
    line.append(control);
    return line;
  }

  // Sets control `control` of `panel` to `value` (or presses it, with none).
  function set(panel, control, value) {
    return act(
      "POST",
      "/panels/" + panel + "/controls/" + control,
      value === undefined ? undefined : { value },
    );
  }

  function button(label, press, className) {
    const b = document.createElement("button");
    b.type = "button";
    b.textContent = label;
    if (className) b.className = className;
    b.onclick = press;
    return b;
  }

  function drawControl(panel, row) {
    const box = document.createElement("div");
    box.className = "control";
    const control = row.control;
    const id = row.id;
    switch (control.kind) {
      case "switch": {
        // One press sets it, lit while on; its state said in words to a pointer and a reader.
        const b = button("", () => set(panel, id, !control.on), "switch");
        b.setAttribute("role", "switch");
        b.setAttribute("aria-checked", control.on ? "true" : "false");
        b.setAttribute("aria-label", row.label);
        b.title = control.on ? t("switch-on") : t("switch-off");
        box.append(b);
        break;
      }
      case "unavailable": {
        // A switch greyed out, off: what it needs is missing, as the row's hint says.
        const b = button("", () => {}, "switch");
        b.setAttribute("role", "switch");
        b.setAttribute("aria-checked", "false");
        b.setAttribute("aria-label", row.label);
        b.title = t("switch-off");
        b.disabled = true;
        box.append(b);
        break;
      }
      case "stepper": {
        box.classList.add("stepper");
        box.append(button("−", () => set(panel, id, "down"), "step"));
        const value = document.createElement("span");
        value.className = "value";
        value.textContent = control.value;
        box.append(value);
        box.append(button("+", () => set(panel, id, "up"), "step"));
        break;
      }
      case "choice": {
        if (control.options.length > 3) {
          const select = document.createElement("select");
          control.options.forEach((option, at) => {
            const o = document.createElement("option");
            o.value = String(at);
            o.textContent = option.label;
            o.selected = control.chosen === at;
            select.append(o);
          });
          select.onchange = () => {
            const option = control.options[Number(select.value)];
            set(panel, id, option.id !== undefined ? option.id : Number(select.value));
          };
          box.append(select);
        } else {
          // Three or fewer side by side, a segmented control.
          const group = document.createElement("div");
          group.className = "segmented";
          control.options.forEach((option, at) => {
            const b = button(option.label, () =>
              set(panel, id, option.id !== undefined ? option.id : at),
            );
            b.className = "choice" + (control.chosen === at ? " on" : "");
            b.setAttribute("aria-pressed", control.chosen === at ? "true" : "false");
            group.append(b);
          });
          box.append(group);
        }
        break;
      }
      case "button":
        box.append(button(control.label, () => set(panel, id)));
        break;
      case "buttons":
        for (const each of control.buttons) {
          box.append(
            button(each.label, () =>
              each.id !== undefined ? set(panel, id, each.id) : set(panel, id),
            ),
          );
        }
        break;
      case "value": {
        const value = document.createElement("span");
        value.className = "value";
        value.textContent = control.value;
        box.append(value);
        break;
      }
      default:
        break;
    }
    return box;
  }

  // -- The Stage, as a map ---------------------------------------------------------------------
  //
  // A small map of the Stage, in the proportions of the app's screen: each lane a box where the
  // Stage stands it, in shares of the Stage; the room between two boxes a divider, dragged to
  // resize the two sides, and grabbed from anywhere near it ([`dividerNear`]), as the gap itself
  // is thin and a finger is not. Lanes are not dragged on it: Shapes stands them. The map is the
  // Stage's whichever view the app shows: All parts and Stage only switch the app's screen.

  const pct = (share) => share * 100 + "%";

  function place(element, rect) {
    element.style.left = pct(rect.x);
    element.style.top = pct(rect.y);
    element.style.width = pct(rect.w);
    element.style.height = pct(rect.h);
  }

  // The boxes as drawn: where the Stage stands each lane shown.
  function boxes(stage) {
    return stage.lanes.filter((lane) => lane.rect).map((lane) => [lane, lane.rect]);
  }

  function letterBadge(lane) {
    const badge = document.createElement("span");
    badge.className = "letter";
    badge.style.background = lane.color;
    badge.textContent = lane.letter;
    return badge;
  }

  // A lane's letter on its card, pressed to find its parts' notes on the screen, as a part's
  // number finds the part's: every other part fades for two seconds.
  function letterButton(lane) {
    const badge = document.createElement("button");
    badge.type = "button";
    badge.className = "letter";
    badge.style.background = lane.color;
    badge.textContent = lane.letter;
    badge.title = t("lane-find");
    badge.setAttribute("aria-label", lane.letter + ": " + t("lane-find"));
    badge.onclick = () => act("POST", "/lanes/" + lane.letter + "/spotlight");
    return badge;
  }

  function drawStage() {
    const box = $("stage");
    const stage = state.song ? state.stage : null;
    box.hidden = !stage;
    if (!stage) return;
    $("stage-all").setAttribute("aria-checked", stage.every ? "true" : "false");
    $("stage-band").setAttribute("aria-checked", stage.band ? "true" : "false");
    const shapes = $("stage-shapes");
    shapes.textContent = "";
    // Lanes stood in none of the shapes (moved by hand) select nothing.
    if (!stage.shapes.some((shape) => shape.current)) {
      const o = document.createElement("option");
      o.value = "";
      o.disabled = true;
      o.selected = true;
      shapes.append(o);
    }
    for (const shape of stage.shapes) {
      const o = document.createElement("option");
      o.value = shape.layout;
      o.textContent = shape.name;
      o.selected = shape.current;
      shapes.append(o);
    }
    $("stage-shapes-row").hidden = stage.shapes.length < 2;
    const area = $("stage-area");
    area.style.setProperty("--aspect", String(stage.aspect || 16 / 9));
    area.textContent = "";
    const drawn = boxes(stage);
    area.classList.toggle("empty", drawn.length === 0);
    if (stage.lanes.length === 0) {
      const empty = document.createElement("span");
      empty.className = "empty-hint";
      empty.textContent = t("stage-empty");
      area.append(empty);
    }
    for (const [lane, rect] of drawn) {
      const element = document.createElement("div");
      element.className = "box";
      element.dataset.lane = lane.letter;
      element.style.borderColor = lane.color;
      element.title = lane.letter + "  " + (lane.called || lane.badge) + "  ·  " + lane.badge;
      place(element, rect);
      const head = document.createElement("span");
      head.className = "name";
      head.append(letterBadge(lane), lane.called || lane.badge);
      const shows = document.createElement("small");
      shows.textContent = lane.badge;
      element.append(head, shows);
      area.append(element);
    }
    if (stage.arrange) {
      for (const divider of stage.dividers) {
        const element = document.createElement("div");
        element.className = "divider " + divider.split;
        element.dataset.id = String(divider.id);
        if (drag && drag.kind === "divider" && drag.id === divider.id) element.classList.add("held");
        const gap = divider.gap;
        if (divider.split === "across") {
          element.style.left = pct(gap.x + gap.w / 2);
          element.style.top = pct(gap.y);
          element.style.height = pct(gap.h);
        } else {
          element.style.top = pct(gap.y + gap.h / 2);
          element.style.left = pct(gap.x);
          element.style.width = pct(gap.w);
        }
        area.append(element);
      }
    }
    const hints = [];
    if (stage.every) hints.push(t("stage-every-hint"));
    if (stage.arrange && drawn.length > 1) hints.push(t("stage-hint"));
    const hidden = stage.lanes.filter((lane) => lane.hidden).map((lane) => lane.letter);
    if (hidden.length) hints.push(t("stage-hidden") + " " + hidden.join(", "));
    $("stage-hint").textContent = hints.join(" ");
  }

  // Where the pointer is on the Stage, in shares of it.
  function onStage(event) {
    const at = $("stage-area").getBoundingClientRect();
    return { x: (event.clientX - at.left) / at.width, y: (event.clientY - at.top) / at.height };
  }

  // How far from a divider's line a press still grabs it, in CSS pixels: a fingertip's width.
  const DIVIDER_REACH_PX = 24;

  // The divider whose line is nearest `at` (in shares of the Stage) within DIVIDER_REACH_PX,
  // along the stretch it runs, or none.
  function dividerNear(at) {
    const stage = state && state.stage;
    if (!stage || !stage.arrange) return null;
    const area = $("stage-area");
    const w = area.clientWidth;
    const h = area.clientHeight;
    let best = null;
    for (const divider of stage.dividers) {
      const g = divider.gap;
      const far =
        divider.split === "across"
          ? at.y >= g.y && at.y <= g.y + g.h && Math.abs(at.x - (g.x + g.w / 2)) * w
          : at.x >= g.x && at.x <= g.x + g.w && Math.abs(at.y - (g.y + g.h / 2)) * h;
      if (far === false || far > DIVIDER_REACH_PX) continue;
      if (!best || far < best.far) best = { divider, far };
    }
    return best && best.divider;
  }

  // A divider's share as the pointer at `at` puts it, in percent.
  function dividerPercent(divider, at) {
    const [start, length, gap, p] =
      divider.split === "across"
        ? [divider.span.x, divider.span.w, divider.gap.w, at.x]
        : [divider.span.y, divider.span.h, divider.gap.h, at.y];
    const room = length - gap;
    if (room <= 0) return null;
    return Math.max(10, Math.min(90, Math.round(((p - start - gap / 2) / room) * 100)));
  }

  // Sends a divider's share, one request at a time, the last asked for winning.
  let dividerNext = null;
  let dividerSending = false;
  async function sendDivider(id, percent) {
    dividerNext = { id, percent };
    if (dividerSending) return;
    dividerSending = true;
    let sent = null;
    while (dividerNext) {
      const next = dividerNext;
      dividerNext = null;
      if (sent && sent.id === next.id && sent.percent === next.percent) continue;
      await act("PUT", "/stage/dividers/" + next.id, { value: next.percent });
      sent = next;
    }
    dividerSending = false;
  }

  function stagePress(event) {
    if (event.button > 0) return;
    // No press on the map selects text, even one dragged off it.
    event.preventDefault();
    const divider = dividerNear(onStage(event));
    if (!divider) return;
    $("stage-area").setPointerCapture(event.pointerId);
    drag = { kind: "divider", id: divider.id, percent: null };
    const element = $("stage-area").querySelector('.divider[data-id="' + divider.id + '"]');
    if (element) element.classList.add("held");
  }

  function stageMove(event) {
    const at = onStage(event);
    if (!drag) {
      // The resize arrows wherever a press would grab a divider.
      const near = dividerNear(at);
      $("stage-area").style.cursor = near ? (near.split === "across" ? "col-resize" : "row-resize") : "";
      return;
    }
    const divider = state.stage.dividers.find((d) => d.id === drag.id);
    const percent = divider ? dividerPercent(divider, at) : null;
    if (percent !== null && percent !== drag.percent) {
      drag.percent = percent;
      sendDivider(drag.id, percent);
    }
  }

  function stageLift() {
    if (!drag) return;
    drag = null;
    drawStage();
  }

  // -- Asking twice ----------------------------------------------------------------------------

  // Remove lane, Reset and the deletes ask twice, as the app's own screen does: the first press
  // lights the button, which asks "Sure?", and says what a second press does; a second press
  // within ASK_AGAIN_MS (as long as the app's notice shows) acts, and after that the button goes
  // back. The routes themselves act at once: asking is the client's part. No browser dialog asks:
  // a webview may have none, and its confirm() then answers no without showing anything.
  const ASK_AGAIN_MS = 2500;
  let asked = null; // what waits for its second press ("reset", "lane A"), and its timer

  function askedFor(what) {
    return asked !== null && asked.what === what;
  }

  // Draws again what can wait for a second press: the panel, and the folder's Delete.
  function drawAsked() {
    drawPanel();
    drawFolderTools();
  }

  function askTwice(what, hint, then) {
    const again = askedFor(what);
    if (asked) clearTimeout(asked.timer);
    asked = null;
    if (again) {
      drawAsked();
      then();
      return;
    }
    const timer = setTimeout(() => {
      if (asked && asked.timer === timer) {
        asked = null;
        drawAsked();
      }
    }, ASK_AGAIN_MS);
    asked = { what, timer };
    toast(hint, false);
    drawAsked();
  }

  // -- Naming in place -------------------------------------------------------------------------

  // A name is typed where it shows, as the app's own lists rename a row: a field in its place,
  // the name in it selected; Enter or OK keeps it, Esc or Cancel drops it. No browser dialog: a
  // webview may have none, and its prompt() then answers nothing without showing anything.
  //
  // One name at a time is typed. It lives here rather than in the field, so a panel drawn again
  // by the live channel draws the field again with what was typed, the caret where it was.
  let naming = null; // {what, value, start, end, hint, empty, keep, redraw, focused}

  function namingFor(what) {
    return naming !== null && naming.what === what;
  }

  // Opens the field for `what` ("view 2", "lane A", "folder new"…) with `value` in it: `hint`
  // says what to type, `empty` lets an empty name through (it means something there), `keep`
  // takes the name, and `redraw` draws wherever the field goes.
  function startNaming(what, value, hint, empty, keep, redraw) {
    const before = naming;
    naming = { what, value, start: 0, end: value.length, hint, empty, keep, redraw, focused: true };
    if (before && before.redraw !== redraw) before.redraw();
    redraw();
    focusNaming();
  }

  function stopNaming() {
    const was = naming;
    naming = null;
    if (was) was.redraw();
  }

  // Draws with `draw`, giving the field the keys again if it had them before: taking it out of
  // the page blurs it, so its own blur cannot tell a drawing anew from a press elsewhere.
  function keepingNaming(draw) {
    const had = naming !== null && document.activeElement !== null && document.activeElement.closest("form.naming") !== null;
    draw();
    if (naming && had) naming.focused = true;
    focusNaming();
  }

  // Gives the field the keys once it is drawn, if it had them.
  function focusNaming() {
    const input = document.querySelector("form.naming input");
    if (!input || !naming || !naming.focused || document.activeElement === input) return;
    input.focus();
    input.setSelectionRange(naming.start, naming.end);
  }

  // The field for the name being typed, drawn by `naming.redraw` where the name shows.
  function nameField() {
    const now = naming;
    const form = document.createElement("form");
    form.className = "naming";
    const input = document.createElement("input");
    input.type = "text";
    input.value = now.value;
    input.placeholder = now.hint;
    input.setAttribute("aria-label", now.hint);
    input.autocomplete = "off";
    input.enterKeyHint = "done";
    const ok = button(t("name-keep"), null, "primary");
    ok.type = "submit";
    const cancel = button(t("name-cancel"), stopNaming);
    // An empty name is refused where it would mean nothing: OK stays off, and Enter does nothing.
    const allowed = () => now.empty || input.value.trim() !== "";
    ok.disabled = !allowed();
    const remember = () => {
      now.value = input.value;
      now.start = input.selectionStart || 0;
      now.end = input.selectionEnd || 0;
    };
    input.addEventListener("input", () => {
      remember();
      ok.disabled = !allowed();
    });
    for (const kind of ["select", "keyup", "pointerup"]) input.addEventListener(kind, remember);
    input.addEventListener("focus", () => (now.focused = true));
    input.addEventListener("blur", () => (now.focused = false));
    input.addEventListener("keydown", (event) => {
      if (event.key === "Escape") {
        event.preventDefault();
        event.stopPropagation();
        stopNaming();
      }
    });
    form.addEventListener("submit", (event) => {
      event.preventDefault();
      if (!allowed()) return;
      const name = input.value.trim();
      stopNaming();
      now.keep(name);
    });
    form.append(input, ok, cancel);
    return form;
  }

  // -- The Lanes panel -------------------------------------------------------------------------

  // A switch drawn as a button, lit while on.
  function toggle(label, on, press) {
    const b = button(label, press, "toggle" + (on ? " on" : ""));
    b.setAttribute("aria-pressed", on ? "true" : "false");
    return b;
  }

  // The app's pictures on its buttons, from sm-ui's glyph.rs: the same shapes on its 24-unit
  // grid, its lines two units wide. Each an SVG's inner markup, in the button's text color.
  const GLYPHS = {
    // A triangle pointing right, filled: I play.
    play: '<path d="M7 4L20 12L7 20Z" fill="currentColor"/>',
    // Headphones: solo.
    solo:
      '<path d="M4 13A8 8 0 0 1 20 13" fill="none" stroke="currentColor" stroke-width="2"/>' +
      '<path d="M3 13H7.5V20H3ZM16.5 13H21V20H16.5Z" fill="currentColor"/>',
    // A circle struck through: off, muted.
    off:
      '<circle cx="12" cy="12" r="8" fill="none" stroke="currentColor" stroke-width="2"/>' +
      '<path d="M6.4 17.6L17.6 6.4" stroke="currentColor" stroke-width="2"/>',
    // An hourglass: the lane wait mode waits on.
    wait:
      '<path d="M5 3H19M5 21H19M7 3.5V7L11 12L7 17V20.5M17 3.5V7L13 12L17 17V20.5" fill="none" stroke="currentColor" stroke-width="2"/>' +
      '<path d="M12 15.5L16 19.5H8Z" fill="currentColor"/>',
    // An eye: shown.
    view:
      '<path d="M2 12A10.64 10.64 0 0 1 22 12A10.64 10.64 0 0 1 2 12Z" fill="none" stroke="currentColor" stroke-width="2"/>' +
      '<circle cx="12" cy="12" r="3" fill="none" stroke="currentColor" stroke-width="2"/>',
  };

  function glyph(name) {
    const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
    svg.setAttribute("viewBox", "0 0 24 24");
    svg.setAttribute("aria-hidden", "true");
    svg.setAttribute("class", "glyph");
    svg.innerHTML = GLYPHS[name];
    return svg;
  }

  // A switch with the app's picture: with its words beside it, or the picture alone (`words`
  // false), its words then its name and its tooltip. `tint` names the color it is lit in.
  function glyphToggle(name, label, on, press, words, tint) {
    const b = toggle("", on, press);
    b.classList.add("glyphed");
    if (tint) b.classList.add(tint);
    b.append(glyph(name));
    if (words) {
      const text = document.createElement("span");
      text.textContent = label;
      b.append(text);
    } else {
      b.setAttribute("aria-label", label);
      b.title = label;
    }
    return b;
  }

  // A select of `options` ({id, label}), `chosen` selected, calling `pick` with the id picked.
  function choose(options, chosen, pick, placeholder) {
    const select = document.createElement("select");
    if (placeholder) {
      const o = document.createElement("option");
      o.value = "";
      o.textContent = placeholder;
      o.disabled = true;
      o.selected = chosen === undefined || chosen === null;
      select.append(o);
    }
    options.forEach((option, at) => {
      const o = document.createElement("option");
      o.value = String(at);
      o.textContent = option.label;
      o.selected = chosen === at;
      select.append(o);
    });
    select.onchange = () => {
      if (select.value !== "") pick(options[Number(select.value)], Number(select.value));
    };
    return select;
  }

  function noSong(box) {
    const none = document.createElement("p");
    none.className = "hint";
    none.textContent = t("stage-no-song");
    box.append(none);
  }

  function setLane(letter, setting, value) {
    return act("PUT", "/lanes/" + letter + "/settings/" + setting, value === undefined ? undefined : { value });
  }

  // The lanes unfolded to list their parts, by letter: kept for the next visit, as the app keeps
  // its own.
  const lanesOpen = new Set(JSON.parse(localStorage.getItem("pm-admin-lanes-open") || "[]"));
  // Folding a lane folds all of it: its parts and its settings and tools.
  function foldLanes(letters, open) {
    for (const letter of letters) {
      if (open) {
        lanesOpen.add(letter);
      } else {
        lanesOpen.delete(letter);
        lanesEditing.delete(letter);
      }
    }
    localStorage.setItem("pm-admin-lanes-open", JSON.stringify([...lanesOpen]));
    drawPanel();
  }

  // The lanes whose settings and tools are open, by letter; each lane is one line until its
  // settings button opens them.
  const lanesEditing = new Set();

  function drawLanes(box) {
    const title = document.createElement("h2");
    title.textContent = t("lanes-title");
    box.append(title);
    const stage = state.song ? state.stage : null;
    if (!stage) return noSong(box);
    // One press folds every lane, its parts and its settings, while any is unfolded; with none,
    // it unfolds every lane with parts.
    const unfolded = (lane) =>
      (lane.parts.length > 0 && lanesOpen.has(lane.letter)) || lanesEditing.has(lane.letter);
    const anyOpen = stage.lanes.some(unfolded);
    const folding = stage.lanes
      .filter((lane) => (anyOpen ? unfolded(lane) : lane.parts.length > 0))
      .map((lane) => lane.letter);
    if (folding.length) {
      const all = button(anyOpen ? "⌃⌃" : "⌄⌄", () => foldLanes(folding, !anyOpen), "fold-all");
      all.title = anyOpen ? t("lanes-fold-all") : t("lanes-unfold-all");
      all.setAttribute("aria-label", all.title);
      title.append(all);
    }
    for (const lane of stage.lanes) {
      const open = lane.parts.length > 0 && lanesOpen.has(lane.letter);
      const editing = lanesEditing.has(lane.letter) || namingFor("lane " + lane.letter);
      const card = document.createElement("div");
      card.className = "lane-card";
      card.style.borderLeftColor = lane.color;
      // One line, as the app's: the fold, the letter, the name, what it shows (pressed, its
      // settings and tools open under it), then + to put a part on it, I play, Solo and the eye.
      const head = document.createElement("div");
      head.className = "head";
      const renaming = namingFor("lane " + lane.letter);
      // Unfolded is its parts or its settings open: the fold then folds both.
      const unfoldedNow = open || lanesEditing.has(lane.letter);
      const fold = button(unfoldedNow ? "▾" : "▸", () => foldLanes([lane.letter], !unfoldedNow), "fold");
      fold.title = unfoldedNow ? t("lane-parts-hide") : t("lane-parts-show");
      fold.setAttribute("aria-label", fold.title);
      fold.setAttribute("aria-expanded", String(unfoldedNow));
      fold.disabled = lane.parts.length === 0 && !unfoldedNow;
      head.append(fold, letterButton(lane));
      if (lane.parts.length) head.append(light(lane.parts));
      if (renaming) {
        head.append(nameField());
      } else {
        const name = document.createElement("span");
        name.className = "name";
        name.textContent = lane.called || lane.badge;
        name.title = lane.parts.map((part) => part + 1 + " " + stage.parts[part].name).join(", ");
        head.append(name);
      }
      const switches = document.createElement("div");
      switches.className = "control";
      const shows = toggle(lane.badge, editing, () => {
        if (editing) lanesEditing.delete(lane.letter);
        else lanesEditing.add(lane.letter);
        drawPanel();
      });
      shows.classList.add("shows");
      shows.title = t("lane-settings");
      shows.setAttribute("aria-expanded", String(editing));
      switches.append(shows);
      if (lane.sounds) {
        const others = stage.parts
          .map((part, at) => ({ id: String(at), label: at + 1 + " " + part.name, at, part }))
          .filter((option) => option.part.lane !== lane.letter);
        const add = choose(others, null, (option) => setPart(option.at, "lane", lane.letter), "+");
        add.classList.add("add-part");
        add.title = t("lane-add-part");
        add.setAttribute("aria-label", add.title);
        add.disabled = others.length === 0;
        switches.append(add);
        switches.append(
          glyphToggle("play", t("lane-i-play"), lane.i_play, () => setLane(lane.letter, "i-play", !lane.i_play), false),
        );
        switches.append(
          glyphToggle("solo", t("lane-solo"), lane.solo, () => setLane(lane.letter, "solo", !lane.solo), false),
        );
      }
      // The lane wait mode waits on, lit; another lane of notes takes it at a press.
      if (lane.can_wait) {
        switches.append(
          glyphToggle("wait", t("lane-wait"), lane.wait, () => lane.wait || setLane(lane.letter, "wait", true), false),
        );
      }
      switches.append(
        glyphToggle("view", t("lane-shown"), !lane.hidden, () => setLane(lane.letter, "hide", !lane.hidden), false, "shown"),
      );
      head.append(switches);
      card.append(head);

      // Its settings as label and list side by side, as many to a line as fit.
      if (editing && lane.settings.length) {
        const settings = document.createElement("div");
        settings.className = "settings";
        for (const setting of lane.settings) {
          const row = document.createElement("label");
          row.className = "setting";
          const words = document.createElement("span");
          words.textContent = setting.label;
          row.append(
            words,
            choose(setting.options, setting.chosen, (option) => setLane(lane.letter, setting.id, option.id)),
          );
          settings.append(row);
        }
        card.append(settings);
      }

      // Its parts, indented, each as on the Parts panel.
      if (open) {
        const parts = document.createElement("div");
        parts.className = "lane-parts";
        for (const at of lane.parts) parts.append(drawPartRow(stage.parts[at], at));
        card.append(parts);
      }

      const tools = document.createElement("div");
      tools.className = "tools";
      // An empty name takes the lane's name away, so it is let through.
      if (!renaming) {
        tools.append(
          button(t("lane-rename"), () =>
            startNaming("lane " + lane.letter, lane.name, t("lane-rename-name"), true, (typed) =>
              act("PUT", "/lanes/" + lane.letter + "/name", { name: typed }), drawPanel),
          ),
        );
      }
      const others = stage.lanes
        .filter((other) => other.letter !== lane.letter)
        .map((other) => ({ id: other.letter, label: other.letter + "  " + (other.called || other.badge) }));
      if (others.length) {
        tools.append(
          choose(others, null, (other) => act("PUT", "/lanes/" + lane.letter + "/letter", { value: other.id }), t("lane-letter")),
        );
      }
      // A lane with parts on it, or showing chords or lyrics, asks twice; an empty lane of notes
      // goes at once, as on the app's screen.
      const remove = () => act("DELETE", "/lanes/" + lane.letter);
      const sure = askedFor("lane " + lane.letter);
      tools.append(
        button(
          sure ? t("lane-remove-sure") : t("lane-remove"),
          () => {
            if (lane.shows !== "notes" || lane.parts.length) {
              askTwice("lane " + lane.letter, t("lane-remove-confirm"), remove);
            } else {
              remove();
            }
          },
          sure ? "sure" : "",
        ),
      );
      if (editing) card.append(tools);
      box.append(card);
    }

    // New lane, as the app's button: a list of what the new lane can show.
    const offered = stage.new_lane.filter((option) => option.enabled);
    const made = (option) =>
      act("POST", "/lanes", option.part !== undefined && option.part !== null ? { part: option.part } : { shows: option.shows });
    if (offered.length) {
      const row = document.createElement("div");
      row.className = "tools";
      const add = choose(offered, null, made, "+ " + t("lane-new"));
      add.classList.add("new-lane");
      add.title = t("lane-new-with");
      row.append(add);
      box.append(row);
    }

    // Not on a lane: each part on none, with its lane chip, then the chords and the lyrics while
    // no lane shows them, each with + to give it a lane, as in the app.
    const off = stage.parts.map((part, at) => [part, at]).filter(([part]) => !part.lane);
    const shown = stage.new_lane.filter((option) => option.enabled && option.shows);
    if (off.length || shown.length) {
      const heading = document.createElement("h3");
      heading.className = "off-lanes";
      heading.textContent = t("lanes-off");
      box.append(heading);
      for (const [part, at] of off) box.append(drawPartRow(part, at));
      for (const option of shown) {
        const row = document.createElement("div");
        row.className = "part-row";
        const name = document.createElement("span");
        name.className = "name";
        name.textContent = option.label;
        const add = button("+", () => made(option), "add-shows");
        add.title = t("lane-new-with");
        row.append(name, add);
        box.append(row);
      }
    }
  }

  // -- The Parts panel -------------------------------------------------------------------------

  function setPart(part, setting, value) {
    return act("PUT", "/parts/" + part + "/settings/" + setting, value === undefined ? undefined : { value });
  }

  // A light, as the app's beside a part's or a lane's name: lit while a note of `parts` sounds.
  // Only the lights change as the song plays (drawLights), never the rows around them.
  function light(parts) {
    const dot = document.createElement("span");
    dot.className = "light";
    dot.dataset.parts = parts.join(",");
    dot.setAttribute("aria-hidden", "true");
    return dot;
  }

  function drawLights() {
    const sounding = new Set((state && state.sounding) || []);
    for (const dot of document.querySelectorAll(".light[data-parts]")) {
      const parts = dot.dataset.parts ? dot.dataset.parts.split(",").map(Number) : [];
      dot.classList.toggle("on", parts.some((part) => sounding.has(part)));
    }
  }

  // A part's lane chip, as the app's: its lane's letter in the lane's color ("–" on no lane), the
  // lanes' names only while its list is open, so the row stays short.
  function laneChip(part, at) {
    const select = choose(part.lanes, part.chosen, (option) => setPart(at, "lane", option.id));
    select.classList.add("lane-chip");
    const options = [...select.options];
    const short = (option) => (option.id === "none" ? "–" : option.id === "new" ? "+" : option.id);
    const shorten = () => options.forEach((o, i) => (o.textContent = short(part.lanes[i])));
    const long = (option) => (option.id === "none" || option.id === "new" ? option.label : option.id + "  " + option.label);
    const lengthen = () => options.forEach((o, i) => (o.textContent = long(part.lanes[i])));
    shorten();
    const chosen = part.chosen !== undefined && part.chosen !== null ? part.lanes[part.chosen] : null;
    const lane = chosen && state.stage.lanes.find((l) => l.letter === chosen.id);
    if (lane) {
      select.style.background = lane.color;
      select.classList.add("on");
    }
    select.title = chosen ? long(chosen) : "";
    select.setAttribute("aria-label", select.title);
    select.addEventListener("pointerdown", lengthen);
    select.addEventListener("keydown", lengthen);
    select.addEventListener("change", shorten);
    select.addEventListener("blur", shorten);
    return select;
  }

  // A part's row, as the app's: its number, its name, Solo and Mute in the app's pictures, and its
  // lane chip; on the Parts panel, under a lane unfolded, and not on a lane.
  function drawPartRow(part, at) {
    const row = document.createElement("div");
    row.className = "part-row" + (part.chord_part ? " chords" : "");
    // The part's number in its color, as the app's: pressed, it finds the part's notes on the
    // screen; right-clicked or held, it opens the color to choose, which colors it as it is
    // picked and is sent once chosen.
    const number = document.createElement("button");
    number.type = "button";
    number.className = "number";
    number.style.background = part.color;
    number.textContent = String(at + 1);
    number.title = t("part-find");
    number.setAttribute("aria-label", (at + 1) + " " + part.name + ": " + t("part-find"));
    const color = document.createElement("input");
    color.type = "color";
    color.className = "picker";
    color.value = part.color;
    color.tabIndex = -1;
    color.setAttribute("aria-hidden", "true");
    color.oninput = () => (number.style.background = color.value);
    color.onchange = () => setPart(at, "color", color.value);
    holdOrClick(
      number,
      () => act("POST", "/parts/" + at + "/spotlight"),
      () => {
        try {
          color.showPicker();
        } catch (_) {
          color.click();
        }
      },
    );
    const swatch = document.createElement("span");
    swatch.className = "swatch";
    swatch.append(number, color);
    const name = document.createElement("span");
    name.className = "name";
    name.textContent = part.name;
    row.append(swatch, light([at]), name);
    // A color of its own can be given back: a small ↺ before Solo.
    if (part.own_color) {
      const auto = button("↺", () => setPart(at, "color"), "auto-color");
      auto.title = t("part-color-auto");
      auto.setAttribute("aria-label", auto.title);
      row.append(auto);
    }
    // Solo then Mute; Mute lit in the color of a part off.
    row.append(glyphToggle("solo", t("part-solo"), part.solo, () => setPart(at, "solo", !part.solo), false));
    row.append(glyphToggle("off", t("part-mute"), part.muted, () => setPart(at, "mute", !part.muted), false, "off"));
    row.append(laneChip(part, at));
    return row;
  }

  function drawParts(box) {
    const title = document.createElement("h2");
    title.textContent = t("parts-title");
    box.append(title);
    const stage = state.song ? state.stage : null;
    if (!stage) return noSong(box);
    stage.parts.forEach((part, at) => box.append(drawPartRow(part, at)));

    const top = document.createElement("div");
    top.className = "tools chord-part";
    if (stage.chord_part) {
      const label = document.createElement("span");
      label.className = "hint";
      label.textContent = t("parts-chord-part");
      top.append(
        label,
        choose(stage.chord_part.options, stage.chord_part.chosen, (option) =>
          act("PUT", "/parts/chord-part", { value: option.id === "auto" ? "auto" : Number(option.id) }),
        ),
      );
    }
    box.append(top);

    const reset = document.createElement("div");
    reset.className = "tools";
    reset.append(
      button(
        askedFor("reset") ? t("parts-reset-sure") : t("parts-reset"),
        () => askTwice("reset", t("parts-reset-confirm"), () => act("POST", "/parts/reset")),
        askedFor("reset") ? "sure" : "",
      ),
    );
    box.append(reset);
  }

  // -- The song's views ------------------------------------------------------------------------

  function drawViews(box) {
    const title = document.createElement("h2");
    title.textContent = t("views-title");
    box.append(title);
    const song = state.song;
    if (!song) {
      const none = document.createElement("p");
      none.className = "hint";
      none.textContent = t("views-no-song");
      box.append(none);
      return;
    }
    const list = document.createElement("ul");
    list.className = "views";
    if (song.views.length === 0) {
      const none = document.createElement("li");
      none.className = "hint";
      none.textContent = t("views-empty");
      list.append(none);
    }
    song.views.forEach((name, at) => {
      const item = document.createElement("li");
      const label = document.createElement("span");
      label.className = "name";
      label.textContent = name;
      if (song.view === at) {
        item.classList.add("on");
        if (song.view_changed) {
          const changed = document.createElement("small");
          changed.textContent = t("views-changed");
          label.append(" ", changed);
        }
      }
      if (namingFor("view " + at)) {
        item.append(nameField());
        list.append(item);
        return;
      }
      item.append(label);
      const tools = document.createElement("span");
      tools.className = "tools";
      tools.append(button(t("views-apply"), () => act("POST", "/song/views/" + at + "/apply")));
      if (song.view === at && song.view_changed) {
        tools.append(button(t("views-update"), () => act("POST", "/song/views/" + at + "/update")));
      }
      tools.append(
        button(t("views-rename"), () =>
          startNaming("view " + at, name, t("views-rename-name"), false, (typed) =>
            act("PUT", "/song/views/" + at + "/name", { name: typed }), drawPanel),
        ),
      );
      const sure = askedFor("view " + at);
      tools.append(
        button(
          sure ? t("views-delete-sure") : t("views-delete"),
          () => askTwice("view " + at, t("views-delete-confirm"), () => act("DELETE", "/song/views/" + at)),
          sure ? "sure" : "",
        ),
      );
      item.append(tools);
      list.append(item);
    });
    box.append(list);
    const save = document.createElement("div");
    save.className = "tools";
    // An empty name saves it under the app's next number, so it is let through.
    if (namingFor("view new")) {
      save.append(nameField());
    } else {
      save.append(
        button(
          t("views-save"),
          () =>
            startNaming("view new", "", t("views-save-name"), true, (typed) =>
              act("POST", "/song/views/save", typed ? { name: typed } : {}), drawPanel),
          "primary",
        ),
      );
    }
    const download = document.createElement("a");
    download.className = "button";
    download.href = API + "/song/views";
    download.setAttribute("download", "");
    download.textContent = t("views-download");
    save.append(download);
    save.append(filePicker(t("views-add"), ".json,application/json", (file) => {
      const form = new FormData();
      form.append("file", file, file.name);
      return act("POST", "/song/views", form);
    }));
    box.append(save);
    // A clean start to build a view from: every part off its lane, asked twice.
    const clear = document.createElement("div");
    clear.className = "tools";
    const sure = askedFor("clear lanes");
    clear.append(
      button(
        sure ? t("views-clear-lanes-sure") : t("views-clear-lanes"),
        () => askTwice("clear lanes", t("views-clear-lanes-confirm"), () => act("POST", "/lanes/clear")),
        sure ? "sure" : "",
      ),
    );
    box.append(clear);
  }

  // A button that picks a file and hands it to `take`.
  function filePicker(label, accept, take) {
    const wrap = document.createElement("label");
    wrap.className = "button";
    const words = document.createElement("span");
    words.textContent = label;
    const input = document.createElement("input");
    input.type = "file";
    input.accept = accept;
    input.hidden = true;
    input.onchange = async () => {
      if (input.files && input.files[0]) await take(input.files[0]);
      input.value = "";
    };
    wrap.append(words, input);
    return wrap;
  }

  // -- The bottom bar --------------------------------------------------------------------------

  // Where the song is now: as told, moved on by this page's own clock while it plays.
  function position() {
    const transport = state.transport;
    if (!transport.playing) return transport.position_ms;
    const since = ((performance.now() - told) * transport.speed) / 100;
    return Math.min(transport.position_ms + since, transport.duration_ms);
  }

  function clock(ms) {
    const seconds = Math.max(0, Math.floor(ms / 1000));
    return Math.floor(seconds / 60) + ":" + String(seconds % 60).padStart(2, "0");
  }

  function drawBar() {
    const bar = $("bar");
    bar.hidden = !state.song;
    if (!state.song) return;
    const transport = state.transport;
    const play = $("play");
    play.textContent = transport.playing ? "⏸" : "▶";
    play.title = transport.playing ? t("bar-pause") : t("bar-play");
    $("restart").textContent = "⏮";
    $("restart").title = t("bar-restart");
    $("seek").max = String(transport.duration_ms);
    $("duration").textContent = clock(transport.duration_ms);
    tick();
  }

  function tick() {
    if (!state || !state.song) return;
    const now = position();
    $("time").textContent = clock(now);
    if (!seeking) $("seek").value = String(now);
  }

  // The loop and the speed, as the Practice panel describes them: the same controls, on the bar.
  function drawBarPractice() {
    const practice = state && state.panels.find((p) => p.id === "practice");
    for (const [box, control] of [
      ["bar-loop", "loop"],
      ["bar-speed", "speed"],
    ]) {
      const into = $(box);
      into.textContent = "";
      const row = practice && practice.groups.flatMap((g) => g.rows).find((r) => r.id === control);
      if (!row) continue;
      const label = document.createElement("span");
      label.className = "label";
      label.textContent = row.label;
      into.append(label, drawControl("practice", row));
    }
  }

  // -- The song list ---------------------------------------------------------------------------

  // The search as the filters say it, for GET /songs.
  function query(offset) {
    const params = new URLSearchParams();
    const q = $("search").value.trim();
    if (q) params.set("q", q);
    const [filter, which] = $("filter").value.split(":");
    params.set("filter", filter || "all");
    if (filter === "favorites") params.set("folder", which);
    if (filter === "package") params.set("package", which);
    if ($("language").value) params.set("language", $("language").value);
    params.set("offset", String(offset));
    params.set("limit", "100");
    return "/songs?" + params.toString();
  }

  // Lists the songs again from the first, or with `more` the next page after those shown.
  let listing = 0;
  async function listSongs(more) {
    const asked = ++listing;
    const offset = more ? songs.songs.length : 0;
    let page;
    try {
      page = await api("GET", query(offset));
    } catch (error) {
      toast(error.message, true);
      return;
    }
    if (asked !== listing) return; // a newer search answered first
    songs = more ? { total: page.total, songs: songs.songs.concat(page.songs) } : page;
    drawRows();
  }

  function drawRows() {
    const list = $("rows");
    list.textContent = "";
    for (const song of songs.songs) list.append(drawSongRow(song));
    $("count").textContent = songs.total === 0 ? t("songs-none") : "";
    $("more").hidden = songs.songs.length >= songs.total;
    drawRowsOpen();
  }

  function drawSongRow(song) {
    const item = document.createElement("li");
    item.dataset.key = song.key;
    if (song.problem) item.classList.add("unplayable");
    const open = document.createElement("button");
    open.type = "button";
    open.className = "open";
    open.title = t("songs-open");
    const title = document.createElement("span");
    title.className = "title";
    title.textContent = song.title;
    open.append(title);
    const meta = [];
    if (song.artist) meta.push(song.artist);
    if (song.duration_ms) meta.push(clock(song.duration_ms));
    if (song.problem) meta.push(song.problem);
    if (meta.length) {
      const small = document.createElement("small");
      small.textContent = meta.join("  ·  ");
      open.append(small);
    }
    open.onclick = async () => {
      if (await act("POST", "/songs/open", { key: song.key })) goTo("song");
    };
    const star = document.createElement("button");
    star.type = "button";
    star.className = "star" + (song.folders.length ? " on" : "");
    star.textContent = song.folders.length ? "★" : "☆";
    star.title = t("star-title");
    star.onclick = (event) => openStars(event.currentTarget, song.key, song.folders);
    item.append(open, star);
    return item;
  }

  // Marks the song open in the list.
  function drawRowsOpen() {
    const key = state && state.song ? state.song.key : null;
    for (const item of $("rows").children) item.classList.toggle("open-now", item.dataset.key === key);
  }

  // Draws the filters for a changed library, then lists the songs again. The list waits for the
  // filters: they are emptied while the packages are fetched, and read then would say "all".
  async function relist() {
    await drawFilters();
    listSongs(false);
  }

  // Wires `element` to `press` on a click, and to `hold` on a right-click or a press held half a
  // second (a touch screen's long press). The hold is done on the finger's lift, as a color
  // picker opens only on a press the browser counts as the person's.
  function holdOrClick(element, press, hold) {
    const HOLD_MS = 500;
    let down = null;
    let held = false;
    element.addEventListener("pointerdown", (event) => {
      down = event.pointerType === "mouse" ? null : performance.now();
      held = false;
    });
    element.addEventListener("pointerup", () => {
      if (down !== null && !held && performance.now() - down >= HOLD_MS) {
        held = true;
        hold();
      }
      down = null;
    });
    element.addEventListener("pointercancel", () => (down = null));
    element.addEventListener("contextmenu", (event) => {
      event.preventDefault();
      // A touch's long press says so before the finger lifts, which is when the hold is done.
      if (held || down !== null) return;
      held = true;
      hold();
    });
    element.addEventListener("click", () => {
      if (held) {
        held = false;
        return;
      }
      press();
    });
  }

  // The filters: every song, Recent, each favorites folder, each package; and the languages.
  async function drawFilters() {
    const filter = $("filter");
    const was = filter.value || localStorage.getItem("pm-admin-filter") || "all";
    filter.textContent = "";
    const option = (value, label, into) => {
      const o = document.createElement("option");
      o.value = value;
      o.textContent = label;
      (into || filter).append(o);
    };
    option("all", t("songs-filter-all"));
    option("recent", t("songs-filter-recent"));
    const folders = document.createElement("optgroup");
    folders.label = t("songs-filter-favorites");
    for (const folder of state.library.folders) option("favorites:" + folder.index, folder.name, folders);
    filter.append(folders);
    try {
      packages = await api("GET", "/packages");
    } catch (_) {
      packages = [];
    }
    if (packages.length) {
      const group = document.createElement("optgroup");
      group.label = t("songs-filter-packages");
      packages.forEach((p, at) =>
        option("package:" + at, p.library ? p.name + " · " + t("library-mark") : p.name, group));
      filter.append(group);
    }
    filter.value = was;
    if (filter.value !== was) filter.value = "all";
    drawFolderTools();

    const language = $("language");
    const chosen = language.value;
    language.textContent = "";
    const every = document.createElement("option");
    every.value = "";
    every.textContent = t("songs-language-all");
    language.append(every);
    let languages = [];
    try {
      languages = await api("GET", "/songs/languages");
    } catch (_) {
      languages = [];
    }
    for (const l of languages) {
      const o = document.createElement("option");
      o.value = l.tag;
      o.textContent = l.name;
      language.append(o);
    }
    language.value = chosen;
    language.hidden = languages.length === 0;
  }

  // The favorites folder the list shows, if it shows one: its index.
  function folderShown() {
    const [filter, which] = $("filter").value.split(":");
    return filter === "favorites" ? Number(which) : null;
  }

  // The folder buttons under the filters; while a folder's name is typed, its field alone.
  function drawFolderTools() {
    if (!state) return;
    const folder = folderShown();
    $("folder-rename").hidden = folder === null;
    const remove = $("folder-delete");
    remove.hidden = folder === null || state.library.folders.length < 2;
    const sure = askedFor("folder " + folder);
    remove.textContent = sure ? t("folder-delete-sure") : t("folder-delete");
    remove.classList.toggle("sure", sure);
    const tools = $("folder-tools");
    const typing = naming !== null && naming.redraw === drawFolderTools;
    tools.classList.toggle("naming", typing);
    keepingNaming(() => {
      const field = tools.querySelector("form.naming");
      if (field) field.remove();
      if (typing) tools.prepend(nameField());
    });
  }

  // -- The favorites ---------------------------------------------------------------------------

  // A song's star: the folders, each to put the song in or take it out of, and a new folder.
  function openStars(anchor, key, inFolders) {
    const list = $("star-list");
    list.textContent = "";
    // A name typed for another song's star is dropped.
    if (naming && naming.what.startsWith("star new ") && naming.what !== "star new " + key) naming = null;
    const head = document.createElement("h3");
    head.textContent = t("star-title");
    list.append(head);
    for (const folder of state.library.folders) {
      const line = document.createElement("label");
      const box = document.createElement("input");
      box.type = "checkbox";
      box.checked = inFolders.includes(folder.index);
      box.onchange = async () => {
        await act("POST", "/favorites/folders/" + folder.index + "/songs", { key, put: box.checked });
        closeStars();
      };
      const name = document.createElement("span");
      name.textContent = folder.name;
      line.append(box, name);
      list.append(line);
    }
    // A new folder, named in the list, and the song put in it.
    const redraw = () => openStars(anchor, key, inFolders);
    if (namingFor("star new " + key)) {
      list.append(nameField());
    } else {
      list.append(
        button(t("folder-new"), () => {
          startNaming("star new " + key, "", t("folder-new-name"), false, async (name) => {
            const made = await act("POST", "/favorites/folders", { name });
            if (made) {
              // The new folder is the last.
              const folders = await api("GET", "/favorites/folders");
              const last = folders[folders.length - 1];
              if (last) await act("POST", "/favorites/folders/" + last.index + "/songs", { key, put: true });
            }
            closeStars();
          }, redraw);
        }),
      );
    }
    const at = anchor.getBoundingClientRect();
    list.style.top = window.scrollY + at.bottom + 4 + "px";
    list.style.left = Math.max(8, Math.min(at.left, window.innerWidth - 260)) + "px";
    list.hidden = false;
  }

  function closeStars() {
    $("star-list").hidden = true;
    if (naming && naming.what.startsWith("star new ")) naming = null;
  }

  function newFolder() {
    startNaming("folder new", "", t("folder-new-name"), false, (name) =>
      act("POST", "/favorites/folders", { name }), drawFolderTools);
  }

  function renameFolder() {
    const folder = folderShown();
    const shown = state.library.folders.find((f) => f.index === folder);
    if (!shown) return;
    startNaming("folder " + folder, shown.name, t("folder-rename-name"), false, (name) =>
      act("PUT", "/favorites/folders/" + folder + "/name", { name }), drawFolderTools);
  }

  function deleteFolder() {
    const folder = folderShown();
    const shown = state.library.folders.find((f) => f.index === folder);
    if (!shown) return;
    askTwice("folder " + folder, t("folder-delete-confirm"), async () => {
      if (await act("DELETE", "/favorites/folders/" + folder)) {
        $("filter").value = "all";
        localStorage.setItem("pm-admin-filter", "all");
        drawFolderTools();
      }
    });
  }

  async function addFavorites(file) {
    const form = new FormData();
    form.append("file", file, file.name);
    const folder = folderShown();
    if (folder !== null) form.append("folder", String(folder));
    await act("POST", "/favorites", form);
  }

  // -- Files sent ------------------------------------------------------------------------------

  // Each file in a request of its own, so one refused does not hold back the others.
  async function send(files) {
    for (const file of files) {
      toast(t("js-sending") + " " + file.name, false);
      const form = new FormData();
      form.append("file", file, file.name);
      await act("POST", "/admin/packages/upload", form);
    }
  }

  // -- The song library ------------------------------------------------------------------------

  let libraryId = null; // the id of the library picked from those found, checked when chosen
  let libraryLook = null; // the timer that asks again while the copy is under way

  // What the copy's state says, from the state's name.
  function libraryState(now) {
    const fill = (text) =>
      text
        .replace("%address%", now.library.address)
        .replace("%packages%", String(now.packages))
        .replace("%songs%", String(now.songs));
    const said = {
      copying: t("library-state-copying"),
      ready: t("library-state-ready"),
      unreachable: t("library-state-unreachable"),
      password: t("library-state-password"),
      failed: t("library-state-failed"),
    };
    return fill(said[now.state] || said.ready);
  }

  // Draws the card from the app's answer, asking for it when not given; asks again in a few
  // seconds while the copy is under way.
  async function drawLibrary(now) {
    if (!now) {
      try {
        now = await api("GET", "/song-library");
      } catch (_) {
        return;
      }
    }
    clearTimeout(libraryLook);
    const using = now.library;
    $("library-now").textContent = using ? using.name : t("library-none");
    $("library-using").hidden = !using;
    $("library-choosing").hidden = !!using;
    $("library-state").textContent = using ? libraryState(now) : "";
    if (using && now.state === "copying") libraryLook = setTimeout(() => drawLibrary(), 3000);
  }

  // Listens for libraries on the home network, and lists each to pick.
  async function findLibraries() {
    const list = $("library-found");
    list.replaceChildren();
    $("library-find").disabled = true;
    let found = [];
    try {
      found = await api("GET", "/song-library/found");
    } catch (error) {
      toast(error.message, true);
    }
    $("library-find").disabled = false;
    if (!found.length) {
      const none = document.createElement("li");
      none.className = "hint";
      none.textContent = t("library-found-none");
      list.append(none);
    }
    for (const library of found) {
      const item = document.createElement("li");
      const pick = document.createElement("button");
      pick.type = "button";
      pick.textContent = library.name + " · " + library.address;
      pick.addEventListener("click", () => {
        libraryId = library.id;
        $("library-address").value = library.address;
        chooseLibrary();
      });
      item.append(pick);
      list.append(item);
    }
  }

  // Chooses the library at the address typed or picked; a library that wants its read
  // password shows the box for it.
  async function chooseLibrary(event) {
    if (event) event.preventDefault();
    const address = $("library-address").value.trim();
    if (!address) return;
    const asked = { address };
    if (libraryId) asked.id = libraryId;
    const password = $("library-password");
    if (!password.hidden && password.value) asked.password = password.value;
    try {
      const now = await api("PUT", "/song-library", asked);
      password.value = "";
      password.hidden = true;
      libraryId = null;
      $("library-found").replaceChildren();
      drawLibrary(now);
    } catch (error) {
      toast(error.message, true);
      if (error.code === "password_needed") {
        password.hidden = false;
        password.focus();
      }
    }
  }

  async function leaveLibrary() {
    const now = await act("DELETE", "/song-library");
    if (now) drawLibrary(now);
  }

  // -- Starting --------------------------------------------------------------------------------

  async function start() {
    let whole;
    try {
      whole = await api("GET", "/state");
    } catch (error) {
      if ($("login").hidden) toast(error.message, true);
      return;
    }
    document.body.className = "app";
    $("login").hidden = true;
    $("side").hidden = false;
    $("content").hidden = false;
    state = null;
    take(whole);
    follow();
    drawLibrary();
  }

  function wire() {
    for (const element of document.querySelectorAll("[data-t]")) {
      element.textContent = t(element.dataset.t);
    }
    $("search").placeholder = t("songs-search");
    $("library-address").placeholder = t("library-address");
    $("library-password").placeholder = t("library-password");
    $("library-form").addEventListener("submit", chooseLibrary);
    $("password-form").addEventListener("submit", setPassword);
    $("password-new").placeholder = t("password-new");
    $("password-again").placeholder = t("password-again");
    $("password-new").setAttribute("aria-label", t("password-new"));
    $("password-again").setAttribute("aria-label", t("password-again"));
    $("library-find").addEventListener("click", findLibraries);
    $("library-leave").addEventListener("click", leaveLibrary);
    $("login-form").addEventListener("submit", login);
    $("login-form").code.placeholder = t("login-code");
    $("login-form").code.setAttribute("aria-label", t("login-code"));
    let typing = null;
    $("search").addEventListener("input", () => {
      clearTimeout(typing);
      typing = setTimeout(() => listSongs(false), 250);
    });
    $("filter").addEventListener("change", () => {
      localStorage.setItem("pm-admin-filter", $("filter").value);
      drawFolderTools();
      listSongs(false);
    });
    $("language").addEventListener("change", () => listSongs(false));
    $("more").addEventListener("click", () => listSongs(true));
    $("folder-new").addEventListener("click", newFolder);
    $("folder-rename").addEventListener("click", renameFolder);
    $("folder-delete").addEventListener("click", deleteFolder);
    $("favorites-file").addEventListener("change", async (event) => {
      const input = event.target;
      if (input.files && input.files[0]) await addFavorites(input.files[0]);
      input.value = "";
    });
    $("send-files").addEventListener("change", async (event) => {
      const input = event.target;
      await send(Array.from(input.files || []));
      input.value = "";
    });
    const drop = $("drop");
    for (const kind of ["dragenter", "dragover"]) {
      document.addEventListener(kind, (event) => {
        event.preventDefault();
        drop.classList.add("over");
      });
    }
    document.addEventListener("dragleave", (event) => {
      if (!event.relatedTarget) drop.classList.remove("over");
    });
    document.addEventListener("drop", (event) => {
      event.preventDefault();
      drop.classList.remove("over");
      send(Array.from((event.dataTransfer && event.dataTransfer.files) || []));
    });
    $("play").addEventListener("click", () =>
      act("POST", state.transport.playing ? "/transport/pause" : "/transport/play"),
    );
    $("restart").addEventListener("click", () => act("POST", "/transport/restart"));
    const seek = $("seek");
    seek.setAttribute("aria-label", t("bar-seek"));
    seek.addEventListener("input", () => {
      seeking = true;
      $("time").textContent = clock(Number(seek.value));
    });
    seek.addEventListener("change", async () => {
      await act("POST", "/transport/seek", { position_ms: Number(seek.value) });
      seeking = false;
    });
    document.addEventListener("click", (event) => {
      const list = $("star-list");
      // A press that drew the list anew (its New folder, its Cancel) is no longer in the page.
      const gone = !event.target.isConnected;
      if (!list.hidden && !gone && !list.contains(event.target) && !event.target.classList.contains("star")) {
        closeStars();
      }
    });
    // ‹ Songs and Back to the song move the app's screen, as its own buttons do, and the page
    // with it.
    $("songs-back").addEventListener("click", async () => {
      if (await act("PUT", "/song/browsing", { value: true })) goTo("songs");
    });
    for (const id of ["song-back", "song-back-here"]) {
      $(id).addEventListener("click", async () => {
        if (state.song && state.song.browsing) await act("PUT", "/song/browsing", { value: false });
        goTo("song");
      });
    }
    // The sidebar's tabs, and the address changed by hand or by Back.
    for (const link of $("tabs").querySelectorAll("a[data-page]")) {
      link.addEventListener("click", (event) => {
        event.preventDefault();
        goTo(link.dataset.page);
      });
    }
    window.addEventListener("hashchange", () => goTo(location.hash.slice(1)));
    // Each an on/off button, as on the app's title row; the band's, from All parts, shows the
    // Stage with the band over it.
    $("stage-all").addEventListener("click", () =>
      act("PUT", "/stage/every", { value: !(state.stage && state.stage.every) }));
    $("stage-band").addEventListener("click", () => {
      const stage = state.stage;
      const on = !stage || stage.every || !stage.band;
      act("PUT", "/stage/band", { value: on }).then(() => {
        if (stage && stage.every) act("PUT", "/stage/every", { value: false });
      });
    });
    $("stage-shapes").addEventListener("change", () =>
      act("PUT", "/stage/layout", { value: $("stage-shapes").value }),
    );
    const area = $("stage-area");
    area.addEventListener("pointerdown", stagePress);
    area.addEventListener("pointermove", stageMove);
    area.addEventListener("pointerup", stageLift);
    area.addEventListener("pointercancel", () => {
      drag = null;
      drawStage();
    });
    setInterval(tick, 250);
  }

  // Keeps `--footer-height` equal to the bottom bar, which wraps on a narrow window and is hidden
  // with no song open: the panel stops above it, as it stops under the header (admin.css).
  function measureFooter() {
    const bar = $("bar");
    const height = bar && !bar.hidden ? Math.round(bar.getBoundingClientRect().height) : 0;
    document.documentElement.style.setProperty("--footer-height", height + "px");
  }

  document.addEventListener("DOMContentLoaded", () => {
    wire();
    start();
    const bar = $("bar");
    if (bar) {
      new ResizeObserver(measureFooter).observe(bar);
      new MutationObserver(measureFooter).observe(bar, { attributes: true, attributeFilter: ["hidden"] });
    }
    measureFooter();
  });
})();
