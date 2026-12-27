/**
 * Captures crates/core/fixtures/companion-api.json from the website's real
 * Companion handlers and demo seed, over in-memory SQLite. Run it whenever the
 * API changes; `cargo test` then shows whether this client still decodes it.
 * Also writes what the site's own code makes of the sample matches: reviews.json
 * has each match review, and grind.json the level, missions and badges by day.
 *
 *   bun scripts/capture-api-fixtures.ts ../Aventas-website
 */
import { Database } from "bun:sqlite";
import { resolve } from "node:path";

// Weeks and days in grind.json are UTC, wherever this runs.
process.env.TZ = "UTC";

const site = resolve(process.argv[2] ?? "../Aventas-website");
const { companionRouter } = await import(`${site}/functions/api/companion.ts`);
const { seedCompanionDemo, DEMO_PLAYER_EMAIL } = await import(`${site}/src/companion/seed.ts`);
const { COMPANION_SCHEMA_STATEMENTS } = await import(`${site}/functions/api/companion-schema.ts`);

const { PRO_SCHEMA_STATEMENTS } = await import(`${site}/functions/api/companion-pro.ts`);
const { reviewMatch } = await import(`${site}/src/companion/lib/match-review.mjs`);
const { buildGrind, weekStart } = await import(`${site}/src/companion/lib/grind.mjs`);

const db = new Database(":memory:");
const d1 = {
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
};
for (const sql of [...COMPANION_SCHEMA_STATEMENTS, ...PRO_SCHEMA_STATEMENTS]) db.run(sql);
await seedCompanionDemo(d1);

const env = { DB: d1, DEMO_USER_ID: DEMO_PLAYER_EMAIL };
async function get(path: string): Promise<any> {
  const response: Response = await companionRouter(env, new Request(`https://site.test/api/companion/${path}`));
  if (!response.ok) throw new Error(`${path}: HTTP ${response.status}`);
  return response.json();
}

// The sample player has Pro, so its features can be looked at.
const { id: member } = db.query("SELECT id FROM companion_users").get() as { id: string };
db.run("INSERT INTO companion_pro VALUES (?1, 'gift', ?2, 'sample', ?3)", [member, Date.now() + 30 * 86_400_000, Date.now()]);
db.run("INSERT INTO companion_pro_prefs VALUES (?1, 'teal', 'Entry Fragger', 'heater', ?2)", [member, Date.now()]);

const bundle: Record<string, unknown> = {};
for (const path of ["profile", "dashboard", "insights", "pro"]) bundle[path] = await get(path);
for (const period of ["10", "20", "50", "all"]) {
  for (const path of ["agents", "maps", "progress"]) bundle[`${path}?period=${period}`] = await get(`${path}?period=${period}`);
  bundle[`analytics?window=${period}`] = await get(`analytics?window=${period}`);
}
const matches = await get("matches?limit=500");
bundle.matches = matches;
for (const match of matches.matches) bundle[`matches/${match.id}`] = await get(`matches/${match.id}`);

const reviews = matches.matches.map((match: { id: string }) => reviewMatch(matches.matches, match.id));
// Now, and an hour after each match. Then the same matches moved on by ever
// more weeks, because the week picks the missions and few come up in a season.
const captured = (bundle.profile as any).player.lastUpdated;
const WEEK = 7 * 86_400_000;
const looks = [
  { now: captured, moved: 0 },
  ...matches.matches.map((match: { playedAt: number }) => ({ now: match.playedAt + 3_600_000, moved: 0 })),
  ...Array.from({ length: 40 }, (_, step) => ({ now: captured + step * 13 * WEEK, moved: step * 13 * WEEK })),
];
const days = looks.map(({ now, moved }) => {
  const games = matches.matches.map((match: { playedAt: number }) => ({ ...match, playedAt: match.playedAt + moved }));
  const { matches: count, totalXp, level, streaks, missions, badges, agents, roles } = buildGrind(games, now, null);
  const rest = moved ? {} : { badges, agents, roles };
  return { now, moved, week: weekStart(now), matches: count, totalXp, level, streaks, missions, ...rest };
});

// Player search excludes demo rows, so list the player for these reads only.
// Ember is a second sample player, made by changing a copy of the first, so
// there is someone to compare with.
db.run("CREATE TEMP TABLE u AS SELECT * FROM companion_users");
db.run(`UPDATE u SET id = 'sample-ember', email = 'ember@sample.invalid', display_name = 'Ember', riot_game_name = 'Ember',
  riot_puuid = 'sample-ember', account_level = 164, rank_tier = 'Ascendant', rank_division = 1, rank_rr = 41,
  peak_tier = 'Ascendant', peak_division = 3, peak_rr = 12`);
db.run("INSERT INTO companion_users SELECT * FROM u");
db.run("CREATE TEMP TABLE m AS SELECT * FROM companion_matches");
db.run(`UPDATE m SET id = 'e' || id, match_id = 'e' || match_id, user_id = 'sample-ember', kills = max(kills - 1, 5), assists = assists + 4,
  acs = acs - 11, adr = adr - 6, headshot_pct = headshot_pct + 4,
  agent = CASE agent WHEN 'Jett' THEN 'Omen' WHEN 'Raze' THEN 'Sova' WHEN 'Omen' THEN 'Jett' ELSE agent END,
  map = CASE map WHEN 'Haven' THEN 'Lotus' WHEN 'Lotus' THEN 'Haven' ELSE map END`);
db.run("INSERT INTO companion_matches SELECT * FROM m");
db.run("UPDATE companion_users SET is_public = 1, is_demo = 0");
const found = [await get("players?q=nova"), await get("players?q=ember")].flatMap((reply) => reply.players);
bundle.players = { query: "", count: found.length, players: found };
for (const { handle } of found) bundle[`players/${handle}`] = await get(`players/${handle}`);
db.run("DELETE FROM companion_matches WHERE user_id = 'sample-ember'");
db.run("DELETE FROM companion_users WHERE id = 'sample-ember'");

db.run("DELETE FROM companion_pro");
// A new member: the row companionUser() creates on first visit, no matches.
db.run("DELETE FROM companion_matches");
for (const table of ["agent_stats", "map_stats", "rank_history", "insights"]) db.run(`DELETE FROM companion_${table}`);
db.run(`UPDATE companion_users SET riot_puuid = NULL, riot_game_name = NULL, riot_tagline = NULL, display_name = 'New member',
  account_level = 0, rank_tier = 'Iron', rank_division = 1, rank_rr = 0, peak_tier = 'Iron', peak_division = 1, peak_rr = 0`);
for (const path of ["profile", "dashboard", "insights", "pro", "agents", "maps", "progress", "analytics", "matches"]) {
  bundle[`empty:${path}`] = await get(path);
}

const out = resolve(import.meta.dir, "../crates/core/fixtures/companion-api.json");
await Bun.write(out, JSON.stringify(bundle));
await Bun.write(resolve(out, "../reviews.json"), JSON.stringify(reviews));
await Bun.write(resolve(out, "../grind.json"), JSON.stringify({ captured, days }));
console.log(`${Object.keys(bundle).length} responses written to ${out}`);
