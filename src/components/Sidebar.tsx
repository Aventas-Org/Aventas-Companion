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
        'group relative flex min-h-[32px] w-full items-center gap-2.5 rounded-[8px] px-2.5 text-left text-[13px]',
        'transition-colors duration-150 focus-visible:outline-offset-0',
        'disabled:opacity-40 disabled:cursor-not-allowed',
        active
          ? 'bg-white/[0.07] font-medium text-ink'
          : 'text-ink-muted hover:bg-white/[0.04] hover:text-ink',
      ].join(' ')}
    >
      <Icon
        className={'shrink-0 ' + (active ? 'text-ink' : 'text-ink-muted group-hover:text-ink')}
        width={16}
        height={16}
      />
      <span className="sr-only xl:not-sr-only xl:block xl:truncate">{label}</span>
      {id === 'live' && (
        <span aria-hidden="true" className="ml-auto hidden text-[11px] text-ink-muted xl:inline">
          Beta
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
      className="app-sidebar flex h-full w-[68px] shrink-0 flex-col overflow-y-auto border-r border-white/[0.06] bg-app px-2.5 py-4 xl:w-[228px] xl:px-3"
    >
      <div className="mb-6 flex items-center justify-center xl:justify-start xl:px-1.5">
        <BrandLogo />
      </div>
      <nav className="flex flex-col gap-4" aria-label="Companion sections">
        {groups.map((group) => (
          <div key={group.label}>
            <p className="mb-1 hidden px-2.5 text-[11px] font-medium text-ink-muted xl:block">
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
            className="flex min-h-[32px] w-full items-center gap-2.5 rounded-[8px] px-2.5 text-[13px] text-ink-muted transition-colors hover:bg-white/[0.04] hover:text-ink"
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
              <p className="hidden px-2.5 pt-1 text-[11px] text-ink-muted xl:block">
                Sample performance data
              </p>
            </div>
          )}
        </div>
      </nav>

      <div className="mt-auto space-y-1 pt-3">
        <NavButton id="settings" active={active === 'settings'} onNavigate={onNavigate} />
        <button
          type="button"
          onClick={() => onNavigate(account ? 'live' : 'profile')}
          className="group flex w-full items-center gap-2.5 rounded-[10px] p-1.5 text-left transition-colors hover:bg-white/[0.05]"
          title={accountLabel}
        >
          <span className="flex size-8 shrink-0 items-center justify-center rounded-full bg-accent font-display text-[12px] font-semibold text-accent-ink">
            <span aria-hidden="true">{(account?.name || guestName).slice(0, 1).toUpperCase()}</span>
          </span>
          <span className="sr-only xl:hidden">{accountLabel}</span>
          <span className="hidden min-w-0 flex-1 xl:block">
            <span className="block truncate text-[13px] font-medium text-ink">
              {account?.name || guestName}
            </span>
            <span className="block truncate text-[11.5px] text-ink-muted">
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
        <div className="hidden items-center justify-between px-2 pt-1 text-[11px] text-ink-muted xl:flex">
          <span>Aventas Companion</span>
          <span className="tabular-nums">v{version}</span>
        </div>
      </div>
    </aside>
  );
}
