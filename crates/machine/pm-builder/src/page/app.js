// The PM Package Builder's page. Plain JavaScript, no build step and nothing fetched from the
// network: everything comes from the Builder's own server, whose JSON API holds the spec being
// edited. Every edit is sent at once and the server answers with the song worked out again, so
// problems and the score shown are always the current ones.
"use strict";

const NOTE_NAMES = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
const DRUM_CHANNEL = 9;
const FIX_KINDS = {
  ignore_bank_select: "Ignore bank select",
  mute_channel: "Mute channel",
  force_program: "Force program",
  recentre_bend: "Recenter pitch bend", // KaraokeMachine's wire name
};
const POLL_MS = 250;

const ui = {
  app: null, // the server's state: spec, songs, programs, audio problem
  view: null, // the song open in the editor
  selected: null, // its number
  mute: [], // per part, then the unassigned notes
  solo: null, // the part soloed, by position (the last is the unassigned notes)
  play: { song: null, position_ms: 0, playing: false, error: null },
  seeking: false,
  open: {}, // per part: which inline form or table is open
};

// ---------------------------------------------------------------- helpers

const $ = (id) => document.getElementById(id);

/** An element with attributes (`on…` are listeners) and children (strings become text). */
function h(tag, attrs, ...children) {
  const el = document.createElement(tag);
  for (const [k, v] of Object.entries(attrs || {})) {
    if (v === undefined || v === null || v === false) continue;
    if (k.startsWith("on")) el.addEventListener(k.slice(2), v);
    else if (k === "value") el.value = v;
    else if (k === "checked" || k === "selected" || k === "disabled") el[k] = !!v;
    else el.setAttribute(k, v === true ? "" : v);
  }
  for (const c of children.flat()) {
    if (c === null || c === undefined || c === false) continue;
    el.append(c instanceof Node ? c : document.createTextNode(String(c)));
  }
  return el;
}

async function api(method, url, body) {
  const response = await fetch(url, {
    method,
    headers: { "content-type": "application/json" },
    body: body === undefined ? undefined : JSON.stringify(body),
  });
  const text = await response.text();
  const data = text ? JSON.parse(text) : null;
  if (!response.ok) {
    const error = new Error((data && data.error) || response.statusText);
    error.reasons = data && data.reasons;
    throw error;
  }
  return data;
}

function showError(error) {
  const box = $("error");
  if (!error) {
    box.hidden = true;
    return;
  }
  box.textContent = error.message || String(error);
  box.hidden = false;
}

/** Runs an action, showing its failure at the top of the page. */
async function attempt(action) {
  try {
    const result = await action();
    showError(null);
    return result;
  } catch (error) {
    showError(error);
    return undefined;
  }
}

const noteName = (key) => `${NOTE_NAMES[key % 12]}${Math.floor(key / 12) - 1}`;
const keyLabel = (key) => `${noteName(key)} (${key})`;

