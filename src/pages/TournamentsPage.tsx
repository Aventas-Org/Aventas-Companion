import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { validTournament, validBracket } from '../services/tournamentContract.mjs';
import { subscribeTournamentUpdates } from '../services/tournament-live.mjs';
import type { Tournament, Match, Bracket } from '../services/tournamentContract.mjs';
import {
  PageHeader,
  SectionHeading,
  Signal,
  EmptyWorkspace,
  LoadingWorkspace,
  ErrorWorkspace,
  WorkspaceTabs,
  formatStamp,
} from '../components/WorkspaceUI';

type Filter = 'all' | 'live' | 'upcoming' | 'completed';
type ListState = { phase: 'loading' | 'ready' | 'error'; rows: Tournament[] };
type DetailState = { phase: 'loading' | 'ready' | 'error'; data: Bracket | null };
const FILTERS: { id: Filter; name: string }[] = [
  { id: 'all', name: 'All events' },
  { id: 'live', name: 'Live' },
  { id: 'upcoming', name: 'Upcoming' },
  { id: 'completed', name: 'Completed' },
];
const timeline = (start?: number) => (start ? formatStamp(start) : 'Date to be announced');
const teamCount = (t: Tournament) => t.registeredTeams ?? t.teamCount;

const humanDate = (date?: number) =>
  typeof date === 'number' && date > 0 && Number.isFinite(date)
    ? new Date(date).toLocaleString(undefined, {
        day: 'numeric',
        month: 'short',
        hour: 'numeric',
        minute: '2-digit',
      })
    : 'Schedule to be announced';
const stage = (round: number, finalRound: number) =>
  round === finalRound
    ? 'Grand final'
    : round === finalRound - 1
      ? 'Semifinals'
      : round === finalRound - 2
        ? 'Quarterfinals'
        : 'Round ' + round;
const statusLabel = (value: string) =>
  value === 'live' ? 'Live' : value === 'completed' ? 'Finished' : 'Upcoming';

const formatLabel = (format?: string) =>
  format === 'double_elimination'
    ? 'Double elimination'
    : format === 'round_robin'
      ? 'Round robin'
      : format === 'single_elimination'
        ? 'Single elimination'
        : format
          ? format.replace(/_/g, ' ')
          : null;

type DoubleElimLane = 'upper' | 'lower' | 'grand_final';
type DoubleElimMatch = Match & {
  bracket?: DoubleElimLane;
  lane?: DoubleElimLane;
  side?: DoubleElimLane;
};

type RoundRobinRow = {
  rank: number;
  name: string;
  played: number;
  wins: number;
  losses: number;
  pointsFor: number;
  pointsAgainst: number;
  diff: number;
};

function computeRoundRobinStandings(bracket: Bracket): RoundRobinRow[] {
  const names = new Set<string>(bracket.teams.map((t) => t.name).filter(Boolean));
  for (const m of bracket.matches) {
    if (m.teamA) names.add(m.teamA);
    if (m.teamB) names.add(m.teamB);
  }
  const rows = new Map<string, RoundRobinRow>(
    Array.from(names, (name) => [
      name,
      {
        rank: 0,
        name,
        played: 0,
        wins: 0,
        losses: 0,
        pointsFor: 0,
        pointsAgainst: 0,
        diff: 0,
      },
    ]),
  );

  for (const m of bracket.matches) {
    if (m.status !== 'completed' || m.scoreA === m.scoreB) continue;
    const a = rows.get(m.teamA);
    const b = rows.get(m.teamB);
    if (!a || !b) continue;
    a.played += 1;
    b.played += 1;
    a.pointsFor += m.scoreA;
    a.pointsAgainst += m.scoreB;
    b.pointsFor += m.scoreB;
    b.pointsAgainst += m.scoreA;
    if (m.scoreA > m.scoreB) {
      a.wins += 1;
      b.losses += 1;
    } else {
      b.wins += 1;
      a.losses += 1;
    }
  }

  const sorted = Array.from(rows.values())
    .map((r) => ({ ...r, diff: r.pointsFor - r.pointsAgainst }))
    .sort(
      (a, b) =>
        b.wins - a.wins ||
        b.diff - a.diff ||
        b.pointsFor - a.pointsFor ||
        a.name.localeCompare(b.name),
    );

  sorted.forEach((row, index) => {
    const prev = sorted[index - 1];
    row.rank = prev && prev.wins === row.wins && prev.diff === row.diff ? prev.rank : index + 1;
  });

  return sorted;
}

function SelectedMatchBanner({ match, stageLabel }: { match: Match; stageLabel: string }) {
  return (
    <div className="a-panel grid items-center gap-4 p-5 md:grid-cols-[minmax(0,1fr)_auto]">
      <div>
        <p className="a-eyebrow">Selected match / {stageLabel}</p>
        <p className="mt-2 font-display text-[18px] font-semibold text-ink">
          {match.teamA || 'TBD'} <span className="mx-1 text-ink-muted">vs</span>{' '}
          {match.teamB || 'TBD'}
        </p>
        <p className="mt-2 text-[12px] text-ink-muted">
          {humanDate(match.scheduledAt)} · Best of {match.bestOf || '—'} ·{' '}
          {statusLabel(match.status)}
        </p>
      </div>
      <div className="flex items-center gap-3">
        <span className="a-chip" data-tone={match.status === 'live' ? 'live' : 'neutral'}>
          {statusLabel(match.status)}
        </span>
        <span className="a-number text-[21px] text-ink">
          {match.status === 'completed' || match.status === 'live'
            ? match.scoreA + ' : ' + match.scoreB
            : '— : —'}
        </span>
      </div>
    </div>
  );
}

