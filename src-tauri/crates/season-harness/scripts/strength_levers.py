"""One factor per disposable export. Never change or build in the source checkout."""

import argparse
import os
import re
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from contextlib import redirect_stdout
from pathlib import Path
from tempfile import TemporaryDirectory

from strength_report import report

ROOT = Path(__file__).resolve().parents[4]
CRATES = Path("src-tauri/crates")
OBSERVER = CRATES / "season-harness/tests/measure_division_spread.rs"
ABILITY = "ofm_core/src/generator/generation/ability.rs"
DUELS = "engine/src/live_match/zone_resolution.rs"
PROBE = "ofm_core/tests/tactical_identity_probe.rs"


def variants():
    """Each substitution names the old value and required occurrence count."""
    arms = {"control": []}
    for k in (1.5, 2.0):
        arms[f"duel{k}"] = [
            (DUELS, f"condition_adjusted_skill(&{player}, {raw})",
             f"condition_adjusted_skill(&{player}, 70.0 * ({raw} / 70.0).powf({k}))", 2)
            for player, raw in (("attacker", "att_raw"), ("defender", "def_raw"))
        ]
    for sd in (2.75, 3.25):
        # Only for_club gets the new width. The unattached and academy paths
        # also use BETWEEN_CLUB_SD, so changing the global would move both.
        arms[f"opening{sd}"] = [
            (ABILITY, "fn within_club_spread() -> f64 {",
             "fn within_club_spread() -> f64 { Self::spread_at(BETWEEN_CLUB_SD) }\n"
             "    fn spread_at(sd: f64) -> f64 {", 1),
            (ABILITY, "BETWEEN_CLUB_SD / CEILING_SD", "sd / CEILING_SD", 1),
            (ABILITY, "+ BETWEEN_CLUB_SD\n", f"+ {sd}_f64\n", 1),
            (ABILITY, "Standard::within_club_spread(),\n                absorbed_shift_variance: BETWEEN_CLUB_SD.powi(2) * added",
             f"Standard::spread_at({sd}),\n                absorbed_shift_variance: {sd}_f64.powi(2) * added", 1),
        ]
    for k in (1.25, 1.5):
        arms[f"academy{k}"] = [
            (ABILITY, "const ACADEMY_SHIFT_KEPT: f64 = 1.0;", f"const ACADEMY_SHIFT_KEPT: f64 = {k};", 1)]
    for k in (0.8, 0.6):
        arms[f"decline{k}"] = [
            ("ofm_core/src/development.rs", "change /= traits.resilience;",
             f"change *= {k} / traits.resilience;", 1)]
    for gap in (75, 0):
        arms[f"transfer{gap}"] = [
            ("ofm_core/src/transfers/consts.rs", "MAX_BUYER_REPUTATION_DEFICIT: i32 = 150;",
             f"MAX_BUYER_REPUTATION_DEFICIT: i32 = {gap};", 1)]
    for age in (34, 36):
        arms[f"renew{age}"] = [
            ("ofm_core/src/ai_contracts.rs", "const PEAK_AGE_LIMIT: i32 = 32;",
             f"const PEAK_AGE_LIMIT: i32 = {age};", 1)]
    return arms


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT)


def edit(crates, path, before, after, count):
    file = crates / path
    text = file.read_text()
    if text.count(before) != count:
        raise ValueError(f"recheck {path} on this base: expected {count} occurrences of {before}")
    lines = [text.count("\n", 0, m.start()) + 1 for m in re.finditer(re.escape(before), text)]
    file.write_text(text.replace(before, after))
    return f"{path} {lines} {before!r} -> {after!r}"


def prepare(root, revision, changes):
    # The base owns all game code and tests. Carry only the match observer if absent.
    with TemporaryDirectory() as staging:
        archive = Path(staging) / "base.tar"
        git("archive", "--format=tar", f"--output={archive}", revision)
        subprocess.run(["tar", "-xf", archive, "-C", root], check=True)
    if "SPREAD_MATCHES" not in (root / OBSERVER).read_text():
        patch = git("diff", f"{revision}...HEAD", "--", OBSERVER)
        subprocess.run(["git", "apply", "-"], cwd=root, input=patch, check=True)
    observer = (root / OBSERVER).read_text()
    if not all(marker in observer for marker in ("LEVER_GAME ", "LEVER_STYLE ")):
        raise ValueError("match observer missing")
    (root / "dist").mkdir(exist_ok=True)
    # The identity probe normally prints percentages even for an incomplete schedule.
    strict = (PROBE, "let played = record.played.max(1);",
              "assert_eq!(record.played, matches); let played = record.played;", 1)
    # Identical squads with a range of skills exercise the duel curve even
    # at equal team strength. The original probe has every outfielder at 70.
    levels = (PROBE, "attrs(70, &position)", "attrs([64, 68, 72, 76][i % 4], &position)", 1)
    return [edit(root / CRATES, *change) for change in [strict, levels, *changes]]


