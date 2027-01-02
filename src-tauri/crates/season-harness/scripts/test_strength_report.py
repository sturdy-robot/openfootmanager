"""Small invented tables. One world is one observation, even across nine defences."""

import unittest

from strength_report import (Fit, contributions, table, fit, follow, paired, check_world,
                             load_rows, cohort)


def season(clubs=("alpha", "beta"), opening=(72, 68), closing=(71, 68), points=(9, 3)):
    return table([dict(club=club, position=str(i+1), games="4", points=str(points[i]),
                       ovr=str(opening[i]), close=str(closing[i])) for i, club in enumerate(clubs)])


def summer(**changes):
    return dict(club="alpha", ageing=0, moves=0, expired=0, retired=0, youth=0,
                manager=0, other_skills=0, down=0, formation=0, changed=0) | changes


class StrengthReport(unittest.TestCase):
    def test_a_change_in_value_alone_goes_to_the_slope(self):
        """Given fixed gaps and no residual, when the return halves, then only value falls."""
        self.assertEqual(contributions(Fit(.25, 4, 0), Fit(.125, 4, 0)), (0, -.25, 0))

    def test_the_three_parts_add_up_to_the_observed_change(self):
        """Given all three quantities move, when split, then the interaction is counted once."""
        first, last = Fit(.1, 6, .15), Fit(.08, 5, .11)
        self.assertAlmostEqual(sum(contributions(first, last)), last.spread - first.spread)

    def test_a_tie_at_opening_does_not_pick_the_winner_by_hindsight(self):
        """Given level favourites, when Beta finishes first, then Alpha is still picked."""
        rows = [dict(club=c, ovr=v, close=v, games="2", points=p, position=str(i+1))
                for i, (c, v, p) in enumerate([("beta", 72, 6), ("alpha", 72, 3), ("gamma", 66, 0)])]
        self.assertEqual(table(rows).best, "alpha")

    def test_the_slope_for_one_standard_deviation_accounts_for_different_widths(self):
        """Given two equally decisive leagues, when one is twice as wide, then each earns .75 per SD."""
        summary, stats = fit([season(), season(opening=(84, 76))])
        self.assertAlmostEqual(summary.slope, .225)
        self.assertAlmostEqual(stats["per_sd"], .75)
        self.assertAlmostEqual(stats["sd38"], 28.5)

    def test_the_champion_is_followed_by_club_even_if_he_finishes_last(self):
        """Given a different winner, when the old one drops to last, then his deficit counts."""
        now = season(("beta", "alpha"), (74, 70))
        row = follow(season(), now, .3, .2, summer(expired=-1))
        self.assertEqual((row["above"], row["repeat"], row["best"]), (-.75, 0, .75))

    def test_every_change_from_title_to_defence_is_counted_once(self):
        """Given new opponents and a sale, when slopes change, then the signed steps explain the fall."""
        row = follow(season(), season(("beta", "alpha"), (74, 70)), .3, .2,
                     summer(down=-2, youth=1))
        self.assertAlmostEqual(row["down"], -.5)
        self.assertAlmostEqual(row["division"], -.625)
        self.assertAlmostEqual(row["during"], -.125)
        self.assertAlmostEqual(row["total"], -1.5)

    def test_a_missing_departure_is_not_absorbed_by_the_residual(self):
        """Given a lost rating point, when no summer change explains it, then the report stops."""
        with self.assertRaisesRegex(ValueError, "summer"):
            follow(season(), season(opening=(70, 68)), .3, .2, summer())

    def test_a_missing_season_is_never_bridged(self):
        """Given two editions separated by a hole, when linked, then the missing year is reported."""
        with self.assertRaisesRegex(ValueError, "cohort"):
            cohort({(1, 1, "A"), (1, 3, "A")}, [1], {"A"}, 3)

    def test_two_copies_of_one_finished_seed_are_rejected(self):
        """Given a duplicated completion marker, when read, then it cannot stand in for another seed."""
        with self.assertRaisesRegex(ValueError, "duplicate"):
            load_rows(["DIVISION_DONE seed=1"] * 2)

    def test_pairing_uses_seed_even_when_jobs_finish_in_reverse_order(self):
        """Given equal effects by seed, when results arrive reversed, then there is no paired noise."""
        delta, low, high = paired({1: .25, 2: .5}, {2: .75, 1: .5})
        self.assertEqual((delta, low, high), (.25, .25, .25))

    def test_one_low_scoring_world_fails_on_its_own(self):
        """Given one goal under the floor, when checked before pooling, then the world fails."""
        with self.assertRaisesRegex(ValueError, "goals"):
            check_world(dict(matches=8000, goals=19199), dict(clubs=440, free=880))

    def test_a_world_needs_two_free_agents_per_club(self):
        """Given 440 clubs, when one free agent is missing, then the world fails."""
        with self.assertRaisesRegex(ValueError, "free"):
            check_world(dict(matches=8000, goals=19200), dict(clubs=440, free=879))

    def test_the_pooled_favourite_includes_the_first_season(self):
        """Given only the first favourite wins, when ten years are pooled, then he wins one in ten."""
        from contextlib import redirect_stdout
        from io import StringIO
        from strength_report import history

        tables = {(1, y, "A"): season(opening=(72, 68) if y == 1 else (68, 72), closing=(68, 72))
                  for y in range(1, 11)}
        records = {"LEAGUE": dict.fromkeys(tables, dict(matches=4, goals=12, home=2, edge=3)),
                   "SUMMER": dict.fromkeys(tables, summer())}
        log = StringIO()
        with redirect_stdout(log):
            result = history(tables, records, {"A"}, [1], "all")
        self.assertEqual(result["titles"], 0)
        self.assertIn("STRENGTH all pooled tables=10", log.getvalue())
        self.assertIn("titles=0.10000", log.getvalue())

    def test_noise_widens_the_bound_for_eight_possible_settings(self):
        """Given four paired gains, when the sample varies, then the adjusted lower bound crosses zero."""
        _, low, high = paired(dict.fromkeys(range(4), .25), dict(enumerate([.3, .3, .4, .4])))
        self.assertAlmostEqual(low, -.0556521624)
        self.assertAlmostEqual(high, .2556521624)
