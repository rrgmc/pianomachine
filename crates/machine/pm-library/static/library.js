// The song library's page: one client of its routes, and nothing more.
//
// It reads the summary (/library/v1/admin/summary) and the packages (/api/v1/packages), and
// changes them only through the routes listed in docs/architecture/library.md. Every word is the
// page's catalog's (the JSON in #words, said with t and its key).
(() => {
  "use strict";

  const WORDS = JSON.parse(document.getElementById("words").textContent || "{}");
  const t = (key) => (key in WORDS ? WORDS[key] : key);
  // A sentence with its blanks filled: `%name%` in the catalog, which Fluent leaves as written.
  const say = (key, values) =>
    t(key).replace(/%(\w+)%/g, (_, name) => (name in values ? values[name] : ""));
  const $ = (id) => document.getElementById(id);

  // The tab shown, kept in the address so a reload comes back to it, else as last left.
  const TABS = ["library", "songs"];
  let tab = location.hash.slice(1);
  if (!TABS.includes(tab)) tab = localStorage.getItem("pm-library-tab") || "library";
  if (!TABS.includes(tab)) tab = "library";
  let asked = false; // whether the hold-to-confirm of a removal is waiting, by package id

  // What a refusal says: the library's own sentence when it gave one, else the page's for its code.
  function refusal(status, body) {
    const code = body && body.error ? body.error : status === 0 ? "unavailable" : "internal";
    if (code === "rejected" && body.message) return body.message;
    const key = "error-" + code.replace(/_/g, "-");
    return key in WORDS ? WORDS[key] : t("error-internal");
  }

  // Sends a request; resolves with its JSON (or null), or rejects with the sentence that says why
  // not. A 401 shows the code's form: no code, or one out of date, a password chosen since.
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
      response = await fetch(path, options);
    } catch (_) {
      throw new Error(t("js-unreachable"));
    }
    let answer = null;
    if ((response.headers.get("Content-Type") || "").includes("json")) {
      try {
        answer = await response.json();
      } catch (_) {
        answer = null;
      }
    }
    if (response.status === 401) showLogin();
    if (!response.ok) throw new Error(refusal(response.status, answer));
    return answer;
  }

  function toast(text, bad) {
    if (text && window.smUi) window.smUi.toast(text, bad ? "toast-bad" : "toast-good");
  }

  // Runs a request, saying what the library answered (a report) or why it did not.
  async function act(method, path, body) {
    try {
      const answer = await api(method, path, body);
      if (answer && typeof answer.report === "string") toast(answer.report, false);
      return answer || {};
    } catch (error) {
      toast(error.message, true);
      return null;
    }
  }

  // -- The code ---------------------------------------------------------------------------------

  // The code is asked in a card of its own, without the window.
  function showLogin() {
    document.body.className = "centered";
    $("login").hidden = false;
    $("side").hidden = true;
    $("main").hidden = true;
  }

  async function login(event) {
    event.preventDefault();
    const code = new FormData(event.target).get("code").replace(/\s/g, "");
    try {
      await api("POST", "/api/v1/admin/login", { code });
      $("login").hidden = true;
      $("login-said").textContent = "";
      start();
    } catch (error) {
      $("login-said").textContent = error.message;
    }
  }

  // -- The Library tab --------------------------------------------------------------------------

  function drawSummary(summary) {
    $("name").textContent = summary.name;
    document.title = summary.name;
    if (document.activeElement !== $("name-field")) $("name-field").value = summary.name;
    $("counts").textContent = say("about-counts", {
      packages: summary.packages,
      songs: summary.songs,
    });
    const list = $("addresses");
    list.replaceChildren();
    for (const address of summary.addresses) {
      const item = document.createElement("li");
      const link = document.createElement("a");
      link.href = address + "/admin/";
      link.textContent = address;
      item.append(link);
      list.append(item);
    }
    $("code-line").hidden = !summary.code;
    $("code").textContent = summary.code || "";
    $("version").textContent = say("about-version", { version: summary.version });
    $("read-state").textContent = summary.read_password ? t("read-closed") : t("read-opened");
    $("read-open").hidden = !summary.read_password;
  }

  async function loadSummary() {
    drawSummary(await api("GET", "/library/v1/admin/summary"));
  }

  async function rename(event) {
    event.preventDefault();
    if ((await act("PUT", "/library/v1/admin/name", { name: $("name-field").value })) !== null) {
      toast(t("name-saved"), false);
      await loadSummary();
    }
  }

  async function setReadPassword(event) {
    event.preventDefault();
    const password = $("read-field").value;
    if (!password) return;
    if ((await act("PUT", "/library/v1/admin/read-password", { password })) !== null) {
      $("read-field").value = "";
      toast(t("read-set-done"), false);
      await loadSummary();
    }
  }

  async function openReading() {
    if ((await act("PUT", "/library/v1/admin/read-password", { password: null })) !== null) {
      toast(t("read-open-done"), false);
      await loadSummary();
    }
  }

  // -- The password -----------------------------------------------------------------------------

  // What changing the library asks for: the code it made, or a password of its owner's, never
  // shown here.
  async function loadPassword() {
    const { chosen } = await api("GET", "/api/v1/admin/password");
    $("password-now").textContent = chosen ? t("password-own") : t("password-made");
    $("password-now-hint").textContent = chosen ? t("password-own-hint") : t("password-made-hint");
  }

  // A password of the owner's, typed twice, as on the app's admin page. This browser keeps it as
  // its cookie; every other browser and Package Builder is asked for it.
  async function setPassword(event) {
    event.preventDefault();
    const said = $("password-said");
    const password = $("password-new").value;
    said.textContent = "";
    if (password.length < 4 || /[^\x21-\x7e]/.test(password)) {
      said.textContent = t("password-rules");
      return;
    }
    if (password !== $("password-again").value) {
      said.textContent = t("password-mismatch");
      return;
    }
    try {
      await api("POST", "/api/v1/admin/password", { password });
    } catch (error) {
      said.textContent = error.message;
      return;
    }
    event.target.reset();
    toast(t("password-set-done"), false);
    await refresh();
  }

  // -- Starting at sign-in ----------------------------------------------------------------------

  // What the library's computer says: whether it has a sign-in to start at, and whether it does.
  // Where it has none, the library's own sentence says what to do instead, as a refusal's does.
  function drawAutostart(state) {
    $("autostart-card").hidden = false;
    $("autostart-row").hidden = !state.available;
    $("autostart-instead").hidden = state.available;
    $("autostart-instead").textContent = state.available ? "" : state.detail || "";
    $("autostart-approval").hidden = !state.needs_approval;
    const button = $("autostart");
    button.setAttribute("aria-checked", state.on ? "true" : "false");
    button.setAttribute("aria-label", t("autostart-title"));
    button.title = state.on ? t("autostart-on") : t("autostart-off");
    button.dataset.on = state.on ? "1" : "";
  }

  async function loadAutostart() {
    drawAutostart(await api("GET", "/library/v1/admin/autostart"));
  }

  async function switchAutostart() {
    const button = $("autostart");
    button.disabled = true;
    const state = await act("PUT", "/library/v1/admin/autostart", { on: !button.dataset.on });
    button.disabled = false;
    if (state !== null) drawAutostart(state);
  }

  // -- The Songs tab ----------------------------------------------------------------------------

  async function loadPackages() {
    const packages = await api("GET", "/api/v1/packages");
    const list = $("packages");
    list.replaceChildren();
    $("songs-none").hidden = packages.length > 0;
    for (const p of packages) {
      const item = document.createElement("li");
      const name = document.createElement("span");
      name.className = "name";
      name.textContent = p.name;
      const about = document.createElement("span");
      about.className = "hint";
      about.textContent = say("songs-row", { songs: p.songs, version: p.version || "" });
      const remove = document.createElement("button");
      remove.type = "button";
      remove.textContent = asked === p.id ? t("songs-remove-sure") : t("songs-remove");
      remove.className = asked === p.id ? "bad" : "";
      remove.addEventListener("click", () => removePackage(p.id));
      item.append(name, about, remove);
      list.append(item);
    }
  }

  // Takes a package away on the second press: every device using the library loses it too.
  async function removePackage(id) {
    if (asked !== id) {
      asked = id;
      await loadPackages();
      return;
    }
    asked = false;
    await act("DELETE", "/api/v1/admin/packages/" + encodeURIComponent(id));
    await refresh();
  }

  async function send(files) {
    if (!files || files.length === 0) return;
    const form = new FormData();
    for (const file of files) form.append("file", file, file.name);
    toast(t("songs-sending"), false);
    await act("POST", "/api/v1/admin/packages/upload", form);
    await refresh();
  }

  // -- The page ---------------------------------------------------------------------------------

  // Shows tab `which`, marked in the sidebar.
  function show(which) {
    if (!TABS.includes(which)) return;
    tab = which;
    localStorage.setItem("pm-library-tab", tab);
    history.replaceState(null, "", "#" + tab);
    for (const name of TABS) {
      $(name).hidden = tab !== name;
      const link = $("tab-" + name);
      if (tab === name) link.setAttribute("aria-current", "page");
      else link.removeAttribute("aria-current");
    }
  }

  async function refresh() {
    try {
      // The summary alone first: a code out of date is then one wrong try, not one a request.
      await loadSummary();
      await Promise.all([loadPackages(), loadPassword(), loadAutostart()]);
    } catch (error) {
      if (!$("login").hidden) return;
      toast(error.message, true);
    }
  }

  async function start() {
    await refresh();
    if ($("login").hidden) {
      document.body.className = "app";
      $("side").hidden = false;
      $("main").hidden = false;
    }
  }

  function words() {
    for (const element of document.querySelectorAll("[data-t]")) {
      element.textContent = t(element.dataset.t);
    }
    for (const element of document.querySelectorAll("[data-t-placeholder]")) {
      element.placeholder = t(element.dataset.tPlaceholder);
      element.setAttribute("aria-label", element.placeholder);
    }
  }

  words();
  show(tab);
  for (const name of TABS) {
    $("tab-" + name).addEventListener("click", (event) => {
      event.preventDefault();
      show(name);
    });
  }
  window.addEventListener("hashchange", () => show(location.hash.slice(1)));
  $("login-form").addEventListener("submit", login);
  $("name-form").addEventListener("submit", rename);
  $("read-form").addEventListener("submit", setReadPassword);
  $("read-open").addEventListener("click", openReading);
  $("password-form").addEventListener("submit", setPassword);
  $("autostart").addEventListener("click", switchAutostart);
  $("send-files").addEventListener("change", (event) => send(event.target.files));
  const drop = $("drop");
  drop.addEventListener("dragover", (event) => {
    event.preventDefault();
    drop.classList.add("over");
  });
  drop.addEventListener("dragleave", () => drop.classList.remove("over"));
  drop.addEventListener("drop", (event) => {
    event.preventDefault();
    drop.classList.remove("over");
    send(event.dataTransfer.files);
  });
  start();
})();