function clock(ms) {
  const s = Math.floor(ms / 1000);
  return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}`;
}

const programName = (p) => (p === null || p === undefined ? "none (drums)" : `${p} ${ui.app.programs[p]}`);

function programSelect(value, onchange, allowNone) {
  const select = h("select", { class: "program", onchange: () => onchange(select.value === "" ? null : Number(select.value)) });
  if (allowNone) select.append(h("option", { value: "", selected: value === null || value === undefined }, "none (drums)"));
  ui.app.programs.forEach((name, i) => select.append(h("option", { value: i, selected: value === i }, `${i} ${name}`)));
  return select;
}

function channelSelect(value, onchange) {
  const select = h("select", { onchange: () => onchange(Number(select.value)) });
  for (let c = 0; c < 16; c++) select.append(h("option", { value: c, selected: value === c }, c === DRUM_CHANNEL ? `${c} (drums)` : String(c)));
  return select;
}

/** Keeps the focused control focused across a redraw, by its `data-focus` key. */
function keepingFocus(draw) {
  const active = document.activeElement;
  const key = active && active.dataset ? active.dataset.focus : null;
  draw();
  if (key) {
    const again = document.querySelector(`[data-focus="${CSS.escape(key)}"]`);
    if (again) again.focus();
  }
}

// ---------------------------------------------------------------- the whole page

async function refresh() {
  ui.app = await api("GET", "/api/state");
  drawFrame();
}

function drawFrame() {
  const app = ui.app;
  const open = !!app.spec_path;
  $("start").hidden = open;
  $("work").hidden = !open;
  $("save").hidden = !open;
  $("close").hidden = !open;
  $("unsaved").hidden = !app.dirty;
  $("spec-name").textContent = app.spec_path || "";
  const name = open ? app.spec_path.split(/[\\/]/).pop() : null;
  document.title = `${app.dirty ? "● " : ""}${name ? name + " — " : ""}PM Package Builder`;
  for (const button of document.querySelectorAll(".browse")) button.hidden = !app.dialogs;
  const audio = $("audio-notice");
  audio.hidden = !app.audio_problem && !app.audio_notice;
  audio.textContent = app.audio_problem
    ? `Test play is off: ${app.audio_problem}`
    : app.audio_notice || "";
  if (!open) return;
  drawPackage();
  drawSongs();
  const out = $("build-out");
  out.placeholder = app.default_out || "";
}

function drawPackage() {
  const form = $("package-form");
  const meta = ui.app.package;
  for (const field of ["id", "name", "version", "publisher"]) {
    const input = form.elements[field];
    if (document.activeElement !== input) input.value = meta[field] || "";
  }
  const problems = $("spec-problems");
  problems.replaceChildren(...ui.app.problems.map((p) => h("li", {}, p)));
}

function drawSongs() {
  const body = $("songs").tBodies[0];
  body.replaceChildren(
    ...ui.app.songs.map((song) =>
      h(
        "tr",
        {
          class: song.number === ui.selected ? "selected" : null,
          tabindex: 0,
          "data-song": song.number,
          "aria-selected": song.number === ui.selected ? "true" : "false",
          "aria-keyshortcuts": "Alt+ArrowUp Alt+ArrowDown",
          title: "Alt+Up and Alt+Down move the song in the list",
          onclick: () => selectSong(song.number),
          onkeydown: (e) => songKey(e, song.number),
        },
        h("td", { class: "num" }, song.number),
        h("td", {}, song.title, song.artist ? h("div", { class: "dim" }, song.artist) : null),
        h("td", { class: "num" }, song.parts),
        h("td", { class: "num" }, song.value === null ? "–" : song.value),
        h(
          "td",
          { class: song.problems.length ? "bad" : "good", title: song.problems.join("\n") },
          song.problems.length ? `${song.problems.length} problem${song.problems.length > 1 ? "s" : ""}` : "ok",
        ),
      ),
    ),
  );
  const at = ui.app.songs.findIndex((s) => s.number === ui.selected);
  $("song-up").disabled = at <= 0;
  $("song-down").disabled = at < 0 || at === ui.app.songs.length - 1;
}

/** Keys on a row of the songs list: Enter or Space opens it, the arrows go to the next row, and
 * Alt with an arrow moves the song itself. */
function songKey(e, number) {
  const rows = [...$("songs").tBodies[0].rows];
  const at = rows.findIndex((r) => Number(r.dataset.song) === number);
  if (e.key === "Enter" || e.key === " ") {
    e.preventDefault();
    selectSong(number);
  } else if ((e.key === "ArrowUp" || e.key === "ArrowDown") && e.altKey) {
    e.preventDefault();
    moveSong(number, e.key === "ArrowUp" ? -1 : 1);
  } else if (e.key === "ArrowUp" || e.key === "ArrowDown") {
    e.preventDefault();
    const next = rows[at + (e.key === "ArrowUp" ? -1 : 1)];
    if (next) next.focus();
  }
}

/** Moves a song `by` places in the list, keeping the keyboard on its row. */
async function moveSong(number, by) {
  await attempt(async () => {
    await api("POST", `/api/songs/${number}/move`, { by });
    await refresh();
    focusSong(number);
  });
}

function focusSong(number) {
  const row = document.querySelector(`#songs tr[data-song="${number}"]`);
  if (row) row.focus();
}

async function renumber() {
  if (!confirm("Number the songs 1, 2, 3… in the order they are listed?")) return;
  await attempt(async () => {
    const done = await api("POST", "/api/renumber");
    const moved = done.numbers.find(([old]) => old === ui.selected);
    await refresh();
    if (moved) await selectSong(moved[1]);
  });
}

// ---------------------------------------------------------------- start screen and file pickers

