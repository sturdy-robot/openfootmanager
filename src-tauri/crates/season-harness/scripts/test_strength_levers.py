"""Check the disposable edits against the measured tree without building it."""

import unittest
from pathlib import Path
from tempfile import TemporaryDirectory

from strength_levers import ABILITY, CRATES, DUELS, ROOT, edit, tactics, variants
from strength_report import check_jobs


STYLES = ("Balanced", "Attacking", "Defensive", "Possession", "Counter", "HighPress")


class Levers(unittest.TestCase):
    def test_the_control_and_eight_single_changes_are_the_only_choices(self):
        """Given a fresh control, when settings are listed, then no combined setting is offered."""
        self.assertEqual(set(variants()), {"control", "duel1.5", "duel2.0", "opening2.75",
                         "opening3.25", "academy1.25", "academy1.5", "transfer75", "transfer0"})
        self.assertEqual(variants()["control"], [])

    def test_every_setting_changes_only_its_intended_file(self):
        """Given the current sources, when each change is applied, then all its anchors still match."""
        with TemporaryDirectory() as temp:
            for name, changes in variants().items():
                if name == "control":
                    continue
                expected = (DUELS if name.startswith("duel") else
                            "ofm_core/src/transfers/consts.rs" if name.startswith("transfer") else ABILITY)
                self.assertEqual({change[0] for change in changes}, {expected})
                target = Path(temp) / expected
                target.parent.mkdir(parents=True, exist_ok=True)
                original = (ROOT / CRATES / expected).read_text()
                target.write_text(original)
                for change in changes:
                    edit(Path(temp), *change)
                self.assertNotEqual(original, target.read_text())

    def test_a_moved_anchor_does_not_leave_a_half_edited_file(self):
        """Given two matches, when exactly one is required, then the source stays intact."""
        with TemporaryDirectory() as temp:
            path = Path(temp) / "fixture"
            path.write_text("old old")
            with self.assertRaises(ValueError):
                edit(path.parent, path.name, "old", "new", 1)
            self.assertEqual(path.read_text(), "old old")

    def test_a_missing_style_is_not_a_successful_probe(self):
        """Given only five totals, when tactics are read, then the missing style stops the job."""
        with self.assertRaises(ValueError):
            tactics("\n".join(f"{style} 40.0% 20.0% 1.4 1.5" for style in STYLES[:-1]))

    def test_a_control_cannot_be_mixed_with_a_variant(self):
        """Given a renamed job, when a report is assembled, then the manifest exposes the mix."""
        with TemporaryDirectory() as temp:
            folder = Path(temp) / "control"
            for name in ("1", "quick", "settled"):
                job = folder / name
                job.mkdir(parents=True)
                arm = "duel1.5" if name == "1" else "control"
                (job / "complete").write_text(f"revision=abc arm={arm} job={name}\n")
            with self.assertRaisesRegex(ValueError, "wrong job"):
                check_jobs(folder, ["1", "quick", "settled"])

    def test_totals_exclude_individual_home_pairings(self):
        """Given ordered games and six totals, when read, then only the style totals remain."""
        rows = [f"{style}  38.0% 24.0% 1.4 1.4" for style in STYLES]
        self.assertEqual(tactics("\n".join(["Balanced Attacking 42.0% 1.4 1.2", *rows])), rows)
