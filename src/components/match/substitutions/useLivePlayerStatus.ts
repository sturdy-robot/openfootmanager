// The condition band of each of the user's players in the live match, as the backend rules it.
import { useCallback, useEffect, useState } from "react";

import { getLivePlayerStatus } from "../../../services/liveMatchService";
import type { LiveClubStatus } from "../../../store/generated/LiveClubStatus";
import type { ConditionStatus } from "../../../store/types";

/**
 * What the backend says of the user's players now: `conditionOf(playerId)` is his condition band,
 * word and tone, `moraleOf(playerId)` the club's morale for him (a number, until the morale-band
 * ruling); both undefined for a player it does not know, and before the first answer. The figures
 * are read again whenever `revision` changes: pass something that changes with the match (its
 * minute and the substitutions made), so a band never outlives the number beside it.
 */
export function useLivePlayerStatus(revision: string): {
  conditionOf: (playerId: string) => ConditionStatus | undefined;
  moraleOf: (playerId: string) => number | undefined;
} {
  const [status, setStatus] = useState<LiveClubStatus | null>(null);

  // `revision` is the trigger: the effect does not read it, it only has to run when it changes.
  useEffect(() => {
    let current = true;
    void (async () => {
      try {
        const answer = await getLivePlayerStatus();
        if (current) setStatus(answer);
      } catch (error) {
        console.error("Live player status failed:", error);
        if (current) setStatus(null);
      }
    })();
    return () => {
      current = false;
    };
  }, [revision]);

  const conditionOf = useCallback(
    (playerId: string) => status?.players[playerId]?.condition,
    [status],
  );
  const moraleOf = useCallback((playerId: string) => status?.players[playerId]?.morale, [status]);
  return { conditionOf, moraleOf };
}
