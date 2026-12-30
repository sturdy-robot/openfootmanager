"""Arithmetic checks on invented tables only, no engine or world required."""

import unittest

from strength_report import Fit, contributions, outcome


class StrengthReport(unittest.TestCase):
    def test_a_change_in_value_alone_goes_to_the_slope(self):
        """Given fixed gaps and no residual, when the return halves, then only value falls."""
        self.assertEqual(contributions(Fit(.25, 4, 0), Fit(.125, 4, 0)), (0, -9.5, 0))

    def test_the_three_parts_add_up_to_the_observed_change(self):
        """Given all three quantities move, when split, then the interaction is counted once."""
        first, last = Fit(.1, 6, .15), Fit(.08, 5, .11)
        self.assertAlmostEqual(sum(contributions(first, last)), last.spread - first.spread)

    def test_an_away_favourite_losing_is_an_upset(self):
        """Given a stronger visitor, when the host wins, then home advantage and upset agree."""
        game = outcome(2, 0, -4, 3, 1)
        self.assertEqual((game["home_win_pct"], game["upset_pct"], game["home_ppg_edge"]), (100, 100, 3))

    def test_equal_teams_do_not_dilute_the_upset_denominator(self):
        """Given equal opening OVRs, when the host wins, then neither was the underdog."""
        self.assertNotIn("upset_pct", outcome(1, 0, 0, 0, 0))