function MatchCard({
  match,
  active,
  onSelect,
}: {
  match: Match;
  active: boolean;
  onSelect: () => void;
}) {
  const showScore = match.status === 'completed' || match.status === 'live';
  const scoreA = showScore ? match.scoreA : null;
  const scoreB = showScore ? match.scoreB : null;
  const winA =
    match.status === 'completed' && scoreA !== null && scoreB !== null && scoreA > scoreB;
  const winB =
    match.status === 'completed' && scoreA !== null && scoreB !== null && scoreB > scoreA;

  return (
    <button
      type="button"
      onClick={onSelect}
      aria-pressed={active}
      aria-label={`Match ${match.slot + 1}: ${match.teamA || 'TBD'} versus ${match.teamB || 'TBD'}; ${statusLabel(match.status)}`}
      className={
        'group block h-[104px] w-[238px] overflow-hidden rounded-[9px] border text-left transition-[border-color,background] duration-150 ' +
        (active
          ? 'border-accent bg-accent/[0.065]'
          : 'border-line bg-panel hover:border-ink-muted/50')
      }
    >
      <div className="flex h-[39px] items-center justify-between gap-3 border-b border-line/60 px-3">
        <span
          className={
            'min-w-0 truncate text-[12px] ' +
            (winA ? 'font-bold text-ink' : 'font-medium text-ink-muted')
          }
        >
          {match.teamA || 'To be decided'}
        </span>
        <span className={'a-number text-[16px] ' + (winA ? 'text-win' : 'text-ink')}>
          {scoreA ?? '—'}
        </span>
      </div>
      <div className="flex h-[39px] items-center justify-between gap-3 border-b border-line/60 px-3">
        <span
          className={
            'min-w-0 truncate text-[12px] ' +
            (winB ? 'font-bold text-ink' : 'font-medium text-ink-muted')
          }
        >
          {match.teamB || 'To be decided'}
        </span>
        <span className={'a-number text-[16px] ' + (winB ? 'text-win' : 'text-ink')}>
          {scoreB ?? '—'}
        </span>
      </div>
      <div className="flex h-[26px] items-center justify-between px-3 text-[10px]">
        <span
          className={'font-semibold ' + (match.status === 'live' ? 'text-win' : 'text-ink-muted')}
        >
          {match.status === 'live'
            ? '● Live'
            : match.status === 'completed'
              ? 'Final'
              : 'Awaiting play'}
        </span>
        <span className="text-ink-muted">Match {match.slot + 1}</span>
      </div>
    </button>
  );
}

