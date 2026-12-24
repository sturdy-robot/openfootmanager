import { useCallback, useEffect, useState } from "react";

import type { GamePlayerData } from "../../store/gameStore";
import {
  previewTransferBidFinancialImpact,
  type TransferBidProjectionData,
} from "../../services/transfersService";

/**
 * What a bid of this fee for this player would do to the club's money, as the backend works it out:
 * null until it answers, and while there is no fee to ask about.
 */
export function useBidProjection(target: GamePlayerData | null, fee: number | null) {
  const [projection, setProjection] = useState<TransferBidProjectionData["projection"] | null>(null);

  useEffect(() => {
    if (!target || fee === null || fee <= 0) {
      setProjection(null);
      return;
    }

    let cancelled = false;

    const loadProjection = async (): Promise<void> => {
      try {
        const result = await previewTransferBidFinancialImpact(target.id, fee);

        if (!cancelled) {
          setProjection(result.projection ?? null);
        }
      } catch {
        if (!cancelled) {
          setProjection(null);
        }
      }
    };

    void loadProjection();

    return () => {
      cancelled = true;
    };
  }, [fee, target]);

  /** Drops the last answer at once, as opening or closing the panel does. */
  const clearProjection = useCallback(() => setProjection(null), []);

  return { projection, clearProjection };
}