/** A folder field that lists the songs in it, with a checkbox each. `picked()` gives the paths. */
function picker(container) {
  const folder = h("input", { placeholder: "C:\\songs", "aria-label": "Folder" });
  const list = h("div", { class: "picker-list", hidden: true });
  const count = h("span", { class: "dim" });
  const boxes = () => [...list.querySelectorAll("input[type=checkbox]")];
  const update = () => {
    const n = boxes().filter((b) => b.checked).length;
    count.textContent = `${n} of ${boxes().length} picked`;
  };
  const show = (listing) => {
    list.replaceChildren(
      ...listing.files.map((file) =>
        h("label", {}, h("input", { type: "checkbox", value: file, checked: true, onchange: update }), file),
      ),
    );
    if (listing.truncated) list.append(h("p", { class: "dim" }, "Only the first files are listed."));
    if (!listing.files.length) list.append(h("p", { class: "dim" }, "No .mid, .midi or .kar files here."));
    list.hidden = false;
    update();
  };
  const listFolder = () => attempt(async () => show(await api("POST", "/api/folder", { path: folder.value })));
  const browseFolder = () =>
    attempt(async () => {
      const path = await pickPath("folder", folder.value);
      if (path === null) return;
      folder.value = path;
      show(await api("POST", "/api/folder", { path }));
    });
  const browseFiles = () =>
    attempt(async () => {
      const picked = await api("POST", "/api/dialog", { ask: "songs", start: folder.value || null });
      if (picked.paths.length) show({ files: picked.paths, truncated: false });
    });
  folder.addEventListener("keydown", (e) => {
    if (e.key === "Enter") {
      e.preventDefault();
      listFolder();
    }
  });
  const all = (on) => () => {
    boxes().forEach((b) => (b.checked = on));
    update();
  };
  container.replaceChildren(
    h("div", { class: "row" },
      h("label", { class: "grow" }, "Songs folder", folder),
      browseButton(browseFolder, "Pick the folder in a dialog and list its songs"),
      h("button", { type: "button", onclick: listFolder }, "List songs"),
      h("button", { type: "button", class: "browse", hidden: true, onclick: browseFiles, title: "Pick song files in a dialog" }, "Pick files…"),
      h("button", { type: "button", onclick: all(true) }, "All"),
      h("button", { type: "button", onclick: all(false) }, "None"),
      count),
    list,
  );
  return {
    picked: () => boxes().filter((b) => b.checked).map((b) => b.value),
    clear: () => {
      list.replaceChildren();
      list.hidden = true;
      count.textContent = "";
    },
  };
}

// ---------------------------------------------------------------- native file dialogs

/** A "Browse…" button, shown only when the Builder has native dialogs (in its own window). */
function browseButton(onclick, title) {
  return h("button", { type: "button", class: "browse", hidden: true, onclick, title }, "Browse…");
}

/** Asks the server for a dialog; the path picked, or null if it was canceled. */
async function pickPath(ask, start) {
  const picked = await api("POST", "/api/dialog", { ask, start: start || null });
  return picked.paths.length ? picked.paths[0] : null;
}

/** A Browse button that fills `input` from a dialog, then calls `then` if given. */
function browseInto(input, ask, title, then) {
  const button = browseButton(() =>
    attempt(async () => {
      const path = await pickPath(ask, input.value || input.placeholder);
      if (path === null) return;
      input.value = path;
      if (then) await then();
    }), title);
  input.closest("label").after(button);
}

function setUpStart() {
  const openSpec = () =>
    attempt(async () => {
      await api("POST", "/api/open", { path: $("open-path").value });
      ui.selected = null;
      await refresh();
      if (ui.app.songs.length) await selectSong(ui.app.songs[0].number);
    });
  $("open-form").addEventListener("submit", (e) => {
    e.preventDefault();
    openSpec();
  });
  browseInto($("open-path"), "open_spec", "Pick the spec in a dialog and open it", openSpec);
  browseInto($("new-spec"), "save_spec", "Pick where to save the spec in a dialog");
  const newPicker = picker($("new-picker"));
  $("new-form").addEventListener("submit", (e) => {
    e.preventDefault();
    attempt(async () => {
      const created = await api("POST", "/api/new", { spec: $("new-spec").value, files: newPicker.picked() });
      ui.selected = null;
      await refresh();
      if (ui.app.songs.length) await selectSong(ui.app.songs[0].number);
      if (created.skipped.length) showError(new Error(`Left out:\n${created.skipped.join("\n")}`));
    });
  });
}

function setUpWork() {
  $("save").addEventListener("click", save);
  document.addEventListener("keydown", (e) => {
    if ((e.ctrlKey || e.metaKey) && e.key === "s") {
      e.preventDefault();
      if (ui.app && ui.app.spec_path) save();
    } else if (e.key === " " && !isTyping(e.target) && ui.view) {
      e.preventDefault();
      togglePlay();
    }
  });
  $("close").addEventListener("click", () => {
    if (ui.app.dirty && !confirm("The spec has unsaved changes. Close it anyway?")) return;
    attempt(async () => {
      await api("POST", "/api/close");
      ui.selected = null;
      ui.view = null;
      drawEditor();
      await refresh();
    });
  });
  $("package-form").addEventListener("change", () => {
    const form = $("package-form");
    const meta = {
      id: form.elements.id.value.trim(),
      name: form.elements.name.value.trim(),
      version: form.elements.version.value.trim(),
    };
    const publisher = form.elements.publisher.value.trim();
    if (publisher) meta.publisher = publisher;
    if (ui.app.package.created) meta.created = ui.app.package.created;
    attempt(async () => {
      await api("PUT", "/api/package", meta);
      await refresh();
    });
  });
  $("song-up").addEventListener("click", () => ui.selected !== null && moveSong(ui.selected, -1));
  $("song-down").addEventListener("click", () => ui.selected !== null && moveSong(ui.selected, 1));
  $("renumber").addEventListener("click", renumber);
  const addPicker = picker($("add-picker"));
  $("add-button").addEventListener("click", () =>
    attempt(async () => {
      const added = await api("POST", "/api/songs", { paths: addPicker.picked() });
      addPicker.clear();
      await refresh();
      if (added.skipped.length) showError(new Error(`Left out:\n${added.skipped.join("\n")}`));
    }),
  );
  browseInto($("build-out"), "save_package", "Pick where to write the package in a dialog");
  $("build-form").addEventListener("submit", (e) => {
    e.preventDefault();
    build();
  });
}