function RoundRobinBracket({
  bracket,
  selected,
  onSelect,
}: {
  bracket: Bracket;
  selected: string | null;
  onSelect: (id: string) => void;
}) {
  const [roundFilter, setRoundFilter] = useState<number | 'all'>('all');
  const standings = useMemo(() => computeRoundRobinStandings(bracket), [bracket]);
  const rounds = useMemo(
    () => Array.from(new Set(bracket.matches.map((m) => m.round))).sort((a, b) => a - b),
    [bracket.matches],
  );
  const completedMatches = bracket.matches.filter((m) => m.status === 'completed').length;
  const visibleRounds =
    roundFilter === 'all' ? rounds : rounds.filter((round) => round === roundFilter);
  const details =
    bracket.matches.find((m) => m.id === selected) ??
    bracket.matches.find((m) => m.status === 'live') ??
    bracket.matches[0];

  return (
    <section className="space-y-4" aria-label="Official round robin standings and fixtures">
      <div className="a-panel overflow-hidden">
        <div className="flex flex-wrap items-center justify-between gap-3 border-b border-line px-5 py-4">
          <div>
            <h3 className="font-display text-[17px] font-semibold text-ink">
              Round-robin standings
            </h3>
            <p className="mt-1 text-[11px] text-ink-muted">
              Sorted by wins, then score differential · Equal records share a rank
            </p>
          </div>
          <div className="flex items-center gap-2 text-[11px] text-ink-muted">
            <span className="a-chip">{standings.length} teams</span>
            <span className="a-chip">
              {completedMatches}/{bracket.matches.length} final
            </span>
          </div>
        </div>
        {standings.length ? (
          <div className="overflow-x-auto">
            <table className="a-table">
              <thead>
                <tr>
                  <th scope="col" className="w-[64px]">
                    Rank
                  </th>
                  <th scope="col">Team</th>
                  <th scope="col" className="text-right">
                    P
                  </th>
                  <th scope="col" className="text-right">
                    W
                  </th>
                  <th scope="col" className="text-right">
                    L
                  </th>
                  <th scope="col" className="text-right">
                    Pts
                  </th>
                  <th scope="col" className="text-right">
                    +/−
                  </th>
                </tr>
              </thead>
              <tbody>
                {standings.map((row) => {
                  const leader = row.rank === 1 && row.wins > 0;
                  return (
                    <tr key={row.name}>
                      <td className="font-mono text-[12px]">
                        <span
                          className={
                            leader ? 'font-bold text-accent' : 'font-medium text-ink-muted'
                          }
                        >
                          #{row.rank}
                        </span>
                      </td>
                      <th
                        scope="row"
                        className="min-w-[160px] font-display text-[13px] font-semibold text-ink"
                      >
                        {row.name}
                      </th>
                      <td className="text-right text-ink-muted">{row.played}</td>
                      <td className="text-right font-semibold text-win">{row.wins}</td>
                      <td className="text-right font-semibold text-loss">{row.losses}</td>
                      <td className="text-right text-ink-muted">
                        {row.pointsFor} : {row.pointsAgainst}
                      </td>
                      <td
                        className={
                          'text-right font-semibold ' +
                          (row.diff > 0
                            ? 'text-win'
                            : row.diff < 0
                              ? 'text-loss'
                              : 'text-ink-muted')
                        }
                      >
                        {row.diff > 0 ? `+${row.diff}` : row.diff}
                      </td>
                    </tr>
                  );
                })}
              </tbody>
            </table>
          </div>
        ) : (
          <p className="px-5 py-8 text-center text-[12px] text-ink-muted">
            Registered teams will appear in the standings table once published.
          </p>
        )}
      </div>

      <div className="a-panel overflow-hidden">
        <div className="flex flex-wrap items-center justify-between gap-3 border-b border-line px-5 py-4">
          <div>
            <h3 className="font-display text-[17px] font-semibold text-ink">
              {bracket.provisional
                ? 'Provisional round-robin fixtures'
                : 'Official round-robin fixtures'}
            </h3>
            <p className="mt-1 text-[11px] text-ink-muted">
              {bracket.provisional
                ? 'Website preview · Pairings can change until registration closes.'
                : 'Website pairings and confirmed scores across every round.'}
            </p>
          </div>
          {rounds.length > 1 && (
            <div
              className="flex flex-wrap items-center gap-1.5"
              role="group"
              aria-label="Filter rounds"
            >
              <button
                type="button"
                onClick={() => setRoundFilter('all')}
                className={
                  'rounded-[6px] border px-2.5 py-1 text-[11px] font-semibold transition-colors ' +
                  (roundFilter === 'all'
                    ? 'border-accent/50 bg-accent/15 text-ink'
                    : 'border-line bg-elevated/60 text-ink-muted hover:text-ink')
                }
              >
                All ({rounds.length})
              </button>
              {rounds.map((round) => (
                <button
                  key={round}
                  type="button"
                  onClick={() => setRoundFilter(round)}
                  className={
                    'rounded-[6px] border px-2.5 py-1 font-mono text-[11px] font-semibold transition-colors ' +
                    (roundFilter === round
                      ? 'border-accent/50 bg-accent/15 text-ink'
                      : 'border-line bg-elevated/60 text-ink-muted hover:text-ink')
                  }
                >
                  R{round}
                </button>
              ))}
            </div>
          )}
        </div>
        <div className="space-y-6 p-5">
          {!rounds.length && (
            <p className="text-[12px] text-ink-muted">No fixtures published yet.</p>
          )}
          {visibleRounds.map((round) => {
            const roundMatches = bracket.matches
              .filter((m) => m.round === round)
              .sort((a, b) => a.slot - b.slot);
            const roundDone = roundMatches.filter((m) => m.status === 'completed').length;
            return (
              <div key={round} className="space-y-3">
                <div className="flex items-baseline justify-between border-b border-line/70 pb-2">
                  <h4 className="font-display text-[14px] font-semibold text-ink">Round {round}</h4>
                  <span className="font-mono text-[11px] text-ink-muted">
                    {roundDone}/{roundMatches.length} completed
                  </span>
                </div>
                <div className="flex flex-wrap gap-3">
                  {roundMatches.map((match) => (
                    <MatchCard
                      key={match.id}
                      match={match}
                      active={details?.id === match.id}
                      onSelect={() => onSelect(match.id)}
                    />
                  ))}
                </div>
              </div>
            );
          })}
        </div>
      </div>

      {details && <SelectedMatchBanner match={details} stageLabel={`Round ${details.round}`} />}
    </section>
  );
}

const doubleElimStage = (lane: DoubleElimLane, round: number, maxRound: number, slot: number) => {
  if (lane === 'grand_final') return slot > 0 ? 'Grand final reset' : 'Grand final';
  const prefix = lane === 'upper' ? 'UB' : 'LB';
  if (maxRound >= 2 && round === maxRound) return `${prefix} final`;
  if (maxRound >= 3 && round === maxRound - 1) return `${prefix} semifinal`;
  return `${prefix} round ${round}`;
};

