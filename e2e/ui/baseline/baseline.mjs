// A measuring harness, not a test: it drives the real app to the Tactics tab, the pre-match
// screen, the live match, half-time and the substitution flow, and records what a player sees
// (screenshots at three window sizes in both themes, and a dump of every interactive element) and
// what a task costs (every click, with the dialogs and screen it happened on).
//
// Nothing here asserts the app's behaviour: a state that cannot be reached is written to
// `findings.json` and the run goes on, so a first run on an unknown screen still returns what it
// found. Outputs go to OFM_E2E_ARTIFACTS.
import { mkdirSync, writeFileSync, appendFileSync } from "node:fs";
import path from "node:path";

export const artifacts = process.env.OFM_E2E_ARTIFACTS ?? path.resolve("artifacts");
mkdirSync(artifacts, { recursive: true });

export const SIZES = [
  [960, 640],
  [1280, 800],
  [1920, 1080],
];
export const THEMES = ["light", "dark"];

const findingsFile = path.join(artifacts, "findings.jsonl");

export function finding(entry) {
  appendFileSync(findingsFile, `${JSON.stringify(entry)}\n`);
}

/** Runs one step; a failure is a finding, never a stop. */
export async function attempt(name, fn) {
  try {
    const value = await fn();
    finding({ step: name, ok: true });
    return value;
  } catch (error) {
    finding({ step: name, ok: false, error: String(error?.message ?? error).slice(0, 500) });
    await dump(`FAILED-${name}`).catch(() => {});
    return undefined;
  }
}

export const pause = (ms) => browser.pause(ms);

/** Counts every click, key and dialog the page sees from now on, with where it happened. */
export async function installRecorder() {
  await browser.execute(() => {
    if (window.__rec) return;
    const rec = { log: [], keys: 0 };
    window.__rec = rec;
    const describe = (el) => {
      const target = el.closest("button,a,[role],input,select,textarea,li,tr,summary") ?? el;
      const text = (target.getAttribute("aria-label") || target.innerText || target.id || "")
        .replace(/\s+/g, " ")
        .trim()
        .slice(0, 60);
      return `${target.tagName.toLowerCase()}${target.getAttribute("role") ? `[${target.getAttribute("role")}]` : ""}: ${text}`;
    };
    document.addEventListener(
      "click",
      (event) => {
        const heading = document.querySelector("h1,h2");
        rec.log.push({
          kind: "click",
          what: describe(event.target),
          route: location.pathname + location.hash,
          heading: heading ? heading.innerText.trim().slice(0, 40) : "",
          dialogs: document.querySelectorAll('[role="dialog"],[aria-modal="true"]').length,
        });
      },
      true,
    );
    document.addEventListener(
      "keydown",
      (event) => {
        rec.keys += 1;
        rec.log.push({ kind: "key", what: event.key, route: location.pathname + location.hash });
      },
      true,
    );
  });
}

/** The recorded log since the last mark, and its summary. */
export async function takeLog() {
  return browser.execute(() => {
    const rec = window.__rec;
    if (!rec) return null;
    const log = rec.log.splice(0, rec.log.length);
    const clicks = log.filter((entry) => entry.kind === "click");
    const routes = new Set(clicks.map((c) => `${c.route}|${c.heading}`));
    const dialogClicks = clicks.filter((c) => c.dialogs > 0).length;
    return { clicks: clicks.length, keys: log.length - clicks.length, screens: routes.size, clicksInADialog: dialogClicks, log };
  });
}

/** A task: the clicks it takes, written to tasks.jsonl. */
export async function task(name, notes, fn) {
  await takeLog();
  let outcome = "done";
  try {
    await fn();
  } catch (error) {
    outcome = `stopped: ${String(error?.message ?? error).slice(0, 300)}`;
  }
  const summary = await takeLog();
  appendFileSync(
    path.join(artifacts, "tasks.jsonl"),
    `${JSON.stringify({ task: name, notes, outcome, ...summary })}\n`,
  );
}