const isTyping = (el) => el && (el.tagName === "INPUT" || el.tagName === "SELECT" || el.tagName === "TEXTAREA" || el.isContentEditable);

async function save() {
  await attempt(async () => {
    await api("POST", "/api/save");
    await refresh();
  });
}

async function build() {
  const result = $("build-result");
  result.replaceChildren(h("p", { class: "dim" }, "Building…"));
  try {
    const out = $("build-out").value.trim();
    const built = await api("POST", "/api/build", out ? { out } : {});
    result.replaceChildren(h("p", { class: "good" }, `Built ${built.songs} song${built.songs === 1 ? "" : "s"} into `, h("span", { class: "path" }, built.path)));
  } catch (error) {
    result.replaceChildren(
      h("p", { class: "bad" }, `${error.message}:`),
      h("ul", { class: "problems" }, ...(error.reasons || []).map((r) => h("li", {}, r))),
    );
  }
}

// Asked by the window when it is closed with unsaved changes.
window.pmConfirmClose = function () {
  if (confirm("The spec has unsaved changes. Quit without saving?")) api("POST", "/api/quit");
};

window.addEventListener("beforeunload", (e) => {
  if (ui.app && ui.app.dirty) {
    e.preventDefault();
    e.returnValue = "";
  }
});

// ---------------------------------------------------------------- the song editor

async function selectSong(number) {
  await attempt(async () => {
    ui.view = await api("GET", `/api/songs/${number}`);
    ui.selected = number;
    ui.open = {};
    resetMutes();
    drawSongs();
    drawEditor();
  });
}

/** Sends an edited song, then shows the song as the server worked it out. */
async function putSong(edit) {
  const song = structuredClone(ui.view.song);
  edit(song);
  await attempt(async () => {
    const view = await api("PUT", `/api/songs/${ui.selected}`, song);
    const parts = ui.view.song.parts.length;
    ui.view = view;
    ui.selected = view.song.number;
    if (parts !== view.song.parts.length) resetMutes();
    keepingFocus(drawEditor);
    await refresh();
  });
}

async function partOp(op) {
  await attempt(async () => {
    ui.view = await api("POST", `/api/songs/${ui.selected}/parts`, op);
    ui.open = {};
    resetMutes();
    drawEditor();
    await refresh();
  });
}

function drawEditor() {
  const editor = $("editor");
  const view = ui.view;
  if (!view) {
    editor.replaceChildren(h("p", { class: "hint" }, "Pick a song from the list."));
    return;
  }
  const song = view.song;
  editor.replaceChildren(
    h("div", { class: "song-head" },
      h("h2", {}, `${song.number}. ${song.title}`),
      h("span", { class: "grow" }),
      h("button", {
        type: "button",
        class: "danger",
        onclick: () => {
          if (!confirm(`Remove song ${song.number} (${song.title}) from the spec?`)) return;
          attempt(async () => {
            await api("DELETE", `/api/songs/${song.number}`);
            ui.view = null;
            ui.selected = null;
            drawEditor();
            await refresh();
          });
        },
      }, "Remove song")),
    h("div", { class: "path" }, view.midi_path),
    drawTransport(),
    drawFields(song),
    drawProblems(view),
    drawParts(view),
    h("div", { class: "columns" }, drawScore(view), drawFixes(view)),
    drawChannels(view),
  );
}