def measure(root, out, years):
    env = dict(os.environ, CARGO_TARGET_DIR=str(root / "target"), SPREAD_WORLDS="shipped",
               SPREAD_SEEDS="1-2", SPREAD_SEASONS=str(years), SPREAD_MATCHES="1", OFM_PROBE_MATCHES="400")
    cargo = ["cargo", "test", "--manifest-path", "src-tauri/Cargo.toml", "--release", "--locked"]

    def run(name, args):
        path = out / f"{name}.log"
        with path.open("w") as log:
            result = subprocess.run(cargo + args.split(), env=env, cwd=root, stdout=log, stderr=subprocess.STDOUT)
        return result.returncode == 0 and re.search(
            r"test result: ok\. [1-9]\d* passed", path.read_text()) is not None

    ignored = " -- --ignored --nocapture --exact "
    if not run("seasons", "-p season-harness --test measure_division_spread" + ignored
               + "how_far_apart_a_divisions_clubs_stay"):
        raise RuntimeError(f"season run failed, see {out}")
    with (out / "report.txt").open("w") as output:
        # redirect_stdout is process-global. Keep one process per parallel arm.
        with redirect_stdout(output):
            report(out / "seasons.log", years, root / CRATES)
    guards = {
        "tactics": "-p ofm_core --test tactical_identity_probe" + ignored + "report_identity_versus_identity",
        "neutral": "-p ofm_core --lib a_player_at_morale_fifty_is_exactly_neutral",
        "roles": "-p engine --test role_effect_tests",
        "dials": "-p engine --test tactics_phase_tests",
    }
    failed = []
    with (out / "report.txt").open("a") as output:
        for name, args in guards.items():
            ok = run(name, args)
            if name == "tactics":
                lines = (out / "tactics.log").read_text().splitlines()
                summary = [line for line in lines if re.match(r"^\w+\s+[\d.]+%\s+[\d.]+%", line)]
                ok = ok and len(summary) == 6
                print("TACTICS style win% draw% goals_for against", *summary, sep="\n", file=output)
            print(f"CHECK {name} passed={ok}", file=output)
            if not ok:
                failed.append(name)
    if failed:
        raise RuntimeError(f"{out}: failed {failed}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--base", default="HEAD", help="local commit or ref to measure")
    parser.add_argument("--out", required=True, type=Path)
    parser.add_argument("--jobs", type=int, default=1)
    parser.add_argument("--years", type=int, choices=(2, 10), default=10)
    parser.add_argument("arms", nargs="*", help="default all: " + ", ".join(variants()))
    args = parser.parse_args()
    arms = args.arms or list(variants())
    if len(set(arms)) != len(arms) or set(arms) - variants().keys() or args.jobs < 1:
        parser.error("use unique arm names from --help and positive --jobs")
    revision = git("rev-parse", "--verify", "--end-of-options", args.base + "^{commit}").decode().strip()
    if len(arms) > 1:
        def launch(arm):
            return subprocess.call([sys.executable, __file__, "--base", revision, "--out", args.out,
                                    "--years", str(args.years), arm])
        with ThreadPoolExecutor(max_workers=args.jobs) as pool:
            failures = [arm for arm, code in zip(arms, pool.map(launch, arms)) if code]
        if failures:
            sys.exit(f"incomplete arms: {failures}")
        return
    arm, = arms
    out = args.out.resolve() / arm
    out.mkdir(parents=True, exist_ok=False)
    with TemporaryDirectory(prefix="strength-") as temp:
        root = Path(temp)
        changes = prepare(root, revision, variants()[arm])
        harness = git("rev-parse", "HEAD").decode().strip()
        manifest = [f"base={revision} harness={harness} arm={arm} years={args.years} seeds=1-2", *changes]
        (out / "manifest.txt").write_text("\n".join(manifest) + "\n")
        measure(root, out, args.years)
    print(f"Complete {out}")


if __name__ == "__main__":
    main()
