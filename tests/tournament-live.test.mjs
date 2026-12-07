import test from 'node:test';
import assert from 'node:assert/strict';
import { subscribeTournamentUpdates } from '../src/services/tournament-live.mjs';

function harness() {
  let time = 0,
    serial = 0;
  const scheduled = new Map(),
    sockets = [],
    modes = [];
  const timers = {
    setTimeout(fn, delay) {
      const id = ++serial;
      scheduled.set(id, { fn, at: time + delay, period: 0 });
      return id;
    },
    clearTimeout(id) {
      scheduled.delete(id);
    },
    setInterval(fn, delay) {
      const id = ++serial;
      scheduled.set(id, { fn, at: time + delay, period: delay });
      return id;
    },
    clearInterval(id) {
      scheduled.delete(id);
    },
  };
  class Socket {
    constructor(url) {
      this.url = url;
      sockets.push(this);
    }
    close() {
      this.closed = true;
    }
  }
  async function tick(ms) {
    const target = time + ms;
    while (true) {
      const next = [...scheduled.entries()].sort((a, b) => a[1].at - b[1].at)[0];
      if (!next || next[1].at > target) break;
      const [id, task] = next;
      time = task.at;
      if (task.period) task.at += task.period;
      else scheduled.delete(id);
      task.fn();
      await Promise.resolve();
      await Promise.resolve();
    }
    time = target;
  }
  let reads = 0;
  const stop = subscribeTournamentUpdates({
    url: 'wss://aventasgaming.com/api/live/tournaments',
    Socket,
    doc: null,
    timers,
    random: () => 0,
    refresh: async () => {
      reads++;
    },
    onMode: (m) => modes.push(m),
  });
  return {
    sockets,
    modes,
    tick,
    stop,
    get reads() {
      return reads;
    },
    scheduled,
  };
}
test('open and valid wakes coalesce, foreign messages are ignored', async () => {
  const h = harness(),
    s = h.sockets[0];
  s.onopen();
  s.onmessage({ data: 'tournaments.changed.v1' });
  s.onmessage({ data: 'tournaments.changed.v1' });
  await h.tick(250);
  assert.equal(h.reads, 1);
  s.onmessage({ data: '{"score":99}' });
  await h.tick(1000);
  assert.equal(h.reads, 1);
  h.stop();
  assert.equal(h.scheduled.size, 0);
  assert.equal(s.closed, true);
});
test('reconnect refreshes and polling survives lost connection', async () => {
  const h = harness();
  h.sockets[0].onerror();
  assert.equal(h.modes.at(-1), 'polling');
  await h.tick(5000);
  assert.equal(h.sockets.length, 2);
  h.sockets[1].onopen();
  await h.tick(250);
  assert.equal(h.reads, 1);
  await h.tick(25000);
  assert.equal(h.reads, 2);
  h.stop();
});
test('handshake timeout closes failed connection and backs off', async () => {
  const h = harness();
  await h.tick(10000);
  assert.equal(h.sockets[0].closed, true);
  await h.tick(5000);
  assert.equal(h.sockets.length, 2);
  h.stop();
});
