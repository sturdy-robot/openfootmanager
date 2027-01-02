"""One factor per disposable export. Never change or build in the source checkout."""

import argparse
import os
import re
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory


ROOT = Path(__file__).resolve().parents[4]
CRATES = Path("src-tauri/crates")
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
    for gap in (75, 0):
        arms[f"transfer{gap}"] = [
            ("ofm_core/src/transfers/consts.rs", "MAX_BUYER_REPUTATION_DEFICIT: i32 = 150;",
             f"MAX_BUYER_REPUTATION_DEFICIT: i32 = {gap};", 1)]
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


def tactics(log):
    totals = [line for line in log.splitlines() if re.match(r"^\w+\s+[\d.]+%\s+[\d.]+%", line)]
    styles = {"Balanced", "Attacking", "Defensive", "Possession", "Counter", "HighPress"}
    if len(totals) != 6 or {line.split()[0] for line in totals} != styles:
        raise ValueError("incomplete tactics totals")
    return totals


def prepare(root, revision, arm, job):
    with TemporaryDirectory() as staging:
        archive = Path(staging) / "source.tar"
        git("archive", "--format=tar", f"--output={archive}", revision)
        subprocess.run(["tar", "-xf", archive, "-C", root], check=True)
    (root / "dist").mkdir(exist_ok=True)
    changes = variants()[arm]
    if job == "quick":
        # Equal squads need variation within each team to exercise the duel curve.
        changes += [
            (PROBE, "let played = record.played.max(1);",
             "assert_eq!(record.played, matches); let played = record.played;", 1),
            (PROBE, "attrs(70, &position)", "attrs([64, 68, 72, 76][i % 4], &position)", 1),
        ]
    return [edit(root / CRATES, *change) for change in changes]


def measure(root, out, job):
    env = dict(os.environ, CARGO_TARGET_DIR=str(root / "target"), OFM_PROBE_MATCHES="400")
    cargo = ["cargo", "test", "--manifest-path", "src-tauri/Cargo.toml", "--release", "--locked"]

    def run(name, package, target, expected, *args):
        path = out / f"{name}.log"
        with path.open("w") as log:
            result = subprocess.run(cargo + ["-p", package, "--test", target, "--", "--nocapture", *args],
                                    env=env, cwd=root, stdout=log, stderr=subprocess.STDOUT)
        text = path.read_text()
        if result.returncode or f"test result: ok. {expected} passed;" not in text:
            raise RuntimeError(f"failed or wrong test count, see {path}")
        print(f"CHECK {name} passed={expected}")
        return text

    if job == "quick":
        run("observer", "season-harness", "measure_strength", 5)
        log = run("tactics", "ofm_core", "tactical_identity_probe", 1, "--ignored", "--exact",
                  "report_identity_versus_identity")
        summary = "\n".join("TACTICS " + line for line in tactics(log))
        print(summary)
        (out / "styles.txt").write_text(summary + "\n")
        run("opening", "season-harness", "opening_ratings", 3)
    elif job == "settled":
        run("settled", "season-harness", "settled_distribution", 4, "--ignored")
    else:
        env["FIRST_SEED"] = job
        run("seasons", "season-harness", "measure_strength", 1, "--ignored", "--exact", "follow_champions")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("arm", choices=variants())
    parser.add_argument("job", choices=["quick", "settled", *map(str, range(1, 17, 2))])
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    revision = git("rev-parse", "HEAD").decode().strip()
    out = args.out.resolve() / args.arm / args.job
    out.mkdir(parents=True, exist_ok=False)
    identity = f"revision={revision} arm={args.arm} job={args.job}"
    print(identity, flush=True)
    with TemporaryDirectory(prefix="strength-") as temp:
        root = Path(temp)
        changes = prepare(root, revision, args.arm, args.job)
        (out / "manifest.txt").write_text("\n".join([identity, *changes]) + "\n")
        measure(root, out, args.job)
    (out / "complete").write_text(identity + "\n")


if __name__ == "__main__":
    main()
