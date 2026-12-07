/** Public wake protocol v1. No match state or credentials are accepted here. */
export function subscribeTournamentUpdates({
  url,
  refresh,
  onMode = () => {},
  Socket = globalThis.WebSocket,
  doc = globalThis.document,
  timers = globalThis,
  random = Math.random,
}) {
  let stopped = false,
    socket = null,
    retry = null,
    pending = null,
    timeout = null,
    busy = false,
    again = false,
    failures = 0;
  const visible = () => !doc || doc.visibilityState !== 'hidden';
  const refreshNow = async () => {
    if (stopped || !visible()) return;
    if (busy) {
      again = true;
      return;
    }
    busy = true;
    try {
      await refresh();
    } catch {
      /* consumer reports its own failure */
    } finally {
      busy = false;
      if (again && !stopped) {
        again = false;
        schedule();
      }
    }
  };
  function schedule() {
    if (stopped || !visible() || pending !== null) return;
    pending = timers.setTimeout(
      () => {
        pending = null;
        void refreshNow();
      },
      250 + Math.floor(random() * 500),
    );
  }
  function reconnect() {
    if (stopped || retry !== null) return;
    onMode('polling');
    const delay = Math.min(60000, 5000 * 2 ** Math.min(failures++, 4));
    retry = timers.setTimeout(
      () => {
        retry = null;
        connect();
      },
      delay + Math.floor(random() * 1000),
    );
  }
  function connect() {
    if (stopped || socket || !visible() || typeof Socket !== 'function') {
      if (!stopped) reconnect();
      return;
    }
    onMode('connecting');
    let ws;
    try {
      ws = new Socket(url);
    } catch {
      reconnect();
      return;
    }
    socket = ws;
    function lost() {
      if (socket !== ws) return;
      socket = null;
      if (timeout !== null) {
        timers.clearTimeout(timeout);
        timeout = null;
      }
      try {
        ws.close();
      } catch {}
      reconnect();
    }
    timeout = timers.setTimeout(lost, 10000);
    ws.onopen = () => {
      if (stopped || socket !== ws) return;
      if (timeout !== null) {
        timers.clearTimeout(timeout);
        timeout = null;
      }
      failures = 0;
      onMode('live');
      schedule();
    };
    ws.onmessage = (e) => {
      if (socket === ws && typeof e.data === 'string' && e.data === 'tournaments.changed.v1')
        schedule();
    };
    ws.onclose = lost;
    ws.onerror = lost;
  }
  const interval = timers.setInterval(schedule, 30000);
  const resume = () => {
    if (visible()) {
      schedule();
      if (!socket && retry === null) connect();
    }
  };
  doc?.addEventListener('visibilitychange', resume);
  connect();
  return () => {
    stopped = true;
    again = false;
    for (const timer of [retry, pending, timeout]) if (timer !== null) timers.clearTimeout(timer);
    timers.clearInterval(interval);
    doc?.removeEventListener('visibilitychange', resume);
    const ws = socket;
    socket = null;
    try {
      ws?.close();
    } catch {}
  };
}