function drawFields(song) {
  const text = (key, label, value, apply, attrs) =>
    h("label", {}, label,
      h("input", {
        ...attrs,
        "data-focus": key,
        value: value === undefined || value === null ? "" : value,
        onchange: (e) => putSong((s) => apply(s, e.target.value)),
      }));
  const rating = (song.suitability && typeof song.suitability.rating === "number") ? song.suitability.rating : null;
  const ratingSelect = h("select", {
    "data-focus": "rating",
    onchange: (e) =>
      putSong((s) => {
        const v = e.target.value === "" ? null : Number(e.target.value);
        s.suitability = s.suitability || {};
        if (v === null) delete s.suitability.rating;
        else s.suitability.rating = v;
        if (!Object.keys(s.suitability).length) delete s.suitability;
      }),
  }, h("option", { value: "", selected: rating === null }, "not rated"));
  for (let i = 0; i <= 10; i++) ratingSelect.append(h("option", { value: i, selected: rating === i }, String(i)));
  const optional = (v) => (v.trim() ? v.trim() : undefined);
  return h("div", { class: "fields" },
    text("number", "Number", song.number, (s, v) => (s.number = Number(v)), { type: "number", min: 1, required: true }),
    text("title", "Title", song.title, (s, v) => (s.title = v.trim())),
    text("artist", "Artist", song.artist, (s, v) => (s.artist = optional(v))),
    text("language", "Language", song.language, (s, v) => (s.language = optional(v)), { placeholder: "en" }),
    text("lyrics_encoding", "Lyrics encoding", song.lyrics_encoding, (s, v) => (s.lyrics_encoding = optional(v)), { placeholder: "detected", title: "Only for words that show garbled: windows-1252, windows-1251, Shift_JIS..." }),
    text("tags", "Tags", (song.tags || []).join(", "), (s, v) => (s.tags = v.split(",").map((t) => t.trim()).filter(Boolean)), { placeholder: "rock, 80s" }),
    text("transpose", "Transpose", song.default_transpose || 0, (s, v) => (s.default_transpose = Math.max(-24, Math.min(24, Number(v) || 0))), { type: "number", min: -24, max: 24, title: "Semitones, applied to every melodic note when the song plays" }),
    h("label", { title: "How cleanly its parts separate, 0–10; part of the suitability" }, "Rating", ratingSelect),
  );
}

function drawProblems(view) {
  if (!view.problems.length) return h("p", { class: "ok-line" }, "No problems: the song can be packaged.");
  return h("div", {}, h("h3", { class: "bad" }, "Problems"), h("ul", { class: "problems" }, ...view.problems.map((p) => h("li", {}, p))));
}

function drawScore(view) {
  const s = view.suitability;
  if (!s) return h("div", {}, h("h3", {}, "Suitability"), h("p", { class: "dim" }, "Not scored: the file does not read."));
  const b = s.breakdown;
  const row = (label, value, hint) => h("tr", { title: hint }, h("td", {}, label), h("td", { class: "num" }, value === undefined || value === null ? "–" : `${value} / 2`));
  return h("div", {},
    h("h3", {}, "Suitability"),
    h("div", { class: "score" }, `${s.value}`, h("span", { class: "dim" }, " / 10")),
    h("table", { class: "breakdown" },
      row("Arrangement", b.arrangement, "Enough instrument channels; long and busy enough"),
      row("One instrument per channel", b.channels, "No channel plays in more than one GM family"),
      row("Selectors needed", b.selectors, "Parts that are whole channels score higher"),
      row("Playable range", b.range, "Each part fits its instrument's keys and polyphony"),
      row("Curator's rating", b.curator, "Your rating, 0–10, halved")),
    s.warnings.length ? h("ul", { class: "warnings" }, ...s.warnings.map((w) => h("li", {}, w.message))) : null,
  );
}

// ---------------------------------------------------------------- parts

function drawParts(view) {
  const song = view.song;
  const rows = [];
  song.parts.forEach((part, i) => {
    const info = view.parts[i] || { notes: 0, tracks: [], channels: [], keys: null };
    rows.push(h("tr", {},
      h("td", { class: "num" }, i + 1),
      h("td", {}, soloMute(i)),
      h("td", { class: "inline-form" },
        h("input", {
          class: "name",
          "data-focus": `part-name-${i}`,
          value: part.name,
          "aria-label": `Name of part ${i + 1}`,
          onchange: (e) => putSong((s) => (s.parts[i].name = e.target.value.trim() || s.parts[i].name)),
        }),
        programSelect(part.program, (p) => putSong((s) => {
          if (p === null) delete s.parts[i].program;
          else s.parts[i].program = p;
        }), true)),
      h("td", { class: "num" }, info.notes),
      h("td", { class: "nowrap" }, info.keys ? `${noteName(info.keys[0])}–${noteName(info.keys[1])}` : "–"),
      h("td", {}, info.channels.join(", ") || "–"),
      h("td", {}, info.tracks.join(", ") || "–"),
      h("td", {}, partActions(i, song.parts.length)),
    ));
    const open = ui.open[i];
    if (open) rows.push(h("tr", { class: "sub" }, h("td", {}), h("td", { colspan: 7 }, openForm(i, open, info))));
  });
  const n = song.parts.length;
  rows.push(h("tr", { class: "unassigned" },
    h("td", {}),
    h("td", {}, soloMute(n)),
    h("td", {}, "Unassigned notes"),
    h("td", { class: "num" }, view.unassigned),
    h("td", { colspan: 4 }, "Notes in no part; they always sound in PianoMachine")));

  const channel = { value: firstFreeChannel(view) };
  return h("div", { class: "parts" },
    h("h3", {}, "Parts"),
    h("table", {},
      h("thead", {}, h("tr", {}, h("th", {}, "#"), h("th", {}, "Test"), h("th", {}, "Name and program"), h("th", { class: "num" }, "Notes"), h("th", {}, "Keys"), h("th", {}, "Channels"), h("th", {}, "Tracks"), h("th", {}, ""))),
      h("tbody", {}, ...rows)),
    h("div", { class: "row" },
      h("label", { class: "inline" }, "Channel", channelSelect(channel.value, (c) => (channel.value = c))),
      h("button", { type: "button", onclick: () => partOp({ op: "add", channel: channel.value }) }, "Add part"),
      h("span", { class: "grow" }),
      h("button", {
        type: "button",
        title: "Replace every part with the suggested ones",
        onclick: () => {
          if (confirm("Replace every part with the suggested ones?")) partOp({ op: "resuggest" });
        },
      }, "Re-suggest parts")),
  );
}

