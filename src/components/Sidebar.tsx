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
      className="hud-nav-item group justify-center text-left focus-visible:outline-offset-0 disabled:cursor-not-allowed disabled:opacity-40 xl:justify-start"
    >
      <Icon
        className={'shrink-0 ' + (active ? 'text-accent' : 'text-ink-muted group-hover:text-ink')}
        width={17}
        height={17}
      />
      <span className="sr-only xl:not-sr-only xl:block xl:truncate">{label}</span>
      {id === 'live' ? (
        <span
          aria-hidden="true"
          className="ml-auto hidden border border-accent/40 px-1.5 py-px text-[10px] tracking-[0.12em] text-accent xl:inline"
        >
          BETA
        </span>
      ) : null}
    </button>
  );
}

export function Sidebar({ active, onNavigate }: SidebarProps) {
  const [labExpanded, setLabExpanded] = useState(() => labIds.includes(active));
  const [version, setVersion] = useState('0.2.2');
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
        // Fallback to '0.2.2' in browser preview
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
      className="app-sidebar flex h-full w-[68px] shrink-0 flex-col overflow-y-auto border-r border-white/[0.06] bg-app py-4 xl:w-[244px]"
    >
      <div className="mb-7 flex items-center justify-center px-3 xl:justify-start xl:px-5">
        <BrandLogo />
      </div>
      <nav className="flex flex-col gap-5" aria-label="Companion sections">
        {groups.map((group) => (
          <div key={group.label}>
            <p className="hud-label mb-1.5 hidden px-5 !text-[11px] !tracking-[0.2em] !text-ink-muted/60 xl:block">
              {group.label}
            </p>
            <div className="flex flex-col">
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
            className="hud-nav-item justify-center xl:justify-start"
          >
            <BenchmarkIcon width={17} height={17} className="shrink-0" />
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
            <div id="practice-lab-nav" className="mt-1 border-l border-white/[0.08] xl:ml-[20px]">
              {labIds.map((id) => (
                <NavButton key={id} id={id} active={active === id} onNavigate={onNavigate} />
              ))}
              <p className="hidden px-3 pt-1.5 text-[11.5px] text-ink-muted/70 xl:block">
                Sample performance data
              </p>
            </div>
          )}
        </div>
      </nav>

      <div className="mt-auto space-y-1 px-0 pt-3">
        <NavButton id="settings" active={active === 'settings'} onNavigate={onNavigate} />
        <button
          type="button"
          onClick={() => onNavigate(account ? 'live' : 'profile')}
          className="group mx-auto flex w-[calc(100%-16px)] items-center gap-3 border border-white/[0.07] bg-white/[0.02] p-2 text-left transition-colors hover:border-white/[0.14] hover:bg-white/[0.04] xl:w-[calc(100%-24px)]"
          title={accountLabel}
        >
          <span
            className="flex size-9 shrink-0 items-center justify-center bg-accent font-display text-[15px] font-bold text-accent-ink"
            style={{ clipPath: 'polygon(0 0, 100% 0, 100% 72%, 72% 100%, 0 100%)' }}
          >
            <span aria-hidden="true">{(account?.name || guestName).slice(0, 1).toUpperCase()}</span>
          </span>
          <span className="sr-only xl:hidden">{accountLabel}</span>
          <span className="hidden min-w-0 flex-1 xl:block">
            <span className="block truncate font-display text-[15px] font-semibold uppercase tracking-[0.04em] text-ink">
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
        <div className="hidden items-center justify-between px-5 pt-2 font-mono text-[10.5px] text-ink-muted/60 xl:flex">
          <span>Aventas Companion</span>
          <span className="tabular-nums">v{version}</span>
        </div>
      </div>
    </aside>
  );
}
