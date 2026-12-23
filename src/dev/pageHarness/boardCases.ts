import type { BoardExpectationView } from "../../store/generated/BoardExpectationView";
import type { ManagerStanding } from "../../store/generated/ManagerStanding";
import { boardExpectation, managerStanding } from "./fixture.generated";
import type { CommandHandlers } from "./harnessIpc";
import type { HarnessBoard } from "./harnessPage";

/** The league the cases are played in: the generated career's, so the card names a real one. */
const LEAGUE = {
  competition_id: boardExpectation?.competition_id ?? "league",
  competition_name: boardExpectation?.competition_name ?? "League",
  season: boardExpectation?.season ?? 2026,
};

const BASIS: BoardExpectationView["basis"] = {
  ovr_rank: 6,
  clubs: 20,
  squad_points: 54.5,
  last_season_points: 1.5,
  ambition: [
    { factor: "honours", points: 2 },
    { factor: "resources", points: -0.5 },
    { factor: "staff", points: 1 },
  ],
};

const NO_PRESSURE: BoardExpectationView["pressure"] = {
  results: 0,
  finance: 0,
  review: 0,
  drift: 0,
  cause: "results",
};

/** 5th or 52 points over 38 matches, half played: the shape of a whole-edition mandate. */
const MIDSEASON: BoardExpectationView = {
  ...LEAGUE,
  in_play: true,
  scope: "full_edition",
  position_target: 5,
  points_floor: 52,
  requested_points: 57.5,
  games: 38,
  expected_wins: 15,
  progress: { place: 4, clubs: 20, points: 34, played: 19, remaining: 19 },
  pace: { judged: 19, earned: 34, expected: 30.2, line: 27.7, on_course: true },
  basis: BASIS,
  pressure: NO_PRESSURE,
};

interface BoardCase {
  expectation: BoardExpectationView | null;
  standing: ManagerStanding;
}

/**
 * The board's answers in each state: the numbers the backend would send at that point of a
 * season, so Home's card can be seen mid-season, warned and after a takeover. The fixture career
 * is a fresh one, before its first match, so only its own state comes from the generator.
 */
export function boardCase(board: HarnessBoard): BoardCase {
  switch (board) {
    case "fixture":
      return { expectation: boardExpectation, standing: managerStanding };
    case "onCourse":
      return {
        expectation: MIDSEASON,
        standing: {
          ...managerStanding,
          warning: "none",
          demands: { met: 1, total: 1, wage_budget_kept: true },
        },
      };
    case "offCourse":
      return {
        expectation: {
          ...MIDSEASON,
          progress: { place: 11, clubs: 20, points: 22, played: 19, remaining: 19 },
          pace: { judged: 19, earned: 22, expected: 28.6, line: 26.1, on_course: false },
          pressure: { results: -14, finance: -9, review: 0, drift: 0, cause: "both" },
        },
        standing: {
          ...managerStanding,
          board: "under_threat",
          warning: "warned",
          warning_cause: "both",
          demands: { met: 0, total: 1, wage_budget_kept: false },
        },
      };
    case "takeover":
      return {
        expectation: {
          ...MIDSEASON,
          scope: "matches_left",
          position_target: null,
          points_floor: 21,
          requested_points: 24,
          games: 18,
          progress: { place: 17, clubs: 20, points: 8, played: 6, remaining: 12 },
          pace: { judged: 6, earned: 8, expected: 7.9, line: 6.4, on_course: true },
        },
        standing: { ...managerStanding, warning: "none" },
      };
  }
}

/** The commands the board's state answers: Home's card and the dashboard's alert. */
export function boardHandlers(board: HarnessBoard): CommandHandlers {
  const answer = boardCase(board);
  return {
    get_board_expectation: () => answer.expectation,
    get_manager_standing: () => answer.standing,
  };
}