function BracketTreeLane({
  title,
  badge,
  matches,
  lane,
  selectedId,
  onSelect,
}: {
  title: string;
  badge: string;
  matches: Match[];
  lane: 'upper' | 'lower';
  selectedId: string | null;
  onSelect: (id: string) => void;
}) {
  const cardWidth = 238;
  const cardHeight = 104;
  const columnWidth = 324;
  const unit = 132;
  const headerOffset = 54;

  const rounds = useMemo(
    () => Array.from(new Set(matches.map((m) => m.round))).sort((a, b) => a - b),
    [matches],
  );
  const maxRound = rounds[rounds.length - 1] ?? 1;

  const { positions, connectors, boardWidth, boardHeight } = useMemo(() => {
    const pos = new Map<string, { x: number; y: number }>();
    const edges: Array<{ id: string; fromX: number; fromY: number; toX: number; toY: number }> = [];
    const byRound = new Map<number, Match[]>();
    for (const m of matches) {
      const list = byRound.get(m.round) ?? [];
      list.push(m);
      byRound.set(m.round, list);
    }
    for (const list of byRound.values()) {
      list.sort((a, b) => a.slot - b.slot);
    }

    const posByRoundSlot = new Map<string, number>();
    rounds.forEach((round, roundIndex) => {
      const list = byRound.get(round) ?? [];
      const x = roundIndex * columnWidth;
      if (roundIndex === 0) {
        list.forEach((m, idx) => {
          const y = headerOffset + Math.max(m.slot, idx) * unit;
          pos.set(m.id, { x, y });
          posByRoundSlot.set(`${round}:${m.slot}`, y);
        });
        return;
      }

      const prevRound = rounds[roundIndex - 1];
      const prevList = byRound.get(prevRound) ?? [];
      const isConsolidation = list.length === prevList.length;

      list.forEach((m, idx) => {
        let y: number | undefined;
        if (isConsolidation) {
          y = posByRoundSlot.get(`${prevRound}:${m.slot}`);
        } else {
          const feederA = posByRoundSlot.get(`${prevRound}:${m.slot * 2}`);
          const feederB = posByRoundSlot.get(`${prevRound}:${m.slot * 2 + 1}`);
          if (feederA !== undefined && feederB !== undefined) {
            y = (feederA + feederB) / 2;
          } else if (feederA !== undefined) {
            y = feederA;
          } else if (feederB !== undefined) {
            y = feederB;
          }
        }
        if (y === undefined) {
          y = headerOffset + idx * unit * Math.pow(2, Math.min(roundIndex, 3));
        }
        pos.set(m.id, { x, y });
        posByRoundSlot.set(`${round}:${m.slot}`, y);
      });
    });

    for (let i = 0; i < rounds.length - 1; i++) {
      const currRound = rounds[i];
      const nextRound = rounds[i + 1];
      const currList = byRound.get(currRound) ?? [];
      const nextList = byRound.get(nextRound) ?? [];
      const isConsolidation = nextList.length === currList.length;
      const nextBySlot = new Map(nextList.map((m) => [m.slot, m]));

      for (const m of currList) {
        const targetSlot = isConsolidation ? m.slot : Math.floor(m.slot / 2);
        const target = nextBySlot.get(targetSlot);
        if (!target) continue;
        const from = pos.get(m.id);
        const to = pos.get(target.id);
        if (!from || !to) continue;
        edges.push({
          id: `${m.id}->${target.id}`,
          fromX: from.x + cardWidth,
          fromY: from.y + cardHeight / 2,
          toX: to.x,
          toY: to.y + cardHeight / 2,
        });
      }
    }

    const maxBottom = Math.max(240, ...Array.from(pos.values()).map((p) => p.y + cardHeight + 24));
    const width =
      rounds.length * cardWidth + Math.max(0, rounds.length - 1) * (columnWidth - cardWidth);
    return { positions: pos, connectors: edges, boardWidth: width, boardHeight: maxBottom };
  }, [matches, rounds]);

  return (
    <div className="a-panel overflow-hidden">
      <div className="flex flex-wrap items-center justify-between gap-3 border-b border-line px-5 py-4">
        <div className="flex items-center gap-2.5">
          <span
            className={
              'rounded-[5px] border px-2 py-0.5 font-mono text-[10px] font-bold uppercase tracking-[0.06em] ' +
              (lane === 'upper'
                ? 'border-accent/40 bg-accent/10 text-accent'
                : 'border-line bg-elevated text-ink-muted')
            }
          >
            {badge}
          </span>
          <h3 className="font-display text-[16px] font-semibold text-ink">{title}</h3>
        </div>
        <div className="flex items-center gap-3 text-[11px] text-ink-muted">
          <span>
            {rounds.length} round{rounds.length === 1 ? '' : 's'}
          </span>
          <span className="h-3 w-px bg-line" aria-hidden="true" />
          <span>
            {matches.length} match{matches.length === 1 ? '' : 'es'}
          </span>
        </div>
      </div>

      <div className="overflow-x-auto px-5 pb-5">
        <div className="relative mt-5" style={{ width: boardWidth, height: boardHeight }}>
          <svg
            aria-hidden="true"
            className="pointer-events-none absolute inset-0"
            width={boardWidth}
            height={boardHeight}
            fill="none"
          >
            {connectors.map((edge) => (
              <path
                key={edge.id}
                d={
                  edge.fromY === edge.toY
                    ? `M ${edge.fromX} ${edge.fromY} H ${edge.toX}`
                    : `M ${edge.fromX} ${edge.fromY} H ${edge.fromX + 28} V ${edge.toY} H ${edge.toX}`
                }
                stroke="currentColor"
                strokeWidth="1.5"
                className="text-ink-muted/35"
              />
            ))}
          </svg>

          {rounds.map((round, index) => (
            <div
              key={round}
              className="absolute top-0"
              style={{ left: index * columnWidth, width: cardWidth }}
            >
              <div className="flex h-[38px] items-baseline justify-between border-b border-line">
                <h4 className="font-display text-[13px] font-semibold capitalize text-ink">
                  {doubleElimStage(lane, round, maxRound, 0)}
                </h4>
                <span className="font-mono text-[10px] text-ink-muted">
                  {String(round).padStart(2, '0')}
                </span>
              </div>
            </div>
          ))}

          {matches.map((m) => {
            const coord = positions.get(m.id);
            if (!coord) return null;
            return (
              <div key={m.id} className="absolute" style={{ left: coord.x, top: coord.y }}>
                <MatchCard match={m} active={selectedId === m.id} onSelect={() => onSelect(m.id)} />
              </div>
            );
          })}
        </div>
      </div>
    </div>
  );
}

