// Phase 2 of the Tactics / match baseline: the six core tasks, each counted (clicks, screens,
// dialogs) from the player's first click to the task's last visible effect, plus half-time.
// A task that cannot be done where a player would look for it ends "stopped: ..." in tasks.jsonl;
// that is a result, not a failure of the run.
//
// Run: bash run.sh --spec ./baseline/tasks.e2e.mjs
import { goToThePreMatchScreen, startCareerToDashboard } from "../helpers/career.mjs";
import { buttonNamed, clickWhenReady, comboboxNamed } from "../helpers/ui.mjs";
import {
  attempt,
  capture,
  clickText,
  controlNamed,
  dialogOpen,
  dump,
  escape,
  finding,
  installRecorder,
  pause,
  pickAnotherChoice,
  shot,
  task,
  takeLog,
} from "./baseline.mjs";

async function textAppears(text, timeout) {
  await browser.waitUntil(
    async () => (await $$(`//*[contains(normalize-space(.), ${JSON.stringify(text)})]`).length) > 0,
    { timeout, timeoutMsg: `"${text}" never appeared` },
  );
}

/** Opens the combobox with this accessible name and takes another option from its list. */
async function chooseAnother(label, nth = 0) {
  const boxes = await $$(
    `//button[@role="combobox"][contains(translate(@aria-label,"ABCDEFGHIJKLMNOPQRSTUVWXYZ","abcdefghijklmnopqrstuvwxyz"), ${JSON.stringify(label.toLowerCase())})]`,
  );
  if (boxes.length <= nth) throw new Error(`no combobox named ${label} (${boxes.length} found)`);
  await boxes[nth].waitForClickable({ timeout: 15_000 });
  await boxes[nth].click();
  await pickAnotherChoice();
  await pause(600);
}