function firstFreeChannel(view) {
  const row = view.channels.find((c) => c.parts.some(([part]) => part === null));
  return row ? row.channel : 0;
}

function partActions(i, count) {
  const toggle = (what) => () => {
    ui.open = ui.open[i] === what ? {} : { [i]: what };
    drawEditor();
  };
  const merge = h("select", {
    "aria-label": "Merge into another part",
    onchange: (e) => {
      if (e.target.value !== "") partOp({ op: "merge", into: Number(e.target.value), from: i });
    },
  }, h("option", { value: "" }, "Merge into…"));
  for (let j = 0; j < count; j++) if (j !== i) merge.append(h("option", { value: j }, `${j + 1}. ${ui.view.song.parts[j].name}`));
  return h("div", { class: "inline-form" },
    h("button", { type: "button", class: "small", onclick: toggle("selectors") }, "Selectors"),
    h("button", { type: "button", class: "small", onclick: toggle("key") }, "Split by key"),
    h("button", { type: "button", class: "small", onclick: toggle("time") }, "Split by time"),
    h("button", { type: "button", class: "small", onclick: () => partOp({ op: "split_track", part: i }) }, "Split by track"),
    count > 1 ? merge : null,
    h("button", { type: "button", class: "small danger", onclick: () => partOp({ op: "delete", part: i }) }, "Delete"));
}

function openForm(i, what, info) {
  if (what === "selectors") return selectorTable(i);
  if (what === "key") {
    const middle = info.keys ? Math.round((info.keys[0] + info.keys[1] + 1) / 2) : 60;
    const input = h("input", { type: "number", min: 1, max: 127, value: middle, "data-focus": `split-key-${i}` });
    const label = h("span", { class: "dim" }, keyLabel(middle));
    input.addEventListener("input", () => (label.textContent = keyLabel(Number(input.value) || 0)));
    const go = () => partOp({ op: "split_key", part: i, key: Number(input.value) });
    input.addEventListener("keydown", (e) => e.key === "Enter" && go());
    setTimeout(() => input.focus());
    return h("div", { class: "inline-form" }, "Keys below", input, label, "go to one part, the rest to another.", h("button", { type: "button", onclick: go }, "Split"));
  }
  if (what === "time") {
    const at = ui.play.song === ui.selected ? ui.play.position_ms / 1000 : 0;
    const input = h("input", { type: "number", min: 0, step: "0.1", value: at.toFixed(1), "data-focus": `split-time-${i}` });
    const go = () => partOp({ op: "split_time", part: i, ms: Math.round(Number(input.value) * 1000) });
    input.addEventListener("keydown", (e) => e.key === "Enter" && go());
    setTimeout(() => input.focus());
    return h("div", { class: "inline-form" }, "Notes starting before", input, "seconds go to one part, the rest to another (the play position is filled in).", h("button", { type: "button", onclick: go }, "Split"));
  }
  return null;
}

