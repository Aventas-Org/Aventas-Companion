import { lazy, Suspense, useEffect, useState } from 'react';
import type { ComponentType } from 'react';
import { Sidebar } from './components/Sidebar';
import { CommandPalette } from './components/CommandPalette';
import { OfflineBanner } from './components/OfflineBanner';
import { ShortcutsModal } from './components/ShortcutsModal';
import { useValorantStatus } from './hooks/useValorantStatus';
import { OverviewPage } from './pages/OverviewPage';
import { AccountProvider, useAventasAccount } from './platform/AccountContext';
import { LiveStrip, useLiveGame } from './platform/LiveGame';
import { applyCloseToTray, storedPref } from './platform/desktopPrefs';
import { NAV_ITEMS, type NavId } from './components/nav';
import { Onboarding, needsOnboarding } from './platform/Onboarding';
import { UpdateBar, UpdaterProvider } from './platform/updates';
import './App.css';

// Pages load on first visit; Overview ships with the shell.
const LiveTrackerPage = lazy(() =>
  import('./pages/LiveTrackerPage').then((m) => ({ default: m.LiveTrackerPage })),
);
const PlayerDirectoryPage = lazy(() =>
  import('./pages/PlayerDirectoryPage').then((m) => ({ default: m.PlayerDirectoryPage })),
);
const ProfilePage = lazy(() =>
  import('./pages/ProfilePage').then((m) => ({ default: m.ProfilePage })),
);
const MatchHistoryPage = lazy(() =>
  import('./pages/MatchHistoryPage').then((m) => ({ default: m.MatchHistoryPage })),
);
const TournamentsPage = lazy(() =>
  import('./pages/TournamentsPage').then((m) => ({ default: m.TournamentsPage })),
);
const GamingUtilitiesPage = lazy(() =>
  import('./pages/GamingUtilitiesPage').then((m) => ({ default: m.GamingUtilitiesPage })),
);
const StatisticsPage = lazy(() =>
  import('./pages/StatisticsPage').then((m) => ({ default: m.StatisticsPage })),
);
const PerformancePage = lazy(() =>
  import('./pages/PerformancePage').then((m) => ({ default: m.PerformancePage })),
);
const BenchmarkPage = lazy(() =>
  import('./pages/BenchmarkPage').then((m) => ({ default: m.BenchmarkPage })),
);
const InsightsPage = lazy(() =>
  import('./pages/InsightsPage').then((m) => ({ default: m.InsightsPage })),
);
const GrindPage = lazy(() => import('./pages/GrindPage').then((m) => ({ default: m.GrindPage })));
const CodexPage = lazy(() => import('./pages/CodexPage').then((m) => ({ default: m.CodexPage })));
const SettingsPage = lazy(() =>
  import('./pages/SettingsPage').then((m) => ({ default: m.SettingsPage })),
);

type PageProps = {
  onNavigate?: (id: NavId) => void;
  valorantStatus?: ReturnType<typeof useValorantStatus>;
  sessionSeconds?: number;
};
const PAGES: Record<NavId, ComponentType<PageProps>> = {
  overview: OverviewPage,
  live: LiveTrackerPage,
  grind: GrindPage,
  codex: CodexPage,
  directory: PlayerDirectoryPage,
  performance: PerformancePage,
  benchmark: BenchmarkPage,
  insights: InsightsPage,
  matches: MatchHistoryPage,
  tournaments: TournamentsPage,
  utilities: GamingUtilitiesPage,
  profile: ProfilePage,
  statistics: StatisticsPage,
  settings: SettingsPage,
};

