import { useEffect, useRef } from 'react';
import { useValorantAssets } from '../hooks/useValorantAssets';
import { reviewMatch } from '../services/match-review.mjs';
import type { MatchReview } from '../services/match-review.d.mts';
import { mapArt } from '../services/valorant-assets.mjs';
import type { AssetIndex } from '../services/valorant-assets.d.mts';
import { AgentFace } from './ValorantGrind';

const fmt = (v: number | null | undefined, d = 0) =>
  typeof v === 'number' && Number.isFinite(v) ? v.toFixed(d) : '—';
const pct = (v: number | null) =>
  v === null ? '—' : `${v >= 0 ? '+' : ''}${Math.round(v * 100)}%`;

function Full({ r }: { r: MatchReview }) {
  return (
    <div className="space-y-5">
      <div className="grid gap-4 sm:grid-cols-2">
        {(
          [
            ['Strengths', r.strengths, 'text-win', 'No stat clearly above your baseline.'],
            ['Focus', r.focus, 'text-warn', 'Nothing fell meaningfully below your baseline.'],
          ] as const
        ).map(([title, list, tone, empty]) => (
          <div key={title} className="grind-mission">
            <p className="a-eyebrow">{title.toUpperCase()}</p>
            {list.length ? (
              <ul className="mt-2 space-y-2">
                {list.map((p) => (
                  <li key={p.label}>
                    <p className="text-[13px] text-ink">
                      {p.label}{' '}
                      <span className={'font-mono text-[11px] ' + tone}>{pct(p.delta)}</span>
                    </p>
                    <p className="text-[11px] leading-5 text-ink-muted">{p.note}</p>
                  </li>
                ))}
              </ul>
            ) : (
              <p className="mt-2 text-[12px] text-ink-muted">{empty}</p>
            )}
          </div>
        ))}
      </div>
      <div className="overflow-x-auto">
        <table className="w-full text-[12px]">
          <thead>
            <tr className="text-left text-[10px] text-ink-muted">
              <th className="py-1.5 font-medium">STAT</th>
              <th className="font-medium">MATCH</th>
              <th className="font-medium">BASELINE</th>
              <th className="text-right font-medium">CHANGE</th>
            </tr>
          </thead>
          <tbody className="divide-y divide-line/50">
            {r.metrics.map((m) => (
              <tr key={m.key}>
                <td className="py-2 text-ink">{m.label}</td>
                <td className="font-mono text-ink">
                  {fmt(m.value, m.key === 'kd' ? 2 : 0)}
                  {m.unit}
                </td>
                <td className="font-mono text-ink-muted">
                  {fmt(m.baseline, m.key === 'kd' ? 2 : 0)}
                </td>
                <td
                  className={
                    'text-right font-mono ' +
                    (m.delta === null ? 'text-ink-muted' : m.delta >= 0 ? 'text-win' : 'text-warn')
                  }
                >
                  {pct(m.delta)}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      <p className="text-[12px] text-ink-muted">
        {r.agent ?? 'Agent'}:{' '}
        {r.agentContext
          ? `${r.agentContext.games} games · ${fmt(r.agentContext.winRate)}% WR`
          : 'first time'}{' '}
        · {r.map ?? 'Map'}:{' '}
        {r.mapContext
          ? `${r.mapContext.games} games · ${fmt(r.mapContext.winRate)}% WR`
          : 'first time'}
      </p>
      <div className="grind-next">
        <span className="a-eyebrow shrink-0 text-accent">NEXT GAME</span>
        <span className="text-[13px] text-ink">{r.goal.replace(/^Next game: /, '')}</span>
      </div>
    </div>
  );
}

const FOCUSABLE_SELECTOR =
  'a[href], button:not([disabled]), textarea:not([disabled]), input:not([disabled]), select:not([disabled]), [tabindex]:not([tabindex="-1"])';

/** Detailed Match Review drawer. Pro shows the full read; free shows the verdict and a locked preview. */
export function MatchReviewPanel({
  rows,
  matchId,
  pro,
  art,
  onClose,
}: {
  rows: unknown[];
  matchId: string;
  pro: boolean;
  art?: AssetIndex | null;
  onClose: () => void;
}) {
  const liveArt = useValorantAssets();
  const resolvedArt = art ?? liveArt;
  const drawerRef = useRef<HTMLElement | null>(null);

  useEffect(() => {
    const previousFocus =
      document.activeElement instanceof HTMLElement ? document.activeElement : null;
    return () => {
      previousFocus?.focus();
    };
  }, []);

  useEffect(() => {
    const k = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        onClose();
        return;
      }
      if (e.key === 'Tab' && drawerRef.current) {
        const focusables = Array.from(
          drawerRef.current.querySelectorAll<HTMLElement>(FOCUSABLE_SELECTOR),
        ).filter((el) => !el.hasAttribute('disabled'));
        if (focusables.length === 0) {
          e.preventDefault();
          return;
        }
        const first = focusables[0];
        const last = focusables[focusables.length - 1];
        if (e.shiftKey) {
          if (
            document.activeElement === first ||
            !drawerRef.current.contains(document.activeElement)
          ) {
            e.preventDefault();
            last.focus();
          }
        } else if (
          document.activeElement === last ||
          !drawerRef.current.contains(document.activeElement)
        ) {
          e.preventDefault();
          first.focus();
        }
      }
    };
    window.addEventListener('keydown', k);
    return () => window.removeEventListener('keydown', k);
  }, [onClose]);

  const r = reviewMatch(rows, matchId);
  if (!r) return null;
  const mapInfo = mapArt(resolvedArt, r.map);
  const bannerUrl = mapInfo?.splash ?? mapInfo?.banner ?? null;

  return (
    <div
      className="a-scrim fixed inset-0 z-40 flex justify-end bg-black/60"
      role="dialog"
      aria-modal="true"
      aria-label="Match review"
      onClick={onClose}
    >
      <aside
        ref={drawerRef}
        className="a-drawer h-full w-full max-w-[560px] overflow-y-auto border-l border-line shadow-2xl"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="relative overflow-hidden border-b border-line bg-app/70 px-6 pb-5 pt-6">
          {bannerUrl && (
            <img
              src={bannerUrl}
              alt=""
              aria-hidden="true"
              className="pointer-events-none absolute inset-0 h-full w-full object-cover opacity-30"
              draggable={false}
            />
          )}
          <div
            className="pointer-events-none absolute inset-0 bg-gradient-to-t from-panel via-panel/80 to-transparent"
            aria-hidden="true"
          />
          <div className="relative">
            <div className="flex items-center justify-between">
              <p className="a-eyebrow">
                MATCH REVIEW{' '}
                <span className="ml-1 rounded bg-accent px-1.5 py-px text-[9px] font-bold text-[#141a20]">
                  PRO
                </span>
              </p>
              <button type="button" className="a-button !px-3 !py-1.5" onClick={onClose} autoFocus>
                Close
              </button>
            </div>
            <div className="mt-5 flex items-center gap-4">
              <AgentFace agent={r.agent} art={resolvedArt} size={56} />
              <div className="min-w-0 flex-1">
                <p className="font-display text-[22px] font-semibold text-ink">
                  {r.agent ?? 'Match'}{' '}
                  <span className={r.result === 'victory' ? 'text-win' : 'text-ink-muted'}>
                    {r.result === 'victory' ? 'Win' : r.result === 'draw' ? 'Draw' : 'Loss'}
                  </span>
                </p>
                <p className="font-mono text-[11px] text-ink-muted">
                  {r.map ?? '—'} · {r.kills}/{r.deaths}/{r.assists}
                  {r.rrChange !== null ? ` · ${r.rrChange >= 0 ? '+' : ''}${r.rrChange} RR` : ''}
                </p>
              </div>
              <div className="text-right">
                <p className="a-number text-[34px] leading-none text-ink">
                  {r.score}
                  <span className="ml-1 text-[16px] text-ink-muted">{r.grade}</span>
                </p>
                <p className="text-[10px] text-ink-muted">
                  {r.percentile === null
                    ? 'First match'
                    : r.percentile >= 50
                      ? `Top ${Math.max(1, 100 - r.percentile)}% of your games`
                      : `Bottom ${Math.max(1, r.percentile)}% of your games`}
                </p>
              </div>
            </div>
          </div>
        </div>

        <div className="p-6">
          <p className="text-[14px] text-ink">{r.verdict}</p>
          <div className="a-subtle-rule my-5" />
          {pro ? (
            <Full r={r} />
          ) : (
            <div className="a-empty !p-6 text-center">
              <p className="font-display text-[16px] font-semibold text-ink">
                Detailed Match Review is part of Aventas Pro
              </p>
              <p className="mx-auto mt-2 max-w-[380px] text-[12px] leading-6 text-ink-muted">
                Strengths and focus points against your own baseline, agent and map context, and a
                goal for your next game.
              </p>
            </div>
          )}
        </div>
      </aside>
    </div>
  );
}
