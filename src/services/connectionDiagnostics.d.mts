export interface ConnectionSummary {
  attempts: number;
  successes: number;
  failures: number;
  medianMs: number | null;
  variationMs: number | null;
  minMs: number | null;
  maxMs: number | null;
}
export function summarizeConnection(samples: readonly (number | null)[]): ConnectionSummary;
