import { useEffect, useRef } from 'react';

interface ShortcutsModalProps {
  open: boolean;
  onClose: () => void;
}

const SHORTCUTS = [
  { keys: ['Ctrl', 'K'], description: 'Open Command Palette (Quick jump)' },
  { keys: ['?'], description: 'Open Keyboard Shortcuts' },
  { keys: ['Ctrl', '/'], description: 'Toggle Keyboard Shortcuts' },
  { keys: ['↑', '↓'], description: 'Navigate Command Palette results' },
  { keys: ['Enter'], description: 'Open selected page or action' },
  { keys: ['Esc'], description: 'Close modal or drawer' },
] as const;

export function ShortcutsModal({ open, onClose }: ShortcutsModalProps) {
  const closeButtonRef = useRef<HTMLButtonElement>(null);
  const previousFocusRef = useRef<HTMLElement | null>(null);
  const wasOpenRef = useRef(false);

  useEffect(() => {
    if (open && !wasOpenRef.current) {
      previousFocusRef.current = document.activeElement as HTMLElement | null;
      wasOpenRef.current = true;
      closeButtonRef.current?.focus();
    } else if (!open && wasOpenRef.current) {
      wasOpenRef.current = false;
      previousFocusRef.current?.focus();
      previousFocusRef.current = null;
    }
  }, [open]);

  useEffect(() => {
    if (!open) return;
    const handleKeyDown = (event: KeyboardEvent) => {
      if (event.key === 'Escape') {
        event.preventDefault();
        onClose();
      } else if (event.key === 'Tab') {
        event.preventDefault();
        closeButtonRef.current?.focus();
      }
    };
    window.addEventListener('keydown', handleKeyDown);
    return () => window.removeEventListener('keydown', handleKeyDown);
  }, [open, onClose]);

  if (!open) return null;

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-[#020508]/75 px-4 backdrop-blur-[7px]"
      onMouseDown={(event) => {
        if (event.target === event.currentTarget) onClose();
      }}
    >
      <section
        role="dialog"
        aria-modal="true"
        aria-labelledby="shortcuts-modal-title"
        className="w-full max-w-[460px] overflow-hidden rounded-xl border border-line bg-panel shadow-[0_30px_100px_rgba(0,0,0,.62)]"
      >
        <div className="flex items-center justify-between border-b border-line px-5 py-4">
          <div>
            <p className="av-eyebrow">Navigation</p>
            <h2
              id="shortcuts-modal-title"
              className="mt-1 font-display text-[17px] font-semibold text-ink"
            >
              Keyboard shortcuts
            </h2>
          </div>
          <button
            ref={closeButtonRef}
            type="button"
            onClick={onClose}
            aria-label="Close keyboard shortcuts"
            className="a-button !px-2.5 !py-1.5"
          >
            <span className="font-mono text-[10px] text-ink-muted">ESC</span>
          </button>
        </div>

        <ul className="divide-y divide-line/60 px-5 py-2">
          {SHORTCUTS.map((shortcut) => (
            <li
              key={shortcut.description}
              className="flex items-center justify-between gap-4 py-3 text-[13px]"
            >
              <span className="text-ink-muted">{shortcut.description}</span>
              <span className="flex shrink-0 items-center gap-1.5">
                {shortcut.keys.map((key) => (
                  <kbd
                    key={key}
                    className="rounded border border-line bg-app/70 px-2 py-0.5 font-mono text-[11px] text-ink"
                  >
                    {key}
                  </kbd>
                ))}
              </span>
            </li>
          ))}
        </ul>

        <div className="border-t border-line bg-app/50 px-5 py-3 text-[11px] text-ink-muted">
          Press{' '}
          <kbd className="rounded border border-line px-1.5 py-0.5 font-mono text-[10px] text-ink">
            Esc
          </kbd>{' '}
          or click outside to close.
        </div>
      </section>
    </div>
  );
}