function DoubleEliminationBracket({
  bracket,
  selected,
  onSelect,
}: {
  bracket: Bracket;
  selected: string | null;
  onSelect: (id: string) => void;
}) {
  const [laneFilter, setLaneFilter] = useState<'all' | DoubleElimLane>('all');

  const { upper, lower, grandFinal, laneOf } = useMemo(() => {
    const u: Match[] = [];
    const l: Match[] = [];
    const gf: Match[] = [];
    const map = new Map<string, DoubleElimLane>();
    for (const raw of bracket.matches) {
      const m = raw as DoubleElimMatch;
      const lane: DoubleElimLane = m.bracket ?? m.lane ?? m.side ?? 'upper';
      map.set(m.id, lane);
      if (lane === 'lower') l.push(raw);
      else if (lane === 'grand_final') gf.push(raw);
      else u.push(raw);
    }
    u.sort((a, b) => a.round - b.round || a.slot - b.slot);
    l.sort((a, b) => a.round - b.round || a.slot - b.slot);
    gf.sort((a, b) => a.round - b.round || a.slot - b.slot);
    return { upper: u, lower: l, grandFinal: gf, laneOf: map };
  }, [bracket.matches]);

  const details =
    bracket.matches.find((m) => m.id === selected) ??
    bracket.matches.find((m) => m.status === 'live') ??
    grandFinal[0] ??
    upper[upper.length - 1] ??
    lower[lower.length - 1];

  const detailsLane: DoubleElimLane = details ? (laneOf.get(details.id) ?? 'upper') : 'upper';
  const detailsMaxRound = useMemo(() => {
    const list =
      detailsLane === 'lower' ? lower : detailsLane === 'grand_final' ? grandFinal : upper;
    return list.length ? Math.max(...list.map((m) => m.round)) : 1;
  }, [detailsLane, grandFinal, lower, upper]);

  return (
    <section className="space-y-4" aria-label="Official double-elimination bracket">
      <div className="a-panel flex flex-wrap items-center justify-between gap-3 px-5 py-4">
        <div>
          <h3 className="font-display text-[17px] font-semibold text-ink">
            {bracket.provisional
              ? 'Provisional double-elimination bracket'
              : 'Official double-elimination bracket'}
          </h3>
          <p className="mt-1 text-[11px] text-ink-muted">
            Upper Bracket, Lower Bracket, and Grand Final progression
          </p>
        </div>
        <div
          className="flex flex-wrap items-center gap-1.5"
          role="group"
          aria-label="Filter bracket sections"
        >
          {(
            [
              { id: 'all', label: 'All sections' },
              { id: 'upper', label: `Upper (${upper.length})` },
              { id: 'lower', label: `Lower (${lower.length})` },
              { id: 'grand_final', label: `Grand Final (${grandFinal.length})` },
            ] as const
          ).map((item) => (
            <button
              key={item.id}
              type="button"
              onClick={() => setLaneFilter(item.id)}
              className={
                'rounded-[6px] border px-2.5 py-1 text-[11px] font-semibold transition-colors ' +
                (laneFilter === item.id
                  ? 'border-accent/50 bg-accent/15 text-ink'
                  : 'border-line bg-elevated/60 text-ink-muted hover:text-ink')
              }
            >
              {item.label}
            </button>
          ))}
        </div>
      </div>

      {(laneFilter === 'all' || laneFilter === 'upper') && upper.length > 0 && (
        <BracketTreeLane
          title="Upper Bracket"
          badge="UB"
          matches={upper}
          lane="upper"
          selectedId={details?.id ?? null}
          onSelect={onSelect}
        />
      )}

      {(laneFilter === 'all' || laneFilter === 'lower') && lower.length > 0 && (
        <BracketTreeLane
          title="Lower Bracket"
          badge="LB"
          matches={lower}
          lane="lower"
          selectedId={details?.id ?? null}
          onSelect={onSelect}
        />
      )}

      {(laneFilter === 'all' || laneFilter === 'grand_final') && grandFinal.length > 0 && (
        <div className="a-panel overflow-hidden !border-accent/30">
          <div className="flex flex-wrap items-center justify-between gap-3 border-b border-line px-5 py-4">
            <div className="flex items-center gap-2.5">
              <span className="rounded-[5px] border border-accent/40 bg-accent/15 px-2 py-0.5 font-mono text-[10px] font-bold uppercase tracking-[0.06em] text-accent">
                GF
              </span>
              <h3 className="font-display text-[16px] font-semibold text-ink">Grand Final</h3>
            </div>
            <span className="text-[11px] text-ink-muted">
              Upper Bracket champion vs Lower Bracket champion
            </span>
          </div>
          <div className="flex flex-wrap gap-4 p-5">
            {grandFinal.map((m) => (
              <div key={m.id} className="space-y-2">
                <p className="font-mono text-[10px] font-semibold uppercase tracking-[0.06em] text-ink-muted">
                  {m.slot > 0 ? 'Bracket Reset' : 'Championship Match'}
                </p>
                <MatchCard
                  match={m}
                  active={details?.id === m.id}
                  onSelect={() => onSelect(m.id)}
                />
              </div>
            ))}
          </div>
        </div>
      )}

      {details && (
        <SelectedMatchBanner
          match={details}
          stageLabel={doubleElimStage(detailsLane, details.round, detailsMaxRound, details.slot)}
        />
      )}
    </section>
  );
}

/** Official bracket renderer for single_elimination, double_elimination, and round_robin.
 * Connectors are derived from parent slots only for display. The app never generates a matchup or score. */