function Workbench() {
  const [active, setActive] = useState<NavId>('overview');
  const [searchOpen, setSearchOpen] = useState(false);
  const [shortcutsOpen, setShortcutsOpen] = useState(false);
  const [onboarding, setOnboarding] = useState(needsOnboarding);
  const { phase } = useAventasAccount();
  const game = useLiveGame(phase === 'signed-in');
  useEffect(() => {
    void applyCloseToTray(storedPref('minimizeToTray', true));
  }, []);
  const valorantStatus = useValorantStatus();
  const gameRunning =
    valorantStatus.phase === 'ready' && valorantStatus.response.status === 'running';
  const [sessionStart, setSessionStart] = useState<number | null>(null);
  const [sessionSeconds, setSessionSeconds] = useState(0);

  useEffect(() => {
    if (!gameRunning) {
      setSessionStart(null);
      setSessionSeconds(0);
    } else {
      setSessionStart((t) => t ?? Date.now());
    }
  }, [gameRunning]);

  useEffect(() => {
    if (!sessionStart || !gameRunning) return;
    const timer = window.setInterval(() => {
      setSessionSeconds(Math.floor((Date.now() - sessionStart) / 1000));
    }, 1000);
    return () => window.clearInterval(timer);
  }, [sessionStart, gameRunning]);

  const Page = PAGES[active];
  const item = NAV_ITEMS.find((entry) => entry.id === active)!;
  const isDemo = item.label.startsWith('Demo:');

  useEffect(() => {
    const keydown = (event: KeyboardEvent) => {
      const target = event.target as HTMLElement | null;
      const isEditable =
        target instanceof HTMLInputElement ||
        target instanceof HTMLTextAreaElement ||
        target instanceof HTMLSelectElement ||
        Boolean(target?.isContentEditable);

      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'k') {
        event.preventDefault();
        setShortcutsOpen(false);
        setSearchOpen((value) => !value);
      } else if ((event.ctrlKey || event.metaKey) && event.key === '/') {
        event.preventDefault();
        setSearchOpen(false);
        setShortcutsOpen((value) => !value);
      } else if (
        !isEditable &&
        event.key === '?' &&
        !event.ctrlKey &&
        !event.metaKey &&
        !event.altKey
      ) {
        event.preventDefault();
        setSearchOpen(false);
        setShortcutsOpen((value) => !value);
      } else if (event.key === 'Escape') {
        setSearchOpen(false);
        setShortcutsOpen(false);
      }
    };
    window.addEventListener('keydown', keydown);
    return () => window.removeEventListener('keydown', keydown);
  }, []);

  return (
    <div className="app-shell flex h-screen w-screen min-w-[320px] overflow-hidden text-ink">
      <Sidebar active={active} onNavigate={setActive} onSearch={() => setSearchOpen(true)} />
      <div className="flex min-w-0 flex-1 flex-col overflow-hidden">
        <header className="app-topbar z-20 flex h-[64px] shrink-0 items-center justify-between gap-4 px-5 backdrop-blur-xl xl:px-10">
          <div className="flex min-w-0 items-center gap-3">
            <span className="hidden text-[12px] font-semibold text-ink-muted md:inline">
              Companion
            </span>
            <span className="hidden h-[13px] w-px bg-line/70 md:inline" aria-hidden="true" />
            <span className="truncate font-display text-[14px] font-semibold text-ink">
              {item.label.startsWith('Demo: ') ? item.label.replace('Demo: ', '') : item.label}
            </span>
            {isDemo && (
              <span className="a-chip hidden md:inline-flex" data-tone="warning">
                Sample data
              </span>
            )}
          </div>
          <div className="flex shrink-0 items-center gap-3 xl:gap-5">
            <LiveStrip game={game} />
            <span className="hidden items-center gap-2 text-[11px] text-ink-muted sm:flex">
              <span
                className={
                  'a-status-dot ' + (phase === 'signed-in' ? 'text-win' : 'text-ink-muted')
                }
              />
              {phase === 'signed-in'
                ? 'Account connected'
                : phase === 'checking'
                  ? 'Connecting…'
                  : 'Guest session'}
            </span>
            <span className="hidden h-5 w-px bg-line/70 md:block" />
            <button
              type="button"
              onClick={() => setSearchOpen(true)}
              className="a-button !px-3 !py-1.5"
              title="Find a page (Ctrl+K)"
            >
              <svg
                width="15"
                height="15"
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                strokeWidth="1.8"
                aria-hidden="true"
              >
                <circle cx="10.8" cy="10.8" r="6.5" />
                <path d="m16 16 5 5" />
              </svg>
              <span className="sr-only sm:not-sr-only sm:inline">Quick jump</span>
              <kbd
                aria-hidden="true"
                className="ml-1 hidden font-mono text-[10px] text-ink-muted lg:inline"
              >
                Ctrl K
              </kbd>
            </button>
          </div>
        </header>
        <UpdateBar />
        <OfflineBanner />
        <main
          key={active}
          className="app-main min-w-0 flex-1 overflow-y-auto"
          tabIndex={0}
          aria-label={item.label}
        >
          <div className="app-main-inner a-view-in">
            <Suspense fallback={<p className="px-1 py-8 text-[13px] text-ink-muted">Loading…</p>}>
              <Page
                onNavigate={setActive}
                valorantStatus={valorantStatus}
                sessionSeconds={sessionSeconds}
              />
            </Suspense>
          </div>
        </main>
      </div>
      <CommandPalette
        open={searchOpen}
        active={active}
        onClose={() => setSearchOpen(false)}
        onOpenShortcuts={() => setShortcutsOpen(true)}
        onNavigate={(page) => {
          setActive(page);
          setSearchOpen(false);
        }}
      />
      <ShortcutsModal open={shortcutsOpen} onClose={() => setShortcutsOpen(false)} />
      {onboarding && (
        <Onboarding
          onDone={() => {
            setOnboarding(false);
            setActive('overview');
          }}
        />
      )}
    </div>
  );
}

function App() {
  return (
    <AccountProvider>
      <UpdaterProvider>
        <Workbench />
      </UpdaterProvider>
    </AccountProvider>
  );
}
export default App;
