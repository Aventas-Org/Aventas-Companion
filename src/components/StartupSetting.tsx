import { useEffect, useState } from 'react';
import { disable, enable, isEnabled } from '@tauri-apps/plugin-autostart';
import { SectionCard } from './SectionCard';

/** Launch-on-startup toggle. A startup launch opens straight to the tray. */
export function StartupSetting() {
  const [on, setOn] = useState<boolean | null>(null);
  const [error, setError] = useState('');

  useEffect(() => {
    isEnabled().then(setOn).catch(() => setOn(null));
  }, []);

  const toggle = async () => {
    if (on === null) return;
    setError('');
    try {
      if (on) await disable(); else await enable();
      setOn(await isEnabled());
    } catch {
      setError('Windows did not accept the change. Try again.');
    }
  };

  return (
    <SectionCard title="Desktop" subtitle="Closing the window keeps Aventas in the tray. Use Quit from the tray icon to exit.">
      <label className="flex cursor-pointer items-center justify-between gap-4">
        <span>
          <span className="block text-[13px] text-ink">Start with Windows</span>
          <span className="block text-[12px] text-ink-muted">Opens quietly in the tray when you sign in to Windows.</span>
        </span>
        <input
          type="checkbox"
          className="h-4 w-4 accent-[var(--color-accent)]"
          checked={on === true}
          disabled={on === null}
          onChange={() => void toggle()}
        />
      </label>
      {on === null && <p className="mt-2 text-[12px] text-ink-muted">Available in the installed desktop app.</p>}
      {error && <p role="alert" className="mt-2 text-[12px] text-loss">{error}</p>}
    </SectionCard>
  );
}
