#!/usr/bin/env node
// One-off measurement for the slot-position select in the Tactics table (#1494): at the minimum
// window (960x640) and the reference one (1280x800), in en/de/ru at normal and extra-large scale, the
// table's fit (does its container scroll sideways?), the position column's widest select, and the
// same with one select's list open (the list's box against the window). Prints one line per case
// and a JSON summary; exits 1 when a case overflows. Needs Chrome, a dev server and Node 22+.
import { spawn } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const WINDOWS = [
  { width: 1280, height: 800 },
  { width: 960, height: 640 },
];
const CASES = [];
for (const lang of ["en", "de", "ru"])
  for (const scale of ["normal", "xlarge"])
    for (const window of WINDOWS) CASES.push({ lang, scale, ...window });

const shots = process.argv[3] ?? "";
if (shots) mkdirSync(shots, { recursive: true });

async function devtools(profile, chrome) {
  const portFile = join(profile, "DevToolsActivePort");
  for (let attempt = 0; attempt < 100; attempt += 1) {
    if (chrome.exitCode !== null) throw new Error(`Chrome exited (${chrome.exitCode}) on start`);
    if (existsSync(portFile)) {
      const [port] = readFileSync(portFile, "utf-8").split("\n");
      try {
        const targets = await (await fetch(`http://127.0.0.1:${port}/json`)).json();
        const page = targets.find((target) => target.type === "page");
        if (page) return page.webSocketDebuggerUrl;
      } catch {}
    }
    await new Promise((resolve) => setTimeout(resolve, 200));
  }
  throw new Error("Chrome's DevTools endpoint never came up");
}

function connect(url) {
  const socket = new WebSocket(url);
  let nextId = 0;
  const pending = new Map();
  socket.addEventListener("message", (event) => {
    const reply = JSON.parse(event.data);
    pending.get(reply.id)?.(reply);
    pending.delete(reply.id);
  });
  const call = (method, params = {}) =>
    new Promise((resolve) => {
      nextId += 1;
      pending.set(nextId, resolve);
      socket.send(JSON.stringify({ id: nextId, method, params }));
    });
  return new Promise((resolve) => socket.addEventListener("open", () => resolve({ socket, call })));
}

const evaluate = async (call, expression) => {
  const reply = await call("Runtime.evaluate", {
    expression,
    awaitPromise: true,
    returnByValue: true,
  });
  if (reply.result?.exceptionDetails) throw new Error(JSON.stringify(reply.result.exceptionDetails));
  return reply.result.result.value;
};

/** What the table and its position column measure right now. */
const MEASURE = `(() => {
  const table = document.querySelector('table[aria-label]');
  if (!table) return JSON.stringify({ error: "no table" });
  let box = table.parentElement;
  while (box && !["auto", "scroll"].includes(getComputedStyle(box).overflowX)) box = box.parentElement;
  const rows = [...document.querySelectorAll('[data-testid^="xi-row-"]')];
  const selects = rows.map((row) => row.querySelectorAll('td')[1]?.querySelector('[role="combobox"]')).filter(Boolean);
  const cells = rows.map((row) => row.querySelectorAll('td')[1]).filter(Boolean);
  const widest = (items) => Math.max(0, ...items.map((el) => Math.round(el.getBoundingClientRect().width)));
  return JSON.stringify({
    containerClient: box ? box.clientWidth : null,
    containerScroll: box ? box.scrollWidth : null,
    tableWidth: Math.round(table.getBoundingClientRect().width),
    scrollsSideways: box ? box.scrollWidth > box.clientWidth + 1 : false,
    pageScrollsSideways: document.documentElement.scrollWidth > window.innerWidth,
    pastEdge: window.__pageHarness ? window.__pageHarness.pastEdge() : [],
    xiRows: rows.length,
    selects: selects.length,
    widestSelect: widest(selects),
    widestPositionCell: widest(cells),
    selectHeight: selects[0] ? Math.round(selects[0].getBoundingClientRect().height) : null,
    unanswered: window.__pageHarness ? window.__pageHarness.unanswered : [],
  });
})()`;

/** The first select of the position column that has a list, and the centre of its trigger. */
const FIRST_SELECT = `(() => {
  const rows = [...document.querySelectorAll('[data-testid^="xi-row-"]')];
  for (const row of rows) {
    const control = row.querySelectorAll('td')[1]?.querySelector('[role="combobox"]');
    if (control) {
      control.scrollIntoView({ block: "center" });
      const r = control.getBoundingClientRect();
      return JSON.stringify({ x: r.left + r.width / 2, y: r.top + r.height / 2 });
    }
  }
  return JSON.stringify(null);
})()`;

