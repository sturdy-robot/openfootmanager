import { useEffect, useState } from "react";

import { getBoardExpectation } from "../../services/boardService";
import type { GameStateData } from "../../store/gameStore";
import type { BoardExpectationView } from "../../store/generated/BoardExpectationView";

/**
 * What the board expects of the user's season, as the backend reads it. Asked again whenever the
 * game changes; null until it answers, and null when the board has set no mandate.
 */
export function useBoardExpectation(gameState: GameStateData): BoardExpectationView | null {
  const [expectation, setExpectation] = useState<BoardExpectationView | null>(null);

  useEffect(() => {
    let cancelled = false;
    void (async () => {
      try {
        const answer = await getBoardExpectation();
        if (!cancelled) setExpectation(answer);
      } catch (error: unknown) {
        console.error("Failed to fetch the board's expectation", error);
      }
    })();
    return () => {
      cancelled = true;
    };
  }, [gameState]);

  return expectation;
}
