import { parseCapture, analyzeFrames, frameEnvelope } from './frame-capture.mjs';
import type { Capture } from './frame-capture.mjs';

let capture: Capture | null = null;
self.onmessage = (
  event: MessageEvent<
    { type: 'parse'; text: string } | { type: 'select'; key: string; budget: number }
  >,
) => {
  try {
    const data = event.data;
    if (data.type === 'parse') {
      capture = parseCapture(data.text);
      self.postMessage({
        type: 'parsed',
        metric: capture.metric,
        streams: capture.streams.map(({ samples, ...stream }) => ({
          ...stream,
          count: samples.length,
        })),
      });
    } else {
      const stream = capture?.streams.find((item) => item.key === data.key);
      if (!stream) throw Error('Unknown capture stream.');
      self.postMessage({
        type: 'analysis',
        key: data.key,
        budget: data.budget,
        summary: analyzeFrames(stream.samples, data.budget),
        envelope: frameEnvelope(stream.samples),
      });
    }
  } catch (error) {
    self.postMessage({
      type: 'error',
      message: error instanceof Error ? error.message : 'Could not analyze capture.',
    });
  }
};