function OfficialBracket({ bracket }: { bracket: Bracket }) {
  const [selected, setSelected] = useState<string | null>(null);
  const format = bracket.tournament.format;

  if (format === 'round_robin') {
    return <RoundRobinBracket bracket={bracket} selected={selected} onSelect={setSelected} />;
  }

  if (format && format !== 'single_elimination' && format !== 'double_elimination') {
    return (
      <div className="a-empty">
        <p className="font-semibold text-ink">This bracket format is not yet supported</p>
        <p className="mt-1">
          Companion can display single-elimination, double-elimination, and round-robin formats. Use
          the official website for other competition formats.
        </p>
      </div>
    );
  }
  if (!bracket.matches.length)
    return (
      <div className="a-empty">
        <p className="font-semibold text-ink">Bracket not published</p>
        <p className="mt-1">
          The organizer will populate official pairings on the website. This screen updates when
          they do.
        </p>
      </div>
    );

  if (format === 'double_elimination') {
    return (
      <DoubleEliminationBracket bracket={bracket} selected={selected} onSelect={setSelected} />
    );
  }

  const finalRound = Math.max(...bracket.matches.map((m) => m.round));
  const rounds = Array.from(new Set(bracket.matches.map((m) => m.round))).sort((a, b) => a - b);
  const boardWidth = rounds.length * 238 + Math.max(0, rounds.length - 1) * 86;
  const unit = 144;
  const cardHeight = 104;
  const columnWidth = 324;
  const topFor = (round: number, slot: number) =>
    ((Math.pow(2, round - 1) - 1) * unit) / 2 + slot * Math.pow(2, round - 1) * unit + 55;
  const boardHeight = Math.max(
    280,
    ...bracket.matches.map((m) => topFor(m.round, m.slot) + cardHeight + 28),
  );
  const ordered = [...bracket.matches].sort((a, b) => a.round - b.round || a.slot - b.slot);
  const bySlot = new Map(bracket.matches.map((m) => [m.round + ':' + m.slot, m]));
  const details =
    bracket.matches.find((m) => m.id === selected) ??
    bracket.matches.find((m) => m.status === 'live') ??
    bracket.matches.find((m) => m.round === finalRound);

  return (
    <section className="space-y-4" aria-label="Official tournament bracket">
      <div className="a-panel overflow-hidden">
        <div className="flex flex-wrap items-center justify-between gap-3 border-b border-line px-5 py-4">
          <div>
            <h3 className="font-display text-[17px] font-semibold text-ink">Official bracket</h3>
            <p className="mt-1 text-[11px] text-ink-muted">
              Website pairings · Scroll horizontally to follow the path to the final
            </p>
          </div>
          <div className="flex items-center gap-3 text-[11px] text-ink-muted">
            <span>
              {rounds.length} round{rounds.length === 1 ? '' : 's'}
            </span>
            <span className="h-3 w-px bg-line" aria-hidden="true" />
            <span>
              {bracket.matches.length} match{bracket.matches.length === 1 ? '' : 'es'}
            </span>
          </div>
        </div>
        <div className="overflow-x-auto px-5 pb-5">
          <div className="relative mt-5" style={{ width: boardWidth, height: boardHeight }}>
            <svg
              aria-hidden="true"
              className="pointer-events-none absolute inset-0"
              width={boardWidth}
              height={boardHeight}
              fill="none"
            >
              {ordered
                .filter((m) => bySlot.has(m.round + 1 + ':' + Math.floor(m.slot / 2)))
                .map((m) => {
                  const fromX = rounds.indexOf(m.round) * columnWidth + 238;
                  const toX = rounds.indexOf(m.round + 1) * columnWidth;
                  const startY = topFor(m.round, m.slot) + cardHeight / 2;
                  const endY = topFor(m.round + 1, Math.floor(m.slot / 2)) + cardHeight / 2;
                  return (
                    <path
                      key={m.id}
                      d={`M ${fromX} ${startY} H ${fromX + 28} V ${endY} H ${toX}`}
                      stroke="currentColor"
                      strokeWidth="1.5"
                      className="text-ink-muted/35"
                    />
                  );
                })}
            </svg>
            {rounds.map((round, index) => (
              <div
                key={round}
                className="absolute top-0"
                style={{ left: index * columnWidth, width: 238 }}
              >
                <div className="flex h-[38px] items-baseline justify-between border-b border-line">
                  <h4 className="font-display text-[13px] font-semibold text-ink">
                    {stage(round, finalRound)}
                  </h4>
                  <span className="font-mono text-[10px] text-ink-muted">
                    {String(round).padStart(2, '0')}
                  </span>
                </div>
              </div>
            ))}
            {ordered.map((m) => (
              <div
                key={m.id}
                className="absolute"
                style={{
                  left: rounds.indexOf(m.round) * columnWidth,
                  top: topFor(m.round, m.slot),
                }}
              >
                <MatchCard
                  match={m}
                  active={details?.id === m.id}
                  onSelect={() => setSelected(m.id)}
                />
              </div>
            ))}
          </div>
        </div>
      </div>

      {details && (
        <SelectedMatchBanner match={details} stageLabel={stage(details.round, finalRound)} />
      )}
    </section>
  );
}

