import { act, renderHook, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import type { ConditionStatus } from "../store/types";
import { cannedConditionStatus } from "../test-utils/conditionBands";
import { resetConditionBandsCache, useConditionBands } from "./useConditionBands";

vi.mock("../services/squadService", () => ({ getConditionBands: vi.fn() }));

const { getConditionBands } = await import("../services/squadService");
const mockedBands = vi.mocked(getConditionBands);

const fair: ConditionStatus = { band: "Tiring", label_key: "be.condition.tiring", tone: "fair" };

/** A table whose entries differ: the backend's four steps, and one no cut-off would give. */
const mixedTable = (): ConditionStatus[] =>
  Array.from({ length: 101 }, (_, condition) =>
    condition === 90 ? { ...fair, tone: "bad" } : cannedConditionStatus(condition),
  );

beforeEach(() => {
  mockedBands.mockReset();
  resetConditionBandsCache();
});

afterEach(() => {
  vi.useRealTimers();
});

describe("useConditionBands", () => {
  /**
   * Given a table with a different step either side of 25, 40 and 75, and a 90 it calls bad
   * When the hook reads those conditions, and fractions that round across a step
   * Then there is no band until the table arrives, then the table's entry for the rounded value.
   */
  it("reads each condition from its own entry in the backend's table", async () => {
    mockedBands.mockResolvedValue(mixedTable());

    const { result } = renderHook(() => useConditionBands());
    expect(result.current(90)).toBeUndefined();
    await waitFor(() => expect(result.current(90)?.tone).toBe("bad"));

    const tones = [24, 25, 39, 40, 74, 75, 74.6, 39.4].map((value) => result.current(value)?.tone);
    expect(tones).toEqual(["bad", "low", "low", "fair", "fair", "good", "good", "low"]);
    expect(mockedBands).toHaveBeenCalledTimes(1);
  });

  /**
   * Given a first request that fails while a screen stays open
   * When a moment passes
   * Then the hook has asked again by itself and the screen has its bands.
   */
  it("asks again by itself while a screen waits", async () => {
    vi.useFakeTimers();
    const consoleError = vi.spyOn(console, "error").mockImplementation(() => {});
    mockedBands.mockRejectedValueOnce(new Error("busy"));
    mockedBands.mockResolvedValue(mixedTable());

    const { result } = renderHook(() => useConditionBands());
    await act(async () => {
      await vi.advanceTimersByTimeAsync(1_000);
    });

    expect(result.current(30)?.tone).toBe("low");
    expect(mockedBands).toHaveBeenCalledTimes(2);
    consoleError.mockRestore();
  });

  /**
   * Given a backend that answers with something that is not a table
   * When a screen asks for a band, and a later screen asks again
   * Then the first shows none and says why, and the second asks the backend afresh.
   */
  it("treats an answer that is not a table as a failed load", async () => {
    const consoleError = vi.spyOn(console, "error").mockImplementation(() => {});
    mockedBands.mockResolvedValueOnce(null as unknown as ConditionStatus[]);
    mockedBands.mockResolvedValue(Array.from({ length: 101 }, () => fair));

    const first = renderHook(() => useConditionBands());
    await waitFor(() => expect(consoleError).toHaveBeenCalledTimes(1));
    expect(first.result.current(90)).toBeUndefined();

    const second = renderHook(() => useConditionBands());
    await waitFor(() => expect(second.result.current(90)).toEqual(fair));
    expect(mockedBands).toHaveBeenCalledTimes(2);
    consoleError.mockRestore();
  });
});
