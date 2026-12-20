import { useMemo } from 'react';
import { BenchmarkLegend, BenchmarkTrack } from '../components/BenchmarkTrack';
import { DemoDataNotice } from '../components/DemoDataNotice';
import { RoleGradeCard } from '../components/RoleGradeCard';
import { AgentFace, RankBadge, RoleMark } from '../components/ValorantGrind';
import { PageHeader, Signal } from '../components/WorkspaceUI';
import type { NavId } from '../components/nav';
import { useAnalysis } from '../hooks/useAnalysis';
import { useValorantAssets } from '../hooks/useValorantAssets';

const LADDER_MILESTONES = [
  'Platinum 1',
  'Diamond 1',
  'Diamond 2',
  'Diamond 3',
  'Ascendant 1',
] as const;

export function BenchmarkPage({ onNavigate }: { onNavigate?: (id: NavId) => void }) {
  const { session, history, isLive } = useAnalysis();
  const art = useValorantAssets();
  const { comparisons, roleGrades } = history;

  const ranked = useMemo(
    () => [...comparisons].sort((a, b) => b.playerTierIndex - a.playerTierIndex),
    [comparisons],
  );
  const best = ranked[0] ?? null;
  const worst = ranked[ranked.length - 1] ?? null;

  const orderedRoles = useMemo(
    () =>
      [...roleGrades].sort((a, b) => {
        const aMain = a.role === session.player.mainRole ? 1 : 0;
        const bMain = b.role === session.player.mainRole ? 1 : 0;
        if (aMain !== bMain) return bMain - aMain;
        return b.score - a.score;
      }),
    [roleGrades, session.player.mainRole],
  );

  const gapCount = comparisons.filter((entry) => !entry.meetsCurrent).length;

  return (
    <div className="page-stage space-y-5">
      <PageHeader
        eyebrow="Rank Calibration"
        title="Rank Benchmark"
        description="See exactly how your numbers stack up against the rank you are chasing — and which part of your game is holding you back."
        action={
          <Signal tone={isLive ? 'live' : 'warning'}>{isLive ? 'Live data' : 'Sample data'}</Signal>
        }
      />

      {!isLive && <DemoDataNotice />}

      <section className="rounded-[10px] border border-white/[0.07] bg-panel p-5">
        <div>
          <h3 className="av-eyebrow">Am I the problem?</h3>
          <p className="mt-1 text-xs tabular-nums text-ink-muted">
            Compared against {session.player.targetRank} averages across your last{' '}
            {history.matches.length} games.
          </p>
        </div>

        <div className="mt-4 flex flex-col gap-4">
          <div className="flex flex-wrap items-center gap-3">
            <div className="flex flex-col gap-1.5 rounded-[8px] border border-white/[0.07] bg-app/65 px-3.5 py-2.5">
              <span className="av-eyebrow">Current rank</span>
              <RankBadge rank={session.player.currentRank} art={art} size="md" />
            </div>

            <span className="text-base text-ink-muted" aria-hidden="true">
              →
            </span>

            <div className="flex flex-col gap-1.5 rounded-[8px] border border-accent/40 bg-accent/[0.06] px-3.5 py-2.5">
              <span className="av-eyebrow">Target rank</span>
              <RankBadge rank={session.player.targetRank} art={art} size="md" />
            </div>

            <div className="ml-auto flex items-center gap-2.5 rounded-[8px] border border-white/[0.07] bg-app/55 px-3 py-2">
              <AgentFace agent={session.player.mainAgent} art={art} size={32} />
              <div className="min-w-0">
                <p className="font-display text-xs font-semibold text-ink">
                  {session.player.mainAgent}
                </p>
                <p className="flex items-center gap-1 text-[11px] text-ink-muted">
                  <RoleMark role={session.player.mainRole} art={art} size={12} />
                  {session.player.mainRole}
                </p>
              </div>
            </div>
          </div>

          <div className="flex flex-wrap items-center gap-2">
            <span className="av-eyebrow mr-1">Climb path</span>
            {LADDER_MILESTONES.map((milestone) => {
              const isCurrent =
                milestone.toLowerCase() === session.player.currentRank.toLowerCase();
              const isTarget = milestone.toLowerCase() === session.player.targetRank.toLowerCase();
              return (
                <div
                  key={milestone}
                  className={[
                    'rounded-[6px] border px-2 py-1',
                    isTarget
                      ? 'border-accent/50 bg-accent/10'
                      : isCurrent
                        ? 'border-white/[0.16] bg-white/[0.03]'
                        : 'border-white/[0.06] bg-app/45 opacity-80',
                  ].join(' ')}
                >
                  <RankBadge rank={milestone} art={art} size="sm" />
                </div>
              );
            })}
          </div>

          {best && worst && (
            <div className="flex flex-wrap items-center justify-between gap-3 rounded-[8px] border border-white/[0.06] bg-app/55 p-3.5">
              <p className="min-w-0 flex-1 text-sm leading-relaxed tabular-nums text-ink">
                Your <span className="font-semibold text-ink">{best.metric.shortLabel}</span> grades{' '}
                <span className="font-semibold text-ink">{best.playerTier}</span>, but your{' '}
                <span className="font-semibold text-warn">{worst.metric.shortLabel}</span> is{' '}
                <span className="font-semibold text-warn">{worst.playerTier}</span>.
                {gapCount > 0
                  ? ` ${gapCount} of your ${comparisons.length} metrics are still below ${session.player.currentRank} — that is the climb.`
                  : ` Every metric already meets your current rank, so ${session.player.targetRank} is a realistic next step.`}
              </p>
              {onNavigate && (
                <button
                  type="button"
                  onClick={() => onNavigate('grind')}
                  className="a-button a-button-primary shrink-0"
                >
                  Practice in The Grind
                </button>
              )}
            </div>
          )}

          <BenchmarkLegend />
        </div>
      </section>

      <div className="grid grid-cols-1 gap-4 lg:grid-cols-2">
        {comparisons.map((comparison) => (
          <BenchmarkTrack key={comparison.metric.id} comparison={comparison} />
        ))}
      </div>

      <section className="rounded-[10px] border border-white/[0.07] bg-panel p-5">
        <div>
          <h3 className="av-eyebrow">Role-specific grading</h3>
          <p className="mt-1 text-xs text-ink-muted">
            Each role is graded on what that role is actually supposed to do.
          </p>
        </div>
        <div className="mt-4 grid grid-cols-1 gap-4 lg:grid-cols-2 xl:grid-cols-4">
          {orderedRoles.map((grade) => (
            <RoleGradeCard
              key={grade.role}
              grade={grade}
              primary={grade.role === session.player.mainRole}
            />
          ))}
        </div>
      </section>
    </div>
  );
}