function selectorTable(i) {
  const part = ui.view.song.parts[i];
  const edit = (j, apply) => (e) => putSong((s) => apply(s.parts[i].selectors[j], e.target.value.trim()));
  const num = (v) => (v === "" ? null : Number(v));
  const range = (key, which) => (sel, v) => {
    const cur = sel[key] || (key === "keys" ? [0, 127] : [0, Math.max(1, ui.view.duration_ms + 1)]);
    const n = num(v);
    if (n === null) {
      delete sel[key];
      return;
    }
    cur[which] = n;
    sel[key] = cur;
  };
  const labels = { channel: "Channel", track: "Track", lo: "Lowest key", hi: "Highest key", from: "From ms", to: "To ms" };
  const field = (j, key, value, apply, title) =>
    h("input", {
      type: "number",
      min: 0,
      value: value === undefined || value === null ? "" : value,
      placeholder: "any",
      title,
      "aria-label": `${labels[key]}, selector ${j + 1}`,
      "data-focus": `sel-${i}-${j}-${key}`,
      onchange: edit(j, apply),
    });
  return h("div", {},
    h("table", { class: "selectors" },
      h("thead", {}, h("tr", {}, h("th", {}, "Channel"), h("th", {}, "Track"), h("th", {}, "Lowest key"), h("th", {}, "Highest key"), h("th", {}, "From ms"), h("th", {}, "To ms"), h("th", {}))),
      h("tbody", {}, ...part.selectors.map((sel, j) => h("tr", {},
        h("td", {}, field(j, "channel", sel.channel, (s, v) => (s.channel = Math.max(0, Math.min(15, Number(v) || 0))), "0–15; 9 is drums")),
        h("td", {}, field(j, "track", sel.track, (s, v) => {
          if (num(v) === null) delete s.track;
          else s.track = num(v);
        }, "Empty for every track")),
        h("td", {}, field(j, "lo", sel.keys && sel.keys[0], range("keys", 0), "0–127; empty for every key")),
        h("td", {}, field(j, "hi", sel.keys && sel.keys[1], range("keys", 1), "0–127")),
        h("td", {}, field(j, "from", sel.time_ms && sel.time_ms[0], range("time_ms", 0), "By the note's start; empty for the whole song")),
        h("td", {}, field(j, "to", sel.time_ms && sel.time_ms[1], range("time_ms", 1), "Exclusive")),
        h("td", {}, h("button", { type: "button", class: "small danger", onclick: () => putSong((s) => s.parts[i].selectors.splice(j, 1)) }, "Remove")),
      )))),
    h("button", { type: "button", class: "small", onclick: () => putSong((s) => s.parts[i].selectors.push({ channel: (part.selectors[0] || { channel: 0 }).channel })) }, "Add selector"));
}

// ---------------------------------------------------------------- test play

function resetMutes() {
  const n = ui.view ? ui.view.song.parts.length + 1 : 0;
  ui.mute = new Array(n).fill(false);
  ui.solo = null;
  sendMutes();
}

function sendMutes() {
  if (!ui.app || ui.app.audio_problem || !ui.view) return;
  const muted = ui.mute.map((m, i) => (ui.solo === null ? m : i !== ui.solo));
  api("POST", "/api/play/mutes", { muted }).catch(showError);
}

function partLabel(i) {
  const part = ui.view.song.parts[i];
  return part ? `part ${i + 1}, ${part.name}` : "unassigned notes";
}

function soloMute(i) {
  const solo = h("button", {
    type: "button",
    class: `small${ui.solo === i ? " on" : ""}`,
    "aria-pressed": ui.solo === i ? "true" : "false",
    "aria-label": `Solo ${partLabel(i)}`,
    title: "Hear only this part",
    onclick: () => {
      ui.solo = ui.solo === i ? null : i;
      sendMutes();
      drawEditor();
    },
  }, "Solo");
  const mute = h("button", {
    type: "button",
    class: `small${ui.mute[i] ? " on" : ""}`,
    "aria-pressed": ui.mute[i] ? "true" : "false",
    "aria-label": `Mute ${partLabel(i)}`,
    title: "Silence this part",
    onclick: () => {
      ui.mute[i] = !ui.mute[i];
      sendMutes();
      drawEditor();
    },
  }, "Mute");
  return h("div", { class: "inline-form" }, solo, mute);
}

function drawTransport() {
  const off = !!ui.app.audio_problem;
  const mine = ui.play.song === ui.selected;
  const playing = mine && ui.play.playing;
  const position = mine ? ui.play.position_ms : 0;
  const duration = ui.view.duration_ms;
  const seek = h("input", {
    id: "seek",
    type: "range",
    min: 0,
    max: Math.max(1, duration),
    step: 100,
    value: position,
    disabled: off || !mine,
    "aria-label": "Position",
    oninput: () => (ui.seeking = true),
    onchange: (e) => {
      ui.seeking = false;
      attempt(() => api("POST", "/api/play", { action: "seek", ms: Number(e.target.value) }));
    },
  });
  const error = mine || ui.play.error ? ui.play.error : null;
  return h("div", { class: "transport" },
    h("button", { id: "play", type: "button", class: "primary", disabled: off, onclick: togglePlay, "aria-keyshortcuts": "Space", title: "Play or pause (Space)" }, playing ? "Pause" : "Play"),
    seek,
    h("span", { id: "time", class: "time" }, `${clock(position)} / ${clock(duration)}`),
    h("span", { id: "play-error", class: "bad" }, off ? "" : error || ""),
  );
}

function togglePlay() {
  if (!ui.view || ui.app.audio_problem) return;
  const playing = ui.play.song === ui.selected && ui.play.playing;
  attempt(async () => {
    const body = playing ? { action: "pause" } : { action: "play", number: ui.selected };
    ui.play = await api("POST", "/api/play", body);
    if (!playing) sendMutes();
    drawTransportState();
  }).then(() => drawTransportState());
}

