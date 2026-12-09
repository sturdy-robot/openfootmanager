// The role each staged or previewed swap would leave the substitute with, as the engine says it.
import { useCallback, useEffect, useRef, useState } from "react";

import { getRoleAfterSubstitution } from "../../../services/liveMatchService";
import type { PlayerRole } from "../../../store/types";

export interface SwapPair {
  offId: string;
  onId: string;
}

const keyOf = (pair: SwapPair) => `${pair.offId}>${pair.onId}`;

/**
 * `roleAfter(offId, onId)`: the engine's answer for that swap, or undefined until it comes (and
 * for a swap it refused). Each pair in `pairs` is asked once; the answers are asked again when
 * `revision` changes, since a formation change or a substitution moves the slots and the lines.
 */
export function useRolesAfterComingOn(
  pairs: readonly SwapPair[],
  revision: string,
): (offId: string, onId: string) => PlayerRole | undefined {
  const [answers, setAnswers] = useState<{ revision: string; roles: Record<string, PlayerRole> }>({
    revision,
    roles: {},
  });
  const asked = useRef(new Set<string>());
  const askedRevision = useRef(revision);
  if (askedRevision.current !== revision) {
    askedRevision.current = revision;
    asked.current = new Set();
  }

  const mounted = useRef(true);
  useEffect(() => {
    mounted.current = true;
    return () => {
      mounted.current = false;
    };
  }, []);

  const wanted = pairs.map(keyOf).join("|");
  // `wanted` and `revision` are the triggers: the effect asks for whatever has not been asked yet.
  // An answer that arrives after the revision moved on is dropped: it is about an older match.
  useEffect(() => {
    for (const pair of pairs) {
      const key = keyOf(pair);
      if (asked.current.has(key)) continue;
      asked.current.add(key);
      void (async () => {
        try {
          const role = await getRoleAfterSubstitution(pair.offId, pair.onId);
          if (!mounted.current || askedRevision.current !== revision) return;
          setAnswers((before) => ({
            revision,
            roles: { ...(before.revision === revision ? before.roles : {}), [key]: role },
          }));
        } catch (error) {
          console.error("Role after substitution failed:", error);
        }
      })();
    }
  }, [wanted, revision]);

  return useCallback(
    (offId: string, onId: string) =>
      answers.revision === revision ? answers.roles[keyOf({ offId, onId })] : undefined,
    [answers, revision],
  );
}
