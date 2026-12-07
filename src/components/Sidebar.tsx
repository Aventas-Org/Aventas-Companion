import { useEffect, useState } from 'react';
import { getVersion } from '@tauri-apps/api/app';
import { BrandLogo } from './BrandLogo';
import { useAventasAccount } from '../platform/AccountContext';
import { useProfile } from '../services/profile';
import { NAV_ITEMS, type NavId } from './nav';
import {
  BenchmarkIcon,
  InsightsIcon,
  MatchesIcon,
  OverviewIcon,
  PerformanceIcon,
  SettingsIcon,
  StatisticsIcon,
  UserIcon,
  TrophyIcon,
  GamepadIcon,
  CrosshairIcon,
  GrindIcon,
  CodexIcon,
} from './icons';

const icons: Record<NavId, typeof OverviewIcon> = {
  overview: OverviewIcon,
  live: CrosshairIcon,
  grind: GrindIcon,
  codex: CodexIcon,
  directory: UserIcon,
  performance: PerformanceIcon,
  benchmark: BenchmarkIcon,
  insights: InsightsIcon,
  profile: UserIcon,
  matches: MatchesIcon,
  tournaments: TrophyIcon,
  utilities: GamepadIcon,
  statistics: StatisticsIcon,
  settings: SettingsIcon,
};
const menu = new Map(NAV_ITEMS.map((item) => [item.id, item]));
const labIds: NavId[] = [
  'performance',
  'benchmark',
  'insights',
  'matches',
  'profile',
  'statistics',
];
const groups: { label: string; ids: NavId[] }[] = [
  { label: 'Workspace', ids: ['overview'] },
  { label: 'Compete', ids: ['live', 'grind', 'codex', 'tournaments', 'directory'] },
  { label: 'System', ids: ['utilities'] },
];

interface SidebarProps {
  active: NavId;
  onNavigate: (id: NavId) => void;
  onSearch?: () => void;
}

function NavButton({
  id,
  active,
  onNavigate,
}: {
  id: NavId;
  active: boolean;
  onNavigate: (id: NavId) => void;
}) {
  const item = menu.get(id)!;
  const Icon = icons[id];
  const label = item.label.startsWith('Demo: ') ? item.label.replace('Demo: ', '') : item.label;
  return (
    <button
      type="button"
      onClick={() => onNavigate(id)}
      disabled={!item.enabled}
      title={item.label}
      aria-current={active ? 'page' : undefined}
      className={[
        'group relative flex min-h-[34px] w-full items-center gap-2.5 rounded-[7px] px-2.5 text-left text-[12.5px] font-medium',
        'transition-colors duration-150 focus-visible:outline-offset-0',
        'disabled:opacity-40 disabled:cursor-not-allowed',
        active
          ? 'bg-white/[0.06] text-ink'
          : 'text-ink-muted hover:bg-white/[0.035] hover:text-ink',
      ].join(' ')}
    >
      {active && (
        <span
          className="absolute bottom-[6px] left-0 top-[6px] w-[2.5px] rounded-r-full bg-accent"
          aria-hidden="true"
        />
      )}
      <Icon
        className={'shrink-0 ' + (active ? 'text-accent' : 'text-ink-muted group-hover:text-ink')}
        width={16}
        height={16}
      />
      <span className="sr-only xl:not-sr-only xl:block xl:truncate">{label}</span>
      {id === 'live' && (
        <span
          aria-hidden="true"
          className="ml-auto hidden rounded bg-accent/15 px-1.5 py-0.5 text-[9px] font-semibold uppercase tracking-[0.06em] text-accent xl:inline"
        >
          BETA
        </span>
      )}
    </button>
  );
}

