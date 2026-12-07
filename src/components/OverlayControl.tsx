import { useState } from 'react';
import { isDesktopShell, setOverlayVisible } from '../services/overlayWindow';
import {
  useOverlayPrefs,
  type OverlayCorner,
  type OverlayLayout,
  type OverlayPrefs,
} from '../services/overlayPrefs';

type ToggleKey = 'showKD' | 'showACS' | 'showHS' | 'showRR' | 'showSessionWL';

const WIDGET_TOGGLES: ReadonlyArray<{ key: ToggleKey; label: string; hint: string }> = [
  { key: 'showKD', label: 'K/D Ratio', hint: 'Career K/D' },
  { key: 'showACS', label: 'ACS', hint: 'Average Combat Score' },
  { key: 'showHS', label: 'Headshot %', hint: 'Headshot rate' },
  { key: 'showRR', label: 'Rank / RR', hint: 'Current & target rank' },
  { key: 'showSessionWL', label: 'Session W-L', hint: 'Last 5 games record' },
];

const CORNER_OPTIONS: ReadonlyArray<{ value: OverlayCorner; label: string }> = [
  { value: 'top-left', label: 'Top Left' },
  { value: 'top-right', label: 'Top Right' },
  { value: 'bottom-left', label: 'Bottom Left' },
  { value: 'bottom-right', label: 'Bottom Right' },
];

const LAYOUT_OPTIONS: ReadonlyArray<{ value: OverlayLayout; label: string; detail: string }> = [
  { value: 'compact', label: 'Compact', detail: 'Minimal HUD' },
  { value: 'expanded', label: 'Expanded', detail: 'Full breakdown' },
];

/**
 * The practice HUD is demo-only and always click-through. No interactive
 * overlay control should take focus or mouse input away from VALORANT.
 */
