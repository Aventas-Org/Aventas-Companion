import test from 'node:test';
import assert from 'node:assert/strict';
import { validBracket } from '../src/services/tournamentContract.mjs';

const teams = ['Alpha', 'Beta', 'Gamma', 'Delta'].map((name) => ({ id: name, name }));
const match = (id, round, slot, teamA, teamB) => ({
  id,
  round,
  slot,
  teamA,
  teamB,
  scoreA: 0,
  scoreB: 0,
  status: 'scheduled',
  bestOf: 1,
});
const fixture = {
  tournament: {
    slug: 'summer-finals',
    name: 'Summer Finals',
    status: 'upcoming',
    format: 'round_robin',
  },
  teams,
  provisional: true,
  matches: [
    match('1', 1, 0, 'Alpha', 'Delta'),
    match('2', 1, 1, 'Beta', 'Gamma'),
    match('3', 2, 0, 'Alpha', 'Gamma'),
    match('4', 2, 1, 'Delta', 'Beta'),
    match('5', 3, 0, 'Alpha', 'Beta'),
    match('6', 3, 1, 'Gamma', 'Delta'),
  ],
};
test('accepts website round robin fixture without a grand final', () =>
  assert.equal(validBracket(fixture, 'summer-finals'), true));
test('rejects duplicate pair, wrong team, repeated round team and duplicate id', () => {
  for (const invalid of [
    match('7', 4, 0, 'Alpha', 'Delta'),
    match('7', 4, 0, 'Alpha', 'Unknown'),
    match('7', 1, 2, 'Alpha', 'Gamma'),
    match('1', 4, 0, 'Alpha', 'Beta'),
  ])
    assert.equal(
      validBracket({ ...fixture, matches: [...fixture.matches, invalid] }, 'summer-finals'),
      false,
    );
});
test('still rejects round robin payload mislabeled as single elimination', () =>
  assert.equal(
    validBracket(
      { ...fixture, tournament: { ...fixture.tournament, format: 'single_elimination' } },
      'summer-finals',
    ),
    false,
  ));