function EventRow({
  event,
  selected,
  onSelect,
}: {
  event: Tournament;
  selected: boolean;
  onSelect: () => void;
}) {
  const count = teamCount(event);
  return (
    <button
      type="button"
      onClick={onSelect}
      aria-pressed={selected}
      className={
        'a-pressable group flex w-full items-center gap-4 border-b border-line/60 px-4 py-4 text-left last:border-0 ' +
        (selected ? 'bg-accent/[.075]' : '')
      }
    >
      <span className={'workspace-avatar !size-[45px] ' + (selected ? '!border-accent/40' : '')}>
        A
      </span>
      <span className="min-w-0 flex-1">
        <span className="block truncate font-display text-[15px] font-semibold text-ink">
          {event.name}
        </span>
        <span className="mt-1 block truncate text-[11px] text-ink-muted">
          {event.game || 'VALORANT'} · {event.region || 'Region not specified'} ·{' '}
          {timeline(event.startsAt)}
        </span>
      </span>
      <span className="hidden min-w-[62px] text-right sm:block">
        <span className="block font-mono text-[12px] font-semibold text-ink">
          {typeof count === 'number' ? count : '—'}
        </span>
        <span className="text-[10px] text-ink-muted">Teams</span>
      </span>
      <span
        className={
          'rounded-[5px] border px-2 py-1 text-[10px] font-semibold uppercase tracking-[.03em] ' +
          (event.status === 'live'
            ? 'border-win/30 bg-win/5 text-win'
            : event.status === 'completed'
              ? 'border-line text-ink-muted'
              : 'border-accent/25 bg-accent/5 text-accent')
        }
      >
        {event.status}
      </span>
      <span
        className="text-[18px] text-ink-muted transition-transform group-hover:translate-x-0.5"
        aria-hidden="true"
      >
        ›
      </span>
    </button>
  );
}