describe("baseline phase 2: six tasks, counted", () => {
  it("starts a career", startCareerToDashboard);

  it("sets the window to 1280x800 and installs the recorder", async () => {
    await browser.setWindowSize(1280, 800);
    await pause(800);
    await installRecorder();
    await clickWhenReady(buttonNamed("Tactics"));
    await pause(3000);
    await takeLog();
  });

  it("T-formation (Tactics tab): change the formation", async () => {
    await task("change formation: Tactics tab", "Formation combobox, pick another", async () => {
      await chooseAnother("Formation");
    });
    await shot("task-formation-tactics");
  });

  it("T-swap (Tactics tab): swap two starters", async () => {
    // Path A: press a starter's name, then another player's name.
    await task("swap two starters: Tactics tab, by pressing two names", "xi row name, then a bench name", async () => {
      const starters = await $$('[data-testid^="xi-player-"]');
      if (starters.length < 2) throw new Error("fewer than two starters listed");
      await starters[1].click();
      await pause(500);
      await shot("task-swap-after-first-press");
      await dump("task-swap-after-first-press");
      const starters2 = await $$('[data-testid^="xi-player-"]');
      await starters2[2].click();
      await pause(1000);
      await shot("task-swap-after-second-press");
      if (!(await dialogOpen())) throw new Error("no compare dialog after the second press");
      await dump("task-swap-compare-dialog");
      await clickText("Confirm swap");
      await pause(800);
    });
    if (await dialogOpen()) await escape();
    // Path B: the row menu.
    await task("swap two starters: Tactics tab, through the row menu", "menu, Select for swap, menu, Compare", async () => {
      const menus = await $$('//button[starts-with(@aria-label, "Player actions for")]');
      await menus[1].click();
      await pause(500);
      await dump("task-swap-row-menu");
      await shot("task-swap-row-menu");
      await clickText("Select for swap");
      await pause(500);
      const menus2 = await $$('//button[starts-with(@aria-label, "Player actions for")]');
      await menus2[2].click();
      await pause(500);
      await clickText("Compare with selected");
      await pause(800);
      if (!(await dialogOpen())) throw new Error("no compare dialog");
      await clickText("Confirm swap");
      await pause(800);
    });
    if (await dialogOpen()) await escape();
  });

  it("T-setpiece (Tactics tab): set the penalty taker", async () => {
    await task("set a set-piece taker: Tactics tab", "Set Pieces accordion, taker button, pick another", async () => {
      // The Set Pieces section of the instructions panel is collapsed on arrival.
      await clickText("Set Pieces");
      await pause(700);
      const taker = $('//button[starts-with(translate(normalize-space(.), "ABCDEFGHIJKLMNOPQRSTUVWXYZ", "abcdefghijklmnopqrstuvwxyz"), "penalty taker")]');
      await taker.waitForClickable({ timeout: 15_000 });
      await taker.click();
      await pause(700);
      await shot("task-setpiece-tactics-open");
      await dump("task-setpiece-tactics-open");
      const candidates = await $$(
        '//div[@role="dialog"]//button[not(@role)][string-length(normalize-space(.))<30][contains(., " DEF ") or contains(., " MID ") or contains(., " FWD ") or contains(., " GK ")]',
      );
      if (candidates.length < 2) throw new Error(`only ${candidates.length} candidates listed`);
      await candidates[1].scrollIntoView({ block: "center" });
      await candidates[1].click();
      await pause(600);
    });
    if (await dialogOpen()) await escape();
  });

  it("T-role (Tactics tab): change a player's role", async () => {
    await task("change a player's role: Tactics tab", "Role combobox in the row, pick another", async () => {
      await chooseAnother("Role: ", 1);
    });
    await shot("task-role-tactics");
  });

  it("goes to the pre-match screen", async () => {
    await clickWhenReady(buttonNamed("Home"));
    await goToThePreMatchScreen();
    await pause(2000);
    await takeLog();
  });

  it("T-pre-match: formation, role and set-piece taker on the pre-match screen", async () => {
    await task("change formation: pre-match screen", "Formation combobox, pick another", async () => {
      await chooseAnother("Formation");
    });
    await task("set a set-piece taker: pre-match screen", "Penalty Taker combobox, pick another", async () => {
      await chooseAnother("Penalty Taker");
    });
    await task("swap two starters: pre-match screen", "press a starter card, then a bench row", async () => {
      const cards = await $$('//div[@role="button"]');
      const benches = await $$('[data-testid^="pre-match-bench-"]');
      if (cards.length < 2 || benches.length < 1) throw new Error(`cards ${cards.length}, bench ${benches.length}`);
      await cards[1].click();
      await pause(500);
      await shot("task-swap-prematch-after-first-press");
      const enabled = [];
      for (const bench of benches) if (await bench.isEnabled()) enabled.push(bench);
      if (enabled.length === 0) throw new Error("every bench row stays disabled after pressing a starter");
      await enabled[0].click();
      await pause(800);
      await shot("task-swap-prematch-after");
    });
    await capture("prematch-after-edits", { full: false });
  });

  it("starts the match and pauses it", async () => {
    await clickWhenReady(buttonNamed("Start Match"));
    await textAppears("Live", 90_000);
    await pause(3000);
    await clickText("Pause");
    await pause(800);
    await takeLog();
  });

  it("T-live: formation, substitution, role, and the Subs dialog", async () => {
    await task("change formation: live match", "Team Controls formation chip", async () => {
      await clickText("4-3-3");
      await pause(600);
    });
    await shot("task-formation-live");
    await task("make a substitution: live match", "Subs, off row, bench row, confirm", async () => {
      await clickText("Subs (");
      await pause(1000);
      await shot("task-sub-open");
      const offs = await $$('[data-testid^="sub-panel-off-"]');
      await offs[3].scrollIntoView({ block: "center" });
      try {
        await offs[3].$("td").click();
      } catch (error) {
        const covering = await browser.execute((el) => {
          const r = el.getBoundingClientRect();
          const x = r.x + r.width / 2;
          const y = r.y + r.height / 2;
          const top = document.elementFromPoint(x, y);
          return {
            point: [Math.round(x), Math.round(y)],
            rect: [Math.round(r.x), Math.round(r.y), Math.round(r.width), Math.round(r.height)],
            window: [innerWidth, innerHeight],
            covering: top ? `${top.tagName.toLowerCase()}.${String(top.className).slice(0, 80)} "${(top.innerText || "").slice(0, 40)}"` : "nothing",
          };
        }, offs[3]);
        finding({ step: "sub row click refused", message: String(error.message).slice(0, 300), ...covering });
        await shot("task-sub-row-refused");
        await browser.execute((el) => el.click(), offs[3]);
      }
      await pause(600);
      await shot("task-sub-off-chosen");
      await dump("task-sub-off-chosen");
      const benches = await $$('[data-testid^="sub-panel-bench-"]');
      let clicked = false;
      for (const bench of benches) {
        if (await bench.isEnabled()) {
          await bench.scrollIntoView({ block: "center" });
          await bench.$("td").click();
          clicked = true;
          break;
        }
      }
      if (!clicked) throw new Error("no bench row became available");
      await pause(700);
      await shot("task-sub-both-chosen");
      await dump("task-sub-both-chosen");
      // The queue (Add to queue) and the confirmation (Confirm ...) are two steps in this flow.
      const queue = controlNamed("Add to queue");
      if (await queue.isExisting()) {
        await queue.click();
        await pause(600);
        await shot("task-sub-queued");
        await dump("task-sub-queued");
      }
      await clickText("Confirm");
      await pause(1200);
      await shot("task-sub-confirmed");
    });
    if (await dialogOpen()) {
      await task("(closing the Subs dialog)", "Escape", escape);
    }
    await task("change a player's role: live match", "Subs, Player roles, role combobox, pick another", async () => {
      await clickText("Subs (");
      await pause(900);
      const lower = "abcdefghijklmnopqrstuvwxyz";
      const upper = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
      const roles = $(`//summary[contains(translate(normalize-space(.), "${upper}", "${lower}"), "player roles")]`);
      await roles.waitForClickable({ timeout: 15_000 });
      await roles.click();
      await pause(600);
      await shot("task-role-live-open");
      await chooseAnother("Role for ", 1);
      await pause(600);
      await shot("task-role-live-after");
    });
    if (await dialogOpen()) await escape();
  });

  it("T-live: swap two starters, and why am I losing", async () => {
    await task("swap two starters: live match", "look for a swap control: Lineups tab, then Subs", async () => {
      await clickText("Lineups");
      await pause(900);
      await shot("task-swap-live-lineups");
      await dump("task-swap-live-lineups");
      throw new Error("see dom-task-swap-live-lineups.json: no starter-swap control is looked for beyond this tab");
    });
    await task("find why I am losing: live match", "Stats tab, Events tab", async () => {
      await clickText("Stats");
      await pause(900);
      await shot("task-why-stats");
      await dump("task-why-stats");
      await clickText("Events");
      await pause(600);
      await dump("task-why-events");
    });
  });

  it("runs to half-time and captures it", async () => {
    await attempt("resume at Max", async () => {
      await clickText("Max");
      await clickText("Resume");
    });
    await attempt("wait for half-time", () => textAppears("Half Time", 300_000));
    await pause(2500);
    await capture("halftime2");
    await attempt("half-time: sub dialog", async () => {
      await clickText("Make Substitution");
      await pause(1200);
      await capture("halftime2-subs", { full: false });
      await escape();
    });
    await attempt("half-time: team talk", async () => {
      await dump("halftime2-before-talk");
      await shot("halftime2-before-talk");
    });
    await task("find why I am losing: half-time", "what the break screen shows", async () => {
      await dump("halftime2-why");
    });
    finding({ note: "phase 2 finished" });
  });
});