export function OverlayControl() {
  const desktop = isDesktopShell();
  const [acknowledged, setAcknowledged] = useState(false);
  const [visible, setVisible] = useState(false);
  const [busy, setBusy] = useState(false);
  const [message, setMessage] = useState<string | null>(null);
  const { prefs, updatePrefs, resetPrefs } = useOverlayPrefs();

  async function toggle(show: boolean) {
    if (busy || !desktop) return;
    setBusy(true);
    setMessage(null);
    try {
      // Rust applies click-through *before* showing the overlay.
      const changed = await setOverlayVisible(show);
      if (!changed) {
        setMessage(
          'The Windows overlay could not be updated. It remains hidden if click-through is unavailable.',
        );
        if (show) setVisible(false);
        return;
      }
      setVisible(show);
    } catch {
      setMessage('The Windows overlay could not be updated.');
      setVisible(false);
    } finally {
      setBusy(false);
    }
  }

  function handleToggleWidget(key: ToggleKey) {
    updatePrefs({ [key]: !prefs[key] } as Partial<OverlayPrefs>);
  }

  return (
    <div className="space-y-5">
      <div className="flex items-start justify-between gap-3">
        <div>
          <p className="font-display text-[16px] font-semibold text-ink">Practice overlay</p>
          <p className="mt-1 text-[11px] text-ink-muted">
            Sample personal post-match analysis only. Not official Riot data.
          </p>
        </div>
        <span className="a-chip" data-tone={visible ? 'live' : 'neutral'}>
          {visible ? 'Visible' : 'Hidden'}
        </span>
      </div>

      {!desktop && (
        <div className="a-empty !p-4">
          Install the Windows desktop app to use the overlay. Browser previews cannot control native
          game windows.
        </div>
      )}

      <label className="flex cursor-pointer items-start gap-3 rounded-[8px] border border-line bg-app/45 p-4 text-[12px] leading-6 text-ink-muted">
        <input
          type="checkbox"
          checked={acknowledged}
          disabled={busy}
          onChange={(event) => {
            const checked = event.target.checked;
            setAcknowledged(checked);
            if (!checked && visible) void toggle(false);
          }}
          className="mt-1 accent-accent"
        />
        <span>
          I understand this overlay shows simulated historical statistics, not my verified VALORANT
          history or live match information.
        </span>
      </label>

      <div className="flex flex-wrap items-center gap-3">
        <button
          type="button"
          className="a-button a-button-primary"
          disabled={!desktop || busy || (!acknowledged && !visible)}
          onClick={() => void toggle(!visible)}
        >
          {busy ? 'Updating…' : visible ? 'Hide preview overlay' : 'Show preview overlay'}
        </button>
        <p className="text-[11px] text-ink-muted">Mouse input always passes through to the game.</p>
      </div>

      {message && (
        <p role="status" className="text-[11px] leading-5 text-amber-300">
          {message}
        </p>
      )}

      {/* Overlay Customization */}
      <div className="space-y-4 border-t border-line pt-4">
        <div className="flex items-center justify-between gap-2">
          <div>
            <p className="text-[13px] font-semibold text-ink">Overlay customization</p>
            <p className="text-[11px] text-ink-muted">
              Choose which stats appear and where the HUD anchors on screen.
            </p>
          </div>
          <button
            type="button"
            onClick={resetPrefs}
            className="rounded-[6px] border border-line bg-app/50 px-2.5 py-1 text-[11px] font-medium text-ink-muted transition-colors hover:border-white/20 hover:text-ink"
          >
            Reset defaults
          </button>
        </div>

        {/* Widget Toggles */}
        <div>
          <p className="mb-2 text-[11px] font-medium uppercase tracking-wider text-ink-muted">
            Visible widgets
          </p>
          <div className="grid grid-cols-1 gap-2 sm:grid-cols-2">
            {WIDGET_TOGGLES.map((item) => {
              const checked = prefs[item.key];
              return (
                <label
                  key={item.key}
                  className={`flex cursor-pointer items-center justify-between gap-2 rounded-[8px] border px-3 py-2 text-[12px] transition-colors ${
                    checked
                      ? 'border-accent/40 bg-accent/10 text-ink'
                      : 'border-line bg-app/40 text-ink-muted hover:border-white/15'
                  }`}
                >
                  <span className="min-w-0">
                    <span className="block font-medium">{item.label}</span>
                    <span className="block truncate text-[10px] text-ink-muted">{item.hint}</span>
                  </span>
                  <input
                    type="checkbox"
                    checked={checked}
                    onChange={() => handleToggleWidget(item.key)}
                    className="h-4 w-4 shrink-0 accent-accent"
                  />
                </label>
              );
            })}
          </div>
        </div>

        {/* Layout & Corner */}
        <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
          <div>
            <p className="mb-2 text-[11px] font-medium uppercase tracking-wider text-ink-muted">
              Layout density
            </p>
            <div className="grid grid-cols-2 gap-2">
              {LAYOUT_OPTIONS.map((opt) => {
                const active = prefs.layout === opt.value;
                return (
                  <button
                    key={opt.value}
                    type="button"
                    aria-pressed={active}
                    onClick={() => updatePrefs({ layout: opt.value })}
                    className={`rounded-[8px] border px-3 py-2 text-left transition-colors ${
                      active
                        ? 'border-accent bg-accent/15 text-ink'
                        : 'border-line bg-app/40 text-ink-muted hover:border-white/15 hover:text-ink'
                    }`}
                  >
                    <span className="block text-[12px] font-semibold">{opt.label}</span>
                    <span className="block text-[10px] text-ink-muted">{opt.detail}</span>
                  </button>
                );
              })}
            </div>
          </div>

          <div>
            <p className="mb-2 text-[11px] font-medium uppercase tracking-wider text-ink-muted">
              Screen corner
            </p>
            <div className="grid grid-cols-2 gap-2">
              {CORNER_OPTIONS.map((opt) => {
                const active = prefs.corner === opt.value;
                return (
                  <button
                    key={opt.value}
                    type="button"
                    aria-pressed={active}
                    onClick={() => updatePrefs({ corner: opt.value })}
                    className={`rounded-[8px] border px-2.5 py-1.5 text-[11px] font-medium transition-colors ${
                      active
                        ? 'border-accent bg-accent/15 text-ink'
                        : 'border-line bg-app/40 text-ink-muted hover:border-white/15 hover:text-ink'
                    }`}
                  >
                    {opt.label}
                  </button>
                );
              })}
            </div>
          </div>
        </div>

        {/* Opacity Slider */}
        <div>
          <div className="mb-1.5 flex items-center justify-between text-[11px]">
            <label
              htmlFor="overlay-opacity-slider"
              className="font-medium uppercase tracking-wider text-ink-muted"
            >
              Overlay opacity
            </label>
            <span className="tr-num font-semibold text-ink">{prefs.opacity}%</span>
          </div>
          <input
            id="overlay-opacity-slider"
            type="range"
            min={40}
            max={100}
            step={5}
            value={prefs.opacity}
            onChange={(event) => updatePrefs({ opacity: Number(event.target.value) })}
            className="w-full cursor-pointer accent-accent"
          />
          <div className="mt-1 flex justify-between text-[10px] text-ink-muted">
            <span>40%</span>
            <span>70%</span>
            <span>100%</span>
          </div>
        </div>
      </div>

      <p className="border-t border-line pt-4 text-[11px] leading-5 text-ink-muted">
        If Windows cannot enable click-through, the overlay will not open. This build never reads
        process memory, provides live opponent information, or changes gameplay inputs.
      </p>
    </div>
  );
}
