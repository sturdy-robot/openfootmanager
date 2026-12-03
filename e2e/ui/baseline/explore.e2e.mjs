// Phase 1 of the Tactics / match baseline: reach each screen of the design brief and record it.
// Run: bash run.sh --spec ./baseline/explore.e2e.mjs   (see baseline/README.md)
import { goToThePreMatchScreen, startCareerToDashboard } from "../helpers/career.mjs";
import { buttonNamed, clickWhenReady } from "../helpers/ui.mjs";
import { attempt, capture, controlNamed, dump, finding, installRecorder, pause } from "./baseline.mjs";

async function textAppears(text, timeout) {
  await browser.waitUntil(
    async () => (await $$(`//*[contains(normalize-space(.), ${JSON.stringify(text)})]`).length) > 0,
    { timeout, timeoutMsg: `"${text}" never appeared` },
  );
}

describe("baseline: tactics, pre-match, live match, half-time, substitutions", () => {
  it("starts a career", startCareerToDashboard);

  it("captures the Tactics tab", async () => {
    await installRecorder();
    await attempt("open the Tactics tab", async () => {
      await clickWhenReady(buttonNamed("Tactics"));
      await pause(3000);
    });
    await capture("tactics");
    await attempt("open Set Pieces & Roles", async () => {
      await clickWhenReady(controlNamed("Set Pieces"));
      await pause(1500);
    });
    await capture("tactics-roles");
    await attempt("back to the Lineup tab", async () => {
      await clickWhenReady(controlNamed("Lineup"));
      await pause(1000);
    });
  });

  it("captures the pre-match screen", async () => {
    await attempt("go to the pre-match screen", async () => {
      await clickWhenReady(buttonNamed("Home"));
      await goToThePreMatchScreen();
      await pause(2000);
    });
    await capture("prematch");
  });

  it("captures the live match", async () => {
    await attempt("start the match", async () => {
      await clickWhenReady(buttonNamed("Start Match"));
      await textAppears("Live", 90_000);
      await pause(4000);
    });
    await attempt("pause the match", async () => {
      await clickWhenReady(controlNamed("Pause"));
      await pause(1000);
    });
    await capture("live-paused");
    for (const tab of ["Events", "Stats", "Lineups"]) {
      await attempt(`live tab ${tab}`, async () => {
        await clickWhenReady(controlNamed(tab));
        await pause(1200);
        await capture(`live-${tab.toLowerCase()}`, { full: false });
      });
    }
    await attempt("open the Subs panel", async () => {
      await clickWhenReady(controlNamed("Subs"));
      await pause(1500);
    });
    await capture("live-subs");
  });

  it("captures half-time", async () => {
    await attempt("run the first half at Max", async () => {
      await clickWhenReady(controlNamed("Max"));
      await textAppears("Half Time", 300_000);
      await pause(2500);
    });
    await capture("halftime");
    await attempt("half-time Subs", async () => {
      await clickWhenReady(controlNamed("Subs"));
      await pause(1500);
      await capture("halftime-subs", { full: false });
    });
    await attempt("half-time Team Talk", async () => {
      await clickWhenReady(controlNamed("Team Talk"));
      await pause(1500);
      await capture("halftime-teamtalk", { full: false });
    });
    finding({ note: "phase 1 finished" });
    await dump("final");
  });
});
