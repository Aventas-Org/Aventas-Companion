/**
 * Captures crates/core/fixtures/riot.json: what the website makes of a made-up
 * match in Riot's own format, and its reply about a teammate. `cargo test` then
 * shows whether this client can still read both.
 *
 *   bun scripts/capture-riot-fixtures.ts ../Aventas-website
 */
import { Database } from "bun:sqlite";
import { resolve } from "node:path";

const site = resolve(process.argv[2] ?? "../Aventas-website");
const { applyCompanionSchema } = await import(`${site}/functions/api/companion-schema.ts`);
const { readRiotMatch, duelsOf } = await import(`${site}/functions/api/companion-riot-match.ts`);
const { id, riotMatch } = await import(`${site}/functions/api/companion-riot-fixture.ts`);
const { ensureTeammateSchema, teammatesRouter } = await import(`${site}/functions/api/companion-teammates.ts`);

const db = new Database(":memory:");
const env = {
  DB: {
    prepare(sql: string) {
      let bound: any[] = [];
      const statement = {
        bind(...values: any[]) { bound = values; return statement; },
        async run() { return { success: true, meta: { changes: db.query(sql).run(...bound).changes } }; },
        async first() { return db.query(sql).get(...bound) ?? null; },
        async all() { return { results: db.query(sql).all(...bound) }; },
      };
      return statement;
    },
    batch: (statements: { run(): Promise<unknown> }[]) => Promise.all(statements.map((s) => s.run())),
  },
};
await applyCompanionSchema(env);
await ensureTeammateSchema(env);
const members = [0, 1];
for (const seat of members) {
  db.run("INSERT INTO companion_users (id, email, display_name, riot_game_name, riot_tagline, created_at, updated_at) VALUES (?1, ?2, ?1, ?1, 'AVNT', 1, 1)",
    [`Nova${seat}`, `${seat}@example.invalid`]);
  for (const name of seat === 0 ? ["m1", "m2"] : ["m1"]) {
    const m = readRiotMatch(riotMatch(name), name, id(seat));
    const own = m.lobby.players.find((player: any) => player.you);
    const row = { id: `${name}-${seat}`, match_id: name, user_id: `Nova${seat}`, map: m.map, queue: "competitive", result: m.result, agent: own.agent,
      kills: own.kills, deaths: own.deaths, assists: own.assists, rounds_won: m.roundsWon, rounds_lost: m.roundsLost, acs: own.acs, adr: own.adr,
      headshot_pct: own.headshotPercent, played_at: Date.UTC(2026, 5, 1), created_at: 1 };
    const keys = Object.keys(row);
    db.run(`INSERT INTO companion_matches (${keys.join(", ")}) VALUES (${keys.map(() => "?").join(", ")})`, Object.values(row) as any[]);
  }
}
db.run("INSERT INTO companion_teammates (id, user_a, user_b, created_at) VALUES ('pair', 'Nova0', 'Nova1', 1780000000000)");
const reply: Response = await teammatesRouter(env, new Request("https://site.test/api/companion/teammates"), { id: "Nova0", is_demo: 0 });
if (!reply.ok) throw new Error(`teammates: HTTP ${reply.status}`);

const match = readRiotMatch(riotMatch("m1"), "m1", id(0));
const out = resolve(import.meta.dir, "../crates/core/fixtures/riot.json");
await Bun.write(out, JSON.stringify({ lobby: match.lobby, duels: duelsOf("m1", match.map, match.lobby), teammates: await reply.json() }));
console.log(`Written to ${out}`);
