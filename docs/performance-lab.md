# Performance Lab: imported frame captures

Export a CSV from a compatible PresentMon capture tool, select the file in Gaming Utilities, choose the application/process/swap-chain stream, and compare frame timings. Supported interval headers: MsBetweenPresents, FrameTime, MsBetweenAppStart (milliseconds). When multiple are present, preference is in that order. Do not compare different metric types. A stream is not proof that the capture represents VALORANT.

All processing is local in a dedicated web worker with bounded inputs, no telemetry upload or game process access. The graph uses min/max bins to preserve spikes. FPS = 1000 / mean interval. Low FPS = reciprocal mean of the slowest ceil(n × fraction) frame intervals, requiring 100/1000 samples respectively. Percentiles use nearest rank. Spikes use max(50ms, 3× median), a descriptive heuristic. Invalid intervals are excluded and counted. Baseline comparison is in-memory and cleared on closing the page. No live FPS measurement, display FPS, GPU bottleneck diagnosis, or automatic overlay is claimed.

Before release verify actual PresentMon exports on Windows, worker CSP, large-file responsiveness, multiple streams, malformed data and equivalent-run comparisons. Live ETW capture and game policy validation are separate steps.
