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

  // The tabs that open a panel beside the songs: the panels the app describes, then the views.
  const PANELS = ["practice", "view", "settings"];
  const VIEWS = "views";

  let state = null; // the app's StateDto, as the channel last told it
  let version = 0; // the version of the last change applied
  let told = 0; // when the transport was last told (performance.now())
  let tab = localStorage.getItem("pm-admin-tab") || "practice";
  if (tab === "none") tab = null;
  let seeking = false;
  let songs = { total: 0, songs: [] };
  let packages = [];
  let source = null;

  // -- Talking to the app ----------------------------------------------------------------------

  // What a refusal says: the app's own sentence when it gave one, else the page's for its code.
  function refusal(status, body) {
    const code = body && body.error ? body.error : status === 0 ? "unavailable" : "internal";
    if (code === "rejected" && body.message) return body.message;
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
    if (response.status === 401 && answer && answer.error === "code_needed") showLogin();
    if (!response.ok) throw new Error(refusal(response.status, answer));
    return answer;
  }

  function toast(text, bad) {
    if (!text) return;
    if (window.smUi) window.smUi.toast(text, bad ? "toast-bad" : "toast-good");
  }

  // Runs a request, saying what the app answered (a report) or why it did not.
  async function act(method, path, body) {
    try {
      const answer = await api(method, path, body);
      if (answer && typeof answer.report === "string") toast(answer.report, false);
      return answer;
    } catch (error) {
      toast(error.message, true);
      return null;
    }
  }

  // -- The live channel ------------------------------------------------------------------------

  function follow() {
    if (source) source.close();
    source = new EventSource(API + "/events");
    for (const kind of ["state", "song", "transport", "setup", "panel", "library", "app"]) {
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
      case "song":
        state.song = data.song;
        drawSong();
        drawRowsOpen();
        if (tab === VIEWS) drawPanel();
        break;
      case "transport":
        state.transport = data.transport;
        told = performance.now();
        drawBar();
        break;
      case "setup":
        state.setup = data.setup;
        break;
      case "panel": {
        const at = state.panels.findIndex((p) => p.id === data.panel.id);
        if (at >= 0) state.panels[at] = data.panel;
        else state.panels.push(data.panel);
        drawTabs();
        if (tab === data.panel.id) drawPanel();
        if (data.panel.id === "practice") drawBarPractice();
        break;
      }
      case "library":
        state.library = data.library;
        drawFilters();
        listSongs(false);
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
    state = whole;
    version = whole.version;
    told = performance.now();
    if (whole.app.locale && whole.app.locale !== document.documentElement.lang) {
      location.reload();
      return;
    }
    drawSong();
    drawTabs();
    drawPanel();
    drawBar();
    drawBarPractice();
    if (libraryChanged) {
      drawFilters();
      listSongs(false);
    } else if (songChanged) {
      drawRowsOpen();
    }
  }

  // -- The code --------------------------------------------------------------------------------

  function showLogin() {
    $("login").hidden = false;
    $("admin").hidden = true;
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

  // -- The title row and the tabs --------------------------------------------------------------

  function drawSong() {
    const song = state.song;
    $("song-name").textContent = song
      ? song.artist
        ? song.title + "  ·  " + song.artist
        : song.title
      : t("song-none");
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

  function drawTabs() {
    const nav = $("tabs");
    nav.textContent = "";
    const add = (id, label) => {
      const button = document.createElement("button");
      button.type = "button";
      button.textContent = label;
      button.classList.toggle("on", tab === id);
      button.onclick = () => {
        // The tab open closes its panel, as the app's tabs do.
        tab = tab === id ? null : id;
        localStorage.setItem("pm-admin-tab", tab || "none");
        drawTabs();
        drawPanel();
      };
      nav.append(button);
    };
    for (const id of PANELS) {
      const panel = state.panels.find((p) => p.id === id);
      if (panel) add(id, panel.title);
    }
    add(VIEWS, t("views-title"));
  }

  // -- The panels, drawn from their descriptions -----------------------------------------------

  function drawPanel() {
    const box = $("panel");
    box.textContent = "";
    if (!tab) {
      box.hidden = true;
      return;
    }
    box.hidden = false;
    if (tab === VIEWS) return drawViews(box);
    const panel = state.panels.find((p) => p.id === tab);
    if (!panel) {
      box.hidden = true;
      return;
    }
    const title = document.createElement("h2");
    title.textContent = panel.title;
    box.append(title);
    for (const group of panel.groups) {
      const part = document.createElement("div");
      part.className = "group";
      if (group.section) {
        const head = document.createElement("h3");
        head.textContent = group.section.title;
        head.title = group.section.hint;
        part.append(head);
      }
      for (const row of group.rows) part.append(drawRow(panel.id, row));
      box.append(part);
    }
  }

  // A row: its words, and its control drawn by its kind.
  function drawRow(panel, row) {
    const line = document.createElement("div");
    line.className = "row";
    const words = document.createElement("div");
    words.className = "words";
    const label = document.createElement("span");
    label.textContent = row.label;
    words.append(label);
    if (row.hint) {
      const hint = document.createElement("small");
      hint.textContent = row.hint;
      words.append(hint);
    }
    line.append(words);
    line.append(drawControl(panel, row));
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
        const b = button(control.on ? t("switch-on") : t("switch-off"), () =>
          set(panel, id, !control.on),
        );
        b.className = "switch" + (control.on ? " on" : "");
        b.setAttribute("aria-pressed", control.on ? "true" : "false");
        box.append(b);
        break;
      }
      case "stepper": {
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
          control.options.forEach((option, at) => {
            const b = button(option.label, () =>
              set(panel, id, option.id !== undefined ? option.id : at),
            );
            b.className = "choice" + (control.chosen === at ? " on" : "");
            box.append(b);
          });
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
      item.append(label);
      const tools = document.createElement("span");
      tools.className = "tools";
      tools.append(button(t("views-apply"), () => act("POST", "/song/views/" + at + "/apply")));
      if (song.view === at && song.view_changed) {
        tools.append(button(t("views-update"), () => act("POST", "/song/views/" + at + "/update")));
      }
      tools.append(
        button(t("views-rename"), () => {
          const typed = prompt(t("views-rename-name"), name);
          if (typed && typed.trim()) act("PUT", "/song/views/" + at + "/name", { name: typed.trim() });
        }),
      );
      tools.append(
        button(t("views-delete"), () => {
          if (confirm(t("views-delete-confirm") + "\n" + name)) act("DELETE", "/song/views/" + at);
        }),
      );
      item.append(tools);
      list.append(item);
    });
    box.append(list);
    const save = document.createElement("div");
    save.className = "tools";
    save.append(
      button(
        t("views-save"),
        () => {
          const typed = prompt(t("views-save-name"), "");
          if (typed === null) return;
          act("POST", "/song/views/save", typed.trim() ? { name: typed.trim() } : {});
        },
        "primary",
      ),
    );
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
    open.onclick = () => act("POST", "/songs/open", { key: song.key });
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
      packages.forEach((p, at) => option("package:" + at, p.name, group));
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

  function drawFolderTools() {
    const folder = folderShown();
    $("folder-rename").hidden = folder === null;
    $("folder-delete").hidden = folder === null || state.library.folders.length < 2;
  }

  // -- The favorites ---------------------------------------------------------------------------

  // A song's star: the folders, each to put the song in or take it out of, and a new folder.
  function openStars(anchor, key, inFolders) {
    const list = $("star-list");
    list.textContent = "";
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
    list.append(
      button(t("folder-new"), async () => {
        const name = prompt(t("folder-new-name"), "");
        if (!name || !name.trim()) return;
        const made = await act("POST", "/favorites/folders", { name: name.trim() });
        if (made) {
          // The new folder is the last.
          const folders = await api("GET", "/favorites/folders");
          const last = folders[folders.length - 1];
          if (last) await act("POST", "/favorites/folders/" + last.index + "/songs", { key, put: true });
        }
        closeStars();
      }),
    );
    const at = anchor.getBoundingClientRect();
    list.style.top = window.scrollY + at.bottom + 4 + "px";
    list.style.left = Math.max(8, Math.min(at.left, window.innerWidth - 260)) + "px";
    list.hidden = false;
  }

  function closeStars() {
    $("star-list").hidden = true;
  }

  async function newFolder() {
    const name = prompt(t("folder-new-name"), "");
    if (name && name.trim()) await act("POST", "/favorites/folders", { name: name.trim() });
  }

  async function renameFolder() {
    const folder = folderShown();
    const shown = state.library.folders.find((f) => f.index === folder);
    if (!shown) return;
    const name = prompt(t("folder-rename-name"), shown.name);
    if (name && name.trim()) await act("PUT", "/favorites/folders/" + folder + "/name", { name: name.trim() });
  }

  async function deleteFolder() {
    const folder = folderShown();
    const shown = state.library.folders.find((f) => f.index === folder);
    if (!shown || !confirm(t("folder-delete-confirm") + "\n" + shown.name)) return;
    if (await act("DELETE", "/favorites/folders/" + folder)) {
      $("filter").value = "all";
      localStorage.setItem("pm-admin-filter", "all");
    }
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

  // -- Starting --------------------------------------------------------------------------------

  async function start() {
    let whole;
    try {
      whole = await api("GET", "/state");
    } catch (error) {
      if ($("login").hidden) toast(error.message, true);
      return;
    }
    $("login").hidden = true;
    $("admin").hidden = false;
    state = null;
    take(whole);
    follow();
  }

  function wire() {
    for (const element of document.querySelectorAll("[data-t]")) {
      element.textContent = t(element.dataset.t);
    }
    $("search").placeholder = t("songs-search");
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
      if (!list.hidden && !list.contains(event.target) && !event.target.classList.contains("star")) {
        closeStars();
      }
    });
    setInterval(tick, 250);
  }

  document.addEventListener("DOMContentLoaded", () => {
    wire();
    start();
  });
})();