export function Sidebar({ active, onNavigate }: SidebarProps) {
  const [labExpanded, setLabExpanded] = useState(() => labIds.includes(active));
  const [version, setVersion] = useState('0.1.0');
  const { phase, account } = useAventasAccount();
  const profile = useProfile();
  useEffect(() => {
    if (labIds.includes(active)) setLabExpanded(true);
  }, [active]);
  useEffect(() => {
    let cancelled = false;
    getVersion()
      .then((v) => {
        if (!cancelled && v) setVersion(v);
      })
      .catch(() => {
        // Fallback to '0.1.0' in browser preview
      });
    return () => {
      cancelled = true;
    };
  }, []);

  const guestName = profile.displayName.trim() || profile.riotIdName.trim() || 'Guest workspace';
  const guestSub =
    profile.riotIdName.trim() && profile.riotIdTagline.trim()
      ? `${profile.riotIdName.trim()}#${profile.riotIdTagline.trim()}`
      : profile.displayName.trim()
        ? 'Local profile'
        : 'Customize profile';
  const accountLabel = account ? 'View connected Aventas account' : 'Customize local profile';

  return (
    <aside
      aria-label="Primary navigation"
      className="app-sidebar flex h-full w-[68px] shrink-0 flex-col overflow-y-auto border-r border-white/[0.06] bg-[#0B0F18]/95 px-2.5 py-4 xl:w-[232px] xl:px-3"
    >
      <div className="mb-6 flex items-center justify-center xl:justify-start xl:px-1.5">
        <BrandLogo />
      </div>
      <nav className="flex flex-col gap-5" aria-label="Companion sections">
        {groups.map((group) => (
          <div key={group.label}>
            <p className="mb-1.5 hidden px-2.5 text-[10px] font-semibold uppercase tracking-[0.08em] text-ink-muted/70 xl:block">
              {group.label}
            </p>
            <div className="flex flex-col gap-0.5">
              {group.ids.map((id) => (
                <NavButton key={id} id={id} active={active === id} onNavigate={onNavigate} />
              ))}
            </div>
          </div>
        ))}
        <div>
          <button
            type="button"
            aria-expanded={labExpanded}
            aria-controls="practice-lab-nav"
            onClick={() => setLabExpanded((expanded) => !expanded)}
            title="Practice lab — simulated data"
            aria-label="Toggle practice lab"
            className="flex min-h-[34px] w-full items-center gap-2.5 rounded-[7px] px-2.5 text-[12.5px] font-medium text-ink-muted transition-colors hover:bg-white/[0.035] hover:text-ink"
          >
            <BenchmarkIcon width={16} height={16} className="shrink-0" />
            <span className="hidden flex-1 text-left xl:block">Practice lab</span>
            <svg
              className={
                'hidden transition-transform xl:block ' + (labExpanded ? 'rotate-180' : '')
              }
              width="13"
              height="13"
              viewBox="0 0 24 24"
              fill="none"
              stroke="currentColor"
              strokeWidth="2"
              aria-hidden="true"
            >
              <path d="m6 9 6 6 6-6" />
            </svg>
          </button>
          {labExpanded && (
            <div
              id="practice-lab-nav"
              className="mt-1 space-y-0.5 border-l border-white/[0.06] pl-1.5 xl:ml-[17px] xl:pl-2"
            >
              {labIds.map((id) => (
                <NavButton key={id} id={id} active={active === id} onNavigate={onNavigate} />
              ))}
              <p className="hidden px-2.5 pt-1 text-[10px] text-ink-muted/60 xl:block">
                Sample performance data
              </p>
            </div>
          )}
        </div>
      </nav>

      <div className="mt-auto space-y-2 border-t border-white/[0.06] pt-3">
        <NavButton id="settings" active={active === 'settings'} onNavigate={onNavigate} />
        <button
          type="button"
          onClick={() => onNavigate(account ? 'live' : 'profile')}
          className="group flex w-full items-center gap-2.5 rounded-[8px] border border-white/[0.06] bg-white/[0.025] p-2 text-left transition-colors hover:border-white/[0.1] hover:bg-white/[0.045]"
          title={accountLabel}
        >
          <span className="flex size-7 shrink-0 items-center justify-center rounded-[6px] border border-white/[0.08] bg-[#161E2E] font-display text-[12px] font-semibold text-ink">
            <span aria-hidden="true">{(account?.name || guestName).slice(0, 1).toUpperCase()}</span>
          </span>
          <span className="sr-only xl:hidden">{accountLabel}</span>
          <span className="hidden min-w-0 flex-1 xl:block">
            <span className="block truncate text-[11.5px] font-medium text-ink">
              {account?.name || guestName}
            </span>
            <span className="mt-0.5 block truncate text-[10px] text-ink-muted">
              {phase === 'signed-in' ? 'Website connected' : guestSub}
            </span>
          </span>
          <span
            className={
              'a-status-dot ml-auto hidden xl:inline-block ' +
              (phase === 'signed-in' ? 'text-win' : 'text-ink-muted/60')
            }
            aria-hidden="true"
          />
        </button>
        <div className="hidden items-center justify-between px-1 text-[10px] text-ink-muted/60 xl:flex">
          <span>Aventas Companion</span>
          <span className="tabular-nums">v{version}</span>
        </div>
      </div>
    </aside>
  );
}