export function TournamentsPage() {
  const [listing, setListing] = useState<ListState>({ phase: 'loading', rows: [] });
  const [filter, setFilter] = useState<Filter>('all');
  const [search, setSearch] = useState('');
  const [selected, setSelected] = useState<string | null>(null);
  const [detail, setDetail] = useState<DetailState>({ phase: 'loading', data: null });
  const [lastSync, setLastSync] = useState<number | null>(null);
  const [revision, setRevision] = useState(0);
  const [syncMode, setSyncMode] = useState<'connecting' | 'live' | 'polling'>('connecting');
  const detailRefresh = useRef<() => Promise<void>>(async () => {});
  const listRequest = useRef(0);
  const filtered = useMemo(
    () =>
      listing.rows.filter(
        (e) =>
          (filter === 'all' || e.status === filter) &&
          (!search.trim() ||
            (e.name + ' ' + (e.game || '') + ' ' + (e.region || ''))
              .toLowerCase()
              .includes(search.trim().toLowerCase())),
      ),
    [listing.rows, filter, search],
  );
  const current = detail.data?.tournament.slug === selected ? detail.data?.tournament : undefined;
  const [opening, setOpening] = useState(false);
  const [openError, setOpenError] = useState(false);
  async function openOfficial(slug: string) {
    if (opening) return;
    setOpening(true);
    setOpenError(false);
    try {
      await invoke('open_official_tournament', { slug });
    } catch {
      setOpenError(true);
    } finally {
      setOpening(false);
    }
  }

  const refreshList = useCallback(async () => {
    const id = ++listRequest.current;
    try {
      const data = await invoke<{ tournaments: unknown[] }>('fetch_public_tournaments');
      if (!Array.isArray(data?.tournaments)) throw Error('Unexpected website response');
      if (listRequest.current !== id) return;
      const rows = data.tournaments
        .filter(validTournament)
        .sort((a, b) => (b.startsAt || 0) - (a.startsAt || 0));
      setListing({ phase: 'ready', rows });
      setLastSync(Date.now());
      setSelected((old) => (old && !rows.some((e) => e.slug === old) ? null : old));
    } catch {
      if (listRequest.current === id)
        setListing((previous) => ({ phase: 'error', rows: previous.rows }));
    }
  }, []);

  useEffect(() => {
    const request = listRequest;
    const stop = subscribeTournamentUpdates({
      url: 'wss://aventasgaming.com/api/live/tournaments',
      onMode: setSyncMode,
      refresh: async () => {
        await Promise.all([refreshList(), detailRefresh.current()]);
      },
    });
    void refreshList();
    return () => {
      ++request.current;
      stop();
    };
  }, [refreshList]);

  useEffect(() => {
    if (revision === 0) return;
    void Promise.all([refreshList(), detailRefresh.current()]);
  }, [refreshList, revision]);

  useEffect(() => {
    if (!selected) {
      setDetail({ phase: 'loading', data: null });
      detailRefresh.current = async () => {};
      return;
    }
    const slug = selected;
    let cancelled = false;
    let epoch = 0;
    setDetail({ phase: 'loading', data: null });
    async function load() {
      const id = ++epoch;
      try {
        const response = await invoke<unknown>('fetch_public_tournament_detail', { slug });
        if (!validBracket(response, slug)) throw Error('Invalid official bracket');
        if (!cancelled && epoch === id) setDetail({ phase: 'ready', data: response });
      } catch {
        if (!cancelled && epoch === id)
          setDetail((previous) => ({
            phase: 'error',
            data: previous.data?.tournament.slug === slug ? previous.data : null,
          }));
      }
    }
    detailRefresh.current = load;
    void load();
    return () => {
      cancelled = true;
      detailRefresh.current = async () => {};
    };
  }, [selected]);

  return (
    <div className="page-stage space-y-7">
      <PageHeader
        eyebrow="Aventas / Competition"
        title="Tournament control."
        description="Explore the official event calendar, inspect full brackets, and follow results published by Aventas."
        action={
          <button
            type="button"
            disabled={listing.phase === 'loading'}
            onClick={() => setRevision((v) => v + 1)}
            className="a-button"
          >
            {listing.phase === 'loading' ? 'Refreshing…' : '↻ Refresh events'}
          </button>
        }
      />
      <div className="flex flex-wrap items-center justify-between gap-3">
        <WorkspaceTabs
          items={FILTERS}
          value={filter}
          onChange={(next) => {
            setFilter(next);
            setSelected(null);
          }}
          label="Tournament event status"
        />
        <span className="text-[11px] text-ink-muted">
          {(syncMode === 'live'
            ? 'Live feed'
            : syncMode === 'connecting'
              ? 'Connecting'
              : 'Auto refresh') +
            ' · ' +
            (lastSync
              ? 'Last website check ' + new Date(lastSync).toLocaleTimeString()
              : 'Waiting for website')}
        </span>
      </div>
      {listing.phase === 'loading' && (
        <LoadingWorkspace label="Loading official Aventas tournaments…" />
      )}
      {listing.phase === 'error' && (
        <ErrorWorkspace
          detail="The website did not respond. Previously loaded events may be out of date."
          onRetry={() => setRevision((v) => v + 1)}
        />
      )}
      {listing.phase === 'ready' && !listing.rows.length && (
        <EmptyWorkspace
          kicker="Event calendar"
          title="No published tournaments yet."
          detail="When organizers publish an event on the Aventas website it will appear here automatically. All brackets and results remain website-owned."
        />
      )}
      {listing.rows.length > 0 && (
        <div className="grid gap-5 xl:grid-cols-[minmax(315px,.9fr)_minmax(0,1.1fr)]">
          <section className="workspace-panel self-start">
            <div className="flex items-center justify-between gap-3 border-b border-line px-5 py-4">
              <p className="font-display text-[16px] font-semibold text-ink">Event index</p>
              <span className="a-chip">{filtered.length} events</span>
            </div>
            <div className="border-b border-line px-4 py-3">
              <label className="sr-only" htmlFor="event-search">
                Search official Aventas tournaments
              </label>
              <input
                id="event-search"
                className="a-input !min-h-[38px] !text-[12px]"
                type="search"
                placeholder="Search events, games or regions…"
                value={search}
                onChange={(event) => {
                  setSearch(event.target.value);
                  setSelected(null);
                }}
              />
            </div>
            {filtered.length ? (
              filtered.map((event) => (
                <EventRow
                  key={event.slug}
                  event={event}
                  selected={selected === event.slug}
                  onSelect={() => setSelected(event.slug)}
                />
              ))
            ) : (
              <p className="px-5 py-9 text-center text-[12px] leading-6 text-ink-muted">
                No events in this category.
              </p>
            )}
          </section>
          <div className="a-panel-soft flex min-h-[220px] flex-col justify-center p-6">
            {!selected ? (
              <div>
                <p className="page-kicker uppercase">Event details</p>
                <h2 className="mt-4 font-display text-[24px] font-semibold text-ink">
                  Select a tournament.
                </h2>
                <p className="mt-3 max-w-[380px] text-[12px] leading-6 text-ink-muted">
                  View the official match tree and any approved scores. Registration stays on the
                  website.
                </p>
              </div>
            ) : detail.phase === 'loading' || (detail.data !== null && !current) ? (
              <LoadingWorkspace label="Fetching the official bracket…" />
            ) : detail.phase === 'error' && !current ? (
              <ErrorWorkspace
                detail="Unable to verify this tournament snapshot. Try refreshing to fetch the newest version."
                onRetry={() => setRevision((v) => v + 1)}
              />
            ) : (
              <div className="space-y-4">
                {detail.phase === 'error' && (
                  <p role="status" className="text-[11px] text-warn">
                    Last update failed · showing previously verified data.
                  </p>
                )}
                <Signal tone={current?.status === 'live' ? 'live' : 'neutral'}>
                  {current?.status === 'live' ? 'Tournament live' : 'Official tournament'}
                </Signal>
                <h2 className="font-display text-[27px] font-semibold leading-[1.12] tracking-[-.035em] text-ink">
                  {current?.name}
                </h2>
                <p className="text-[12px] text-ink-muted">
                  {[
                    formatLabel(current?.format),
                    current?.region || 'Region pending',
                    timeline(current?.startsAt),
                  ]
                    .filter(Boolean)
                    .join(' · ')}
                </p>
                <div className="grid grid-cols-2 gap-3 border-y border-line py-4 text-[12px]">
                  <div>
                    <p className="text-ink-muted">Approved teams</p>
                    <p className="a-number mt-2 text-[24px] text-ink">
                      {detail.data?.teams.length ?? 0}
                    </p>
                  </div>
                  <div>
                    <p className="text-ink-muted">Matchups</p>
                    <p className="a-number mt-2 text-[24px] text-ink">
                      {detail.data?.matches.length ?? 0}
                    </p>
                  </div>
                </div>
                {current?.champion && (
                  <p className="text-[12px] font-semibold text-win">
                    Champion · {current.champion}
                  </p>
                )}
                <button
                  type="button"
                  disabled={opening}
                  className="a-button a-button-primary w-fit"
                  onClick={() => void openOfficial(selected)}
                >
                  {opening ? 'Opening…' : 'Registration & event details ↗'}
                </button>
                {openError && (
                  <p role="alert" className="text-[11px] text-warn">
                    The system browser could not be opened. Visit aventasgaming.com to register.
                  </p>
                )}
              </div>
            )}
          </div>
        </div>
      )}
      {selected && current && detail.data && (
        <div className="space-y-3">
          <SectionHeading
            title="Match progression"
            detail="Brackets and results update from the website, never generated by the desktop app."
            trailing={
              <span className="text-[11px] text-ink-muted">
                {syncMode === 'live' ? 'Live updates · 30s fallback' : '30 second auto-refresh'}
              </span>
            }
          />
          <OfficialBracket bracket={detail.data} />
        </div>
      )}
      <p className="text-[11px] leading-6 text-ink-muted">
        Tournament registration and staff announcements are managed on the Aventas website. The
        Discord bot publishes the official bracket only when an organizer chooses “Announce
        bracket”.
      </p>
    </div>
  );
}