/** Updates the transport in place, without redrawing the editor. */
function drawTransportState() {
  if (!ui.view || !$("play")) return;
  const mine = ui.play.song === ui.selected;
  const position = mine ? ui.play.position_ms : 0;
  $("play").textContent = mine && ui.play.playing ? "Pause" : "Play";
  const seek = $("seek");
  seek.disabled = !!ui.app.audio_problem || !mine;
  if (!ui.seeking) seek.value = position;
  $("time").textContent = `${clock(ui.seeking ? Number(seek.value) : position)} / ${clock(ui.view.duration_ms)}`;
  $("play-error").textContent = ui.app.audio_problem ? "" : ui.play.error || "";
}

async function poll() {
  if (ui.app && !ui.app.audio_problem && ui.view) {
    try {
      ui.play = await api("GET", "/api/play");
      drawTransportState();
    } catch (_) {
      // The server is gone or busy; the next poll tries again.
    }
  }
  setTimeout(poll, POLL_MS);
}

// ---------------------------------------------------------------- fixes and channels

function drawFixes(view) {
  const song = view.song;
  const automatic = view.automatic_fixes.map((f) => JSON.stringify(f));
  const rows = (song.fixes || []).map((fix, i) => {
    const known = FIX_KINDS[fix.fix];
    return h("div", { class: "fix-row" },
      known ? `${known}, channel ${fix.channel}` : `Unknown fix ${JSON.stringify(fix)} (kept, not applied)`,
      fix.fix === "force_program" ? ` to ${programName(fix.program)}` : null,
      automatic.includes(JSON.stringify(fix)) ? h("span", { class: "tag" }, "automatic") : null,
      h("button", { type: "button", class: "small danger", onclick: () => putSong((s) => s.fixes.splice(i, 1)) }, "Remove"));
  });
  const present = (song.fixes || []).map((f) => JSON.stringify(f));
  const missing = view.automatic_fixes.filter((f) => !present.includes(JSON.stringify(f)));

  const form = { fix: "mute_channel", channel: 0, program: 0 };
  const program = programSelect(0, (p) => (form.program = p), false);
  program.hidden = true;
  const kind = h("select", {
    onchange: (e) => {
      form.fix = e.target.value;
      program.hidden = form.fix !== "force_program";
    },
  }, ...Object.entries(FIX_KINDS).map(([k, label]) => h("option", { value: k, selected: k === form.fix }, label)));
  const add = () => putSong((s) => {
    const fix = { fix: form.fix, channel: form.channel };
    if (form.fix === "force_program") fix.program = form.program;
    s.fixes = [...(s.fixes || []), fix];
  });
  return h("div", {},
    h("h3", {}, "Fixes"),
    h("p", { class: "hint" }, "Corrections applied when the song plays; the file itself ships unchanged."),
    rows.length ? rows : h("p", { class: "dim" }, "None."),
    ...missing.map((fix) => h("div", { class: "fix-row" },
      h("span", { class: "dim" }, `Suggested: ${FIX_KINDS[fix.fix] || fix.fix}, channel ${fix.channel}`),
      h("button", { type: "button", class: "small", onclick: () => putSong((s) => (s.fixes = [...(s.fixes || []), fix])) }, "Add"))),
    h("div", { class: "fix-row" }, kind, h("label", { class: "inline" }, "channel", channelSelect(0, (c) => (form.channel = c))), program, h("button", { type: "button", onclick: add }, "Add fix")),
  );
}

function drawChannels(view) {
  const parts = view.song.parts;
  return h("div", {},
    h("h3", {}, "Channels"),
    h("table", {},
      h("thead", {}, h("tr", {},
        h("th", { class: "num" }, "Ch"), h("th", { class: "num" }, "Track"), h("th", { class: "num" }, "Notes"),
        h("th", {}, "Keys"), h("th", { class: "num", title: "The most notes sounding at once" }, "Poly"),
        h("th", {}, "Programs"), h("th", {}, "Parts"))),
      h("tbody", {}, ...view.channels.map((c) => h("tr", {},
        h("td", { class: "num" }, c.channel, c.drums ? h("span", { class: "tag" }, "drums") : null),
        h("td", { class: "num" }, c.track),
        h("td", { class: "num" }, c.notes),
        h("td", {}, `${noteName(c.keys[0])}–${noteName(c.keys[1])}`),
        h("td", { class: "num" }, c.polyphony),
        h("td", {}, c.drums ? "–" : c.programs.length ? c.programs.map((p) => h("div", {}, `${programName(p.program)} at ${clock(p.time_ms)}`)) : h("span", { class: "dim" }, "none (0 by default)")),
        h("td", {}, c.parts.map(([part, n]) => h("div", { class: part === null ? "bad" : null }, part === null ? `no part: ${n}` : `${parts[part] ? parts[part].name : part + 1}: ${n}`))),
      )))));
}

// ---------------------------------------------------------------- start

async function start() {
  setUpStart();
  setUpWork();
  await attempt(async () => {
    await refresh();
    if (ui.app.spec_path && ui.app.songs.length) await selectSong(ui.app.songs[0].number);
  });
  poll();
}

start();
