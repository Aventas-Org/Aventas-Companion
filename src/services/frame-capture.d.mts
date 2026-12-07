export const MAX_CAPTURE_BYTES: number;
export interface CaptureStream {
  key: string;
  application: string;
  processId: string;
  swapChain: string;
  samples: number[];
  invalid: number;
}
export interface Capture {
  metric: string;
  streams: CaptureStream[];
}
export interface FrameSummary {
  count: number;
  durationMs: number;
  averageFps: number;
  p50: number;
  p95: number;
  p99: number;
  low1: number | null;
  low01: number | null;
  budgetMisses: number;
  spikes: number;
  threshold: number;
}
export function parseCapture(text: string): Capture;
export function analyzeFrames(samples: number[], budget?: number): FrameSummary;
export function frameEnvelope(
  samples: number[],
  bins?: number,
): Array<{ min: number; max: number }>;