/** Every interactive element on screen, and the page's own layout facts, as JSON. */
export async function dump(name) {
  const data = await browser.execute(() => {
    const visible = (r) => r.width > 0 && r.height > 0;
    const nameOf = (el) =>
      (el.getAttribute("aria-label") || el.getAttribute("title") || el.innerText || el.value || el.placeholder || "")
        .replace(/\s+/g, " ")
        .trim()
        .slice(0, 70);
    const selector =
      'button,a[href],[role="button"],[role="tab"],[role="combobox"],[role="menuitem"],[role="switch"],[role="checkbox"],[role="radio"],[role="option"],[role="slider"],input,select,textarea,[role="dialog"],summary,[tabindex="0"]';
    const items = [...document.querySelectorAll(selector)].map((el) => {
      const r = el.getBoundingClientRect();
      const style = getComputedStyle(el);
      return {
        tag: el.tagName.toLowerCase(),
        role: el.getAttribute("role") || "",
        name: nameOf(el),
        testid: el.getAttribute("data-testid") || "",
        disabled: el.disabled === true || el.getAttribute("aria-disabled") === "true",
        why: el.getAttribute("title") || el.getAttribute("aria-description") || "",
        visible: visible(r),
        rect: [Math.round(r.x), Math.round(r.y), Math.round(r.width), Math.round(r.height)],
        pressed: el.getAttribute("aria-pressed") || el.getAttribute("aria-selected") || el.getAttribute("aria-expanded") || "",
        cursor: style.cursor,
      };
    });
    // Looks clickable (pointer cursor) but is not a control the browser or ARIA knows.
    const lookAlikes = [...document.querySelectorAll("div,span,li,tr,td,img,svg,p")]
      .filter((el) => getComputedStyle(el).cursor === "pointer" && !el.closest(selector))
      .slice(0, 40)
      .map((el) => ({ tag: el.tagName.toLowerCase(), name: nameOf(el).slice(0, 40), cls: String(el.className?.baseVal ?? el.className).slice(0, 60) }));
    const headings = [...document.querySelectorAll("h1,h2,h3")].filter((h) => visible(h.getBoundingClientRect())).map((h) => `${h.tagName.toLowerCase()}: ${h.innerText.replace(/\s+/g, " ").trim().slice(0, 60)}`);
    const past = [...document.querySelectorAll("body *")]
      .filter((el) => { const r = el.getBoundingClientRect(); return visible(r) && r.right > window.innerWidth + 1 && getComputedStyle(el).position !== "fixed"; })
      .slice(0, 20)
      .map((el) => `${el.tagName.toLowerCase()}.${String(el.className?.baseVal ?? el.className).slice(0, 50)}`);
    const fonts = {};
    const sizes = {};
    for (const el of document.querySelectorAll("body *")) {
      if (!el.childNodes.length || ![...el.childNodes].some((n) => n.nodeType === 3 && n.textContent.trim())) continue;
      const style = getComputedStyle(el);
      const family = style.fontFamily.split(",")[0].replace(/["']/g, "").trim();
      fonts[family] = (fonts[family] || 0) + 1;
      sizes[style.fontSize] = (sizes[style.fontSize] || 0) + 1;
    }
    const doc = document.documentElement;
    return {
      url: location.pathname + location.hash,
      window: [innerWidth, innerHeight, devicePixelRatio],
      pageScrollsDown: doc.scrollHeight > innerHeight + 1,
      pageScrollsSideways: doc.scrollWidth > innerWidth + 1,
      dark: doc.classList.contains("dark"),
      headings,
      pastRightEdge: past,
      fonts,
      fontSizes: sizes,
      dialogsOpen: document.querySelectorAll('[role="dialog"],[aria-modal="true"]').length,
      text: document.body.innerText.replace(/[ \t]+/g, ' ').slice(0, 5000),
      items,
      lookAlikes,
    };
  });
  writeFileSync(path.join(artifacts, `dom-${name}.json`), JSON.stringify(data, null, 1));
  return data;
}

async function setTheme(theme) {
  await browser.execute((dark) => document.documentElement.classList.toggle("dark", dark), theme === "dark");
  await pause(400);
}

/** A screenshot at every size in both themes, and the element dump at the first. */
export async function capture(name, { full = true } = {}) {
  const sizes = full ? SIZES : [SIZES[1]];
  const themes = full ? THEMES : ["light"];
  for (const [width, height] of sizes) {
    await attempt(`resize-${width}x${height}`, () => browser.setWindowSize(width, height));
    await pause(700);
    const actual = await browser.execute(() => [innerWidth, innerHeight, devicePixelRatio]);
    for (const theme of themes) {
      await setTheme(theme);
      await browser.saveScreenshot(path.join(artifacts, `${name}__${width}x${height}__${theme}.png`));
      finding({ shot: name, width, height, theme, actual });
    }
  }
  await setTheme("light");
  await dump(name);
}

/** A button by its visible text or accessible name (substring, any case). */
export function controlNamed(text) {
  const lower = "abcdefghijklmnopqrstuvwxyz";
  const upper = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
  const needle = text.toLowerCase();
  return $(
    `(//button|//*[@role="button" or @role="tab" or @role="menuitem"])[contains(translate(normalize-space(.), "${upper}", "${lower}"), "${needle}") or contains(translate(@aria-label, "${upper}", "${lower}"), "${needle}") or contains(translate(@title, "${upper}", "${lower}"), "${needle}")]`,
  );
}

/** One screenshot of the current state, at the window's present size and theme. */
export async function shot(name) {
  await browser.saveScreenshot(path.join(artifacts, `${name}.png`));
}

/** A control by its text, clicked when ready. */
export async function clickText(text, timeout = 15_000) {
  const element = controlNamed(text);
  await element.waitForClickable({ timeout });
  await element.click();
}

/** Closes whatever is open on top, the way a player would: Escape. */
export async function escape() {
  await browser.keys("Escape");
  await pause(600);
}

/** Clicks the first option of an open list that is not the first one listed (a different choice). */
export async function pickAnotherChoice() {
  await pause(700);
  const options = await $$('[role="option"],[role="menuitem"],[role="listbox"] button,[role="dialog"] [role="radio"]');
  if (options.length < 2) throw new Error(`only ${options.length} choices on offer`);
  await options[1].click();
}

/** Whether a dialog is open now. */
export async function dialogOpen() {
  return (await $$('[role="dialog"],[aria-modal="true"]').length) > 0;
}
