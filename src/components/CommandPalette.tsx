import { useEffect, useMemo, useRef, useState } from 'react';
import { NAV_ITEMS, type NavId } from './nav';

interface CommandPaletteProps {
  open: boolean;
  active: NavId;
  onClose: () => void;
  onNavigate: (page: NavId) => void;
  onOpenShortcuts?: () => void;
}

interface CommandEntry {
  id: string;
  label: string;
  kind: 'page' | 'action';
  navId?: NavId;
  badge?: string;
  keywords?: string[];
}

export function CommandPalette({
  open,
  active,
  onClose,
  onNavigate,
  onOpenShortcuts,
}: CommandPaletteProps) {
  const [query, setQuery] = useState('');
  const [highlighted, setHighlighted] = useState(0);
  const ref = useRef<HTMLInputElement>(null);
  const itemRefs = useRef<Record<string, HTMLButtonElement | null>>({});
  const previousFocusRef = useRef<HTMLElement | null>(null);
  const wasOpenRef = useRef(false);

  const entries = useMemo<CommandEntry[]>(() => {
    const pages: CommandEntry[] = NAV_ITEMS.filter((item) => item.enabled).map((item) => ({
      id: item.id,
      label: item.label,
      kind: 'page',
      navId: item.id,
      badge: item.label.startsWith('Demo:') ? 'Sample' : undefined,
      keywords: [
        ...(item.id === 'live' ? ['riot'] : []),
        ...(item.id === 'tournaments' ? ['event'] : []),
        ...(item.id === 'utilities' ? ['hardware'] : []),
      ],
    }));

    const actions: CommandEntry[] = [
      {
        id: 'action-shortcuts',
        label: 'Keyboard shortcuts',
        kind: 'action',
        badge: '?',
        keywords: ['help', 'hotkeys', 'keys', 'shortcuts'],
      },
      {
        id: 'action-settings',
        label: 'Jump to Settings',
        kind: 'action',
        navId: 'settings',
        badge: 'Action',
        keywords: ['preferences', 'theme', 'appearance', 'config'],
      },
    ];

    return [...pages, ...actions];
  }, []);

  const results = useMemo(() => {
    const needle = query.toLowerCase().trim();
    return entries.filter(
      (entry) =>
        !needle ||
        entry.label.toLowerCase().includes(needle) ||
        entry.keywords?.some((k) => k.includes(needle)),
    );
  }, [entries, query]);

  useEffect(() => {
    if (open && !wasOpenRef.current) {
      previousFocusRef.current = document.activeElement as HTMLElement | null;
      wasOpenRef.current = true;
      ref.current?.focus();
    } else if (!open && wasOpenRef.current) {
      wasOpenRef.current = false;
      setQuery('');
      setHighlighted(0);
      previousFocusRef.current?.focus();
      previousFocusRef.current = null;
    }
  }, [open]);

  useEffect(() => {
    setHighlighted(0);
  }, [query]);

  useEffect(() => {
    if (!open) return;
    const selected = results[highlighted];
    if (!selected) return;
    itemRefs.current[selected.id]?.scrollIntoView({ block: 'nearest' });
  }, [open, highlighted, results]);

  if (!open) return null;

  function submit(index: number) {
    const entry = results[index];
    if (!entry) return;
    if (entry.id === 'action-shortcuts') {
      onClose();
      onOpenShortcuts?.();
      return;
    }
    if (entry.navId) {
      onNavigate(entry.navId);
      onClose();
    }
  }

  return (
    <div
      className="fixed inset-0 z-50 flex justify-center bg-[#04070D]/80 px-4 pt-[12vh] backdrop-blur-[8px]"
      onMouseDown={(event) => {
        if (event.target === event.currentTarget) onClose();
      }}
    >
      <section
        role="dialog"
        aria-modal="true"
        aria-labelledby="command-title"
        className="h-fit w-full max-w-[540px] overflow-hidden rounded-[12px] border border-white/[0.08] bg-[#101622] shadow-[0_24px_80px_rgba(0,0,0,0.75)]"
      >
        <div className="flex items-center gap-3 border-b border-white/[0.07] px-4 py-3.5">
          <svg
            width="18"
            height="18"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth="1.8"
            className="shrink-0 text-ink-muted"
            aria-hidden="true"
          >
            <circle cx="10.8" cy="10.8" r="7" />
            <path d="m16 16 5 5" />
          </svg>
          <label htmlFor="command-input" id="command-title" className="sr-only">
            Find a Companion page
          </label>
          <input
            id="command-input"
            ref={ref}
            value={query}
            onChange={(event) => setQuery(event.target.value)}
            onKeyDown={(event) => {
              if (event.key === 'ArrowDown') {
                event.preventDefault();
                setHighlighted((n) => (n + 1) % Math.max(1, results.length));
              }
              if (event.key === 'ArrowUp') {
                event.preventDefault();
                setHighlighted(
                  (n) => (n - 1 + Math.max(1, results.length)) % Math.max(1, results.length),
                );
              }
              if (event.key === 'Enter') {
                event.preventDefault();
                submit(highlighted);
              }
              if (event.key === 'Escape') {
                event.preventDefault();
                onClose();
              }
              if (event.key === 'Tab') {
                // Keep keyboard focus inside this single-input command dialog.
                event.preventDefault();
                ref.current?.focus();
              }
            }}
            role="combobox"
            aria-expanded="true"
            aria-autocomplete="list"
            aria-controls="command-results"
            aria-activedescendant={
              results[highlighted] ? 'command-' + results[highlighted].id : undefined
            }
            placeholder="Search pages, competitions, tools…"
            autoComplete="off"
            className="w-full bg-transparent text-[13.5px] text-ink outline-none placeholder:text-ink-muted/70"
          />
          <kbd className="rounded-[5px] border border-white/[0.08] bg-white/[0.04] px-1.5 py-0.5 font-mono text-[10px] text-ink-muted">
            ESC
          </kbd>
        </div>
        <p className="px-4 pb-1.5 pt-3 text-[10px] font-semibold uppercase tracking-[0.08em] text-ink-muted/70">
          Navigate or run action
        </p>
        <div
          id="command-results"
          role="listbox"
          aria-label="Companion pages and actions"
          className="max-h-[340px] overflow-y-auto px-2 pb-2"
        >
          {results.length === 0 && (
            <p className="px-3 py-8 text-center text-xs text-ink-muted">
              No matching page. Try “tracker” or “tournaments”.
            </p>
          )}
          {results.map((item, index) => (
            <button
              ref={(el) => {
                itemRefs.current[item.id] = el;
              }}
              id={'command-' + item.id}
              key={item.id}
              role="option"
              aria-selected={highlighted === index}
              type="button"
              onMouseEnter={() => setHighlighted(index)}
              onClick={() => submit(index)}
              className={
                'relative flex w-full items-center justify-between rounded-[7px] px-3 py-2.5 text-left text-[13px] transition-colors ' +
                (highlighted === index
                  ? 'bg-white/[0.07] text-ink'
                  : 'text-ink-muted hover:text-ink')
              }
            >
              <span className="truncate font-medium">{item.label}</span>
              <span className="flex items-center gap-2 text-[10.5px] text-ink-muted">
                {item.kind === 'page' && item.navId === active && (
                  <span className="text-accent">Current</span>
                )}
                {item.badge && (
                  <span className="rounded-[5px] border border-white/[0.08] bg-white/[0.04] px-1.5 py-0.5 text-[10px]">
                    {item.badge}
                  </span>
                )}
              </span>
            </button>
          ))}
        </div>
        <div className="flex items-center gap-4 border-t border-white/[0.06] bg-[#0B0F18]/80 px-4 py-2.5 text-[10.5px] text-ink-muted">
          <span>↑ ↓ Navigate</span>
          <span>Enter to open</span>
          <span>Esc to close</span>
        </div>
      </section>
    </div>
  );
}
