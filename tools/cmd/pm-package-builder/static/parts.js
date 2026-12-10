// Test play on a song's parts page: transport position, solo, and mute.
// Uses `window.smUi` from `sm-web-static`'s `ui.js` for error toasts.
(() => {
  const test = { solo: new Set(), mute: new Set(), seeking: false, position: 0, timer: null, panel: null };

  function testBar() {
    return document.getElementById("test-bar");
  }

  function clock(ms) {
    const s = Math.floor(ms / 1000);
    return Math.floor(s / 60) + ":" + String(s % 60).padStart(2, "0");
  }

  async function testSend(params) {
    const bar = testBar();
    if (!bar) return null;
    try {
      const response = await fetch("/songs/" + encodeURIComponent(bar.dataset.song) + "/test", {
        method: params ? "POST" : "GET",
        headers: params ? { "Content-Type": "application/x-www-form-urlencoded" } : {},
        body: params ? new URLSearchParams(params) : undefined,
      });
      if (!response.ok) {
        if (window.smUi) window.smUi.toast(window.smUi.shorten(await response.text()), "bad");
        return null;
      }
      return await response.json();
    } catch (_) {
      return null;
    }
  }

  function testDraw(status) {
    const bar = testBar();
    if (!bar || !status) return;
    test.position = status.position_ms;
    const toggle = bar.querySelector("[data-test=toggle]");
    toggle.innerHTML = status.playing ? "&#10074;&#10074;" : "&#9654;";
    toggle.dataset.playing = status.playing ? "1" : "";
    const seek = bar.querySelector("[data-test=seek]");
    if (!test.seeking) seek.value = String(status.position_ms);
    const time = bar.querySelector("[data-test=time]");
    time.textContent = clock(status.position_ms) + " / " + time.dataset.length;
  }

  function testMutes() {
    const panel = document.getElementById("parts-panel");
    if (!panel) return;
    const count = Number(panel.dataset.parts) + 1;
    const muted = [];
    for (let i = 0; i < count; i++) {
      muted.push(test.solo.size ? !test.solo.has(i) || test.mute.has(i) : test.mute.has(i));
    }
    panel.querySelectorAll("[data-solo]").forEach((b) => {
      const on = test.solo.has(Number(b.dataset.solo));
      b.classList.toggle("primary", on);
      b.setAttribute("aria-pressed", on ? "true" : "false");
    });
    panel.querySelectorAll("[data-mute]").forEach((b) => {
      const on = test.mute.has(Number(b.dataset.mute));
      b.classList.toggle("primary", on);
      b.setAttribute("aria-pressed", on ? "true" : "false");
    });
    testSend({ action: "mutes", muted: muted.map((m) => (m ? "1" : "0")).join(",") });
  }

  function testStart() {
    test.panel = document.getElementById("parts-panel");
    clearInterval(test.timer);
    test.timer = null;
    test.solo.clear();
    test.mute.clear();
    if (!testBar()) return;
    testSend().then(testDraw);
    test.timer = setInterval(() => {
      if (!testBar()) {
        clearInterval(test.timer);
        test.timer = null;
        return;
      }
      testSend().then(testDraw);
    }, 250);
  }

  document.body.addEventListener("click", (event) => {
    const target = event.target.closest && event.target.closest("[data-test=toggle], [data-solo], [data-mute]");
    if (!target || !target.closest("#parts-panel")) return;
    if (target.dataset.test === "toggle") {
      testSend({ action: target.dataset.playing ? "pause" : "play" }).then(testDraw);
      return;
    }
    const set = "solo" in target.dataset ? test.solo : test.mute;
    const part = Number("solo" in target.dataset ? target.dataset.solo : target.dataset.mute);
    if (set.has(part)) set.delete(part);
    else set.add(part);
    testMutes();
  });

  document.body.addEventListener("input", (event) => {
    if (event.target.matches && event.target.matches("#test-bar [data-test=seek]")) test.seeking = true;
  });

  document.body.addEventListener("change", (event) => {
    if (!event.target.matches || !event.target.matches("#test-bar [data-test=seek]")) return;
    test.seeking = false;
    testSend({ action: "seek", ms: event.target.value }).then(testDraw);
  });

  document.body.addEventListener(
    "toggle",
    (event) => {
      const details = event.target;
      if (!details.open || !details.classList || !details.classList.contains("part-actions")) return;
      details.querySelectorAll("[data-now]").forEach((input) => {
        input.value = (Math.floor(test.position / 100) / 10).toFixed(1);
      });
    },
    true,
  );

  // The panel is swapped whole, so a new one is told from the old by being another element.
  document.body.addEventListener("htmx:afterSettle", () => {
    const panel = document.getElementById("parts-panel");
    if (panel && panel !== test.panel) testStart();
  });

  testStart();
})();