const LISTBOX = `(() => {
  const list = document.querySelector('[role="listbox"]');
  if (!list) return JSON.stringify(null);
  const r = list.getBoundingClientRect();
  const options = [...list.querySelectorAll('[role="option"]')].map((o) => o.textContent.trim());
  return JSON.stringify({ left: Math.round(r.left), right: Math.round(r.right), top: Math.round(r.top), bottom: Math.round(r.bottom), width: Math.round(r.width), options,
    inWindow: r.left >= 0 && r.right <= window.innerWidth && r.top >= 0 && r.bottom <= window.innerHeight });
})()`;

async function main(base) {
  const profile = mkdtempSync(join(tmpdir(), "slot-select-"));
  const chrome = spawn(
    "google-chrome",
    [
      "--headless=new",
      "--disable-gpu",
      "--no-sandbox",
      "--remote-debugging-port=0",
      "--font-render-hinting=none",
      "--force-device-scale-factor=1",
      `--user-data-dir=${profile}`,
      "about:blank",
    ],
    { stdio: "ignore", detached: true },
  );
  const exited = new Promise((resolve) => chrome.once("exit", resolve));
  let failed = 0;
  const summary = [];
  try {
    const { socket, call } = await connect(await devtools(profile, chrome));
    for (const testCase of CASES) {
      await call("Emulation.setDeviceMetricsOverride", {
        width: testCase.width,
        height: testCase.height,
        deviceScaleFactor: 1,
        mobile: false,
      });
      const query = new URLSearchParams({ theme: "light", scale: testCase.scale, lang: testCase.lang, page: "tactics" });
      await call("Page.navigate", { url: `${base}/style-guide.html?${query}` });
      await new Promise((resolve) => setTimeout(resolve, 6000));
      await evaluate(call, "document.fonts.ready.then(() => true)");
      const closed = JSON.parse(await evaluate(call, MEASURE));
      const name = `${testCase.lang}-${testCase.scale}-${testCase.width}x${testCase.height}`;
      if (shots) {
        const shot = await call("Page.captureScreenshot", { format: "png" });
        writeFileSync(join(shots, `${name}-closed.png`), Buffer.from(shot.result.data, "base64"));
      }
      let open = null;
      let listbox = null;
      const target = JSON.parse(await evaluate(call, FIRST_SELECT));
      if (target) {
        for (const type of ["mousePressed", "mouseReleased"]) {
          await call("Input.dispatchMouseEvent", { type, x: target.x, y: target.y, button: "left", clickCount: 1 });
        }
        await new Promise((resolve) => setTimeout(resolve, 600));
        listbox = JSON.parse(await evaluate(call, LISTBOX));
        open = JSON.parse(await evaluate(call, MEASURE));
        if (shots) {
          const shot = await call("Page.captureScreenshot", { format: "png" });
          writeFileSync(join(shots, `${name}-open.png`), Buffer.from(shot.result.data, "base64"));
        }
      }
      const problems = [];
      if (closed.error) problems.push(closed.error);
      if (closed.scrollsSideways) problems.push(`table scrolls sideways when closed (${closed.containerScroll} > ${closed.containerClient})`);
      if (closed.pageScrollsSideways) problems.push("the page scrolls sideways when closed");
      if (closed.pastEdge?.length) problems.push(`past the edge when closed: ${closed.pastEdge.join(", ")}`);
      if (closed.selects === 0) problems.push("no position select drawn");
      if (!target) problems.push("no select to open");
      if (open?.scrollsSideways) problems.push("table scrolls sideways when open");
      if (open?.pageScrollsSideways) problems.push("the page scrolls sideways when open");
      if (open?.pastEdge?.length) problems.push(`past the edge when open: ${open.pastEdge.join(", ")}`);
      if (target && !listbox) problems.push("the list did not open");
      if (listbox && !listbox.inWindow) problems.push(`the open list leaves the window: ${JSON.stringify(listbox)}`);
      if (problems.length > 0) failed += 1;
      summary.push({ name, closed, open, listbox, problems });
      console.log(
        `${problems.length === 0 ? "ok  " : "FAIL"} ${name}: container ${closed.containerScroll}/${closed.containerClient}, selects ${closed.selects}/${closed.xiRows} rows, widest select ${closed.widestSelect}px, position cell ${closed.widestPositionCell}px, select height ${closed.selectHeight}px${listbox ? `, open list ${listbox.width}px wide (${listbox.options.length} options)` : ""}${problems.length ? `; ${problems.join("; ")}` : ""}`,
      );
    }
    socket.close();
  } finally {
    if (chrome.pid !== undefined && chrome.exitCode === null) {
      try { process.kill(-chrome.pid); } catch {}
      await exited;
    }
    rmSync(profile, { recursive: true, force: true, maxRetries: 10, retryDelay: 200 });
  }
  console.log(JSON.stringify(summary));
  console.log(`${CASES.length - failed} of ${CASES.length} cases pass`);
  process.exitCode = failed > 0 ? 1 : 0;
}

await main(process.argv[2] ?? "http://localhost:1420");
