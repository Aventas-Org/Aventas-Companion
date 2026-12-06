import { useEffect, useState } from 'react';

export function OfflineBanner() {
  const [online, setOnline] = useState(() =>
    typeof navigator !== 'undefined' ? navigator.onLine : true,
  );

  useEffect(() => {
    const handleOnline = () => setOnline(true);
    const handleOffline = () => setOnline(false);

    window.addEventListener('online', handleOnline);
    window.addEventListener('offline', handleOffline);
    return () => {
      window.removeEventListener('online', handleOnline);
      window.removeEventListener('offline', handleOffline);
    };
  }, []);

  if (online) return null;

  return (
    <div
      role="status"
      aria-live="polite"
      className="flex items-center justify-between gap-3 border-b border-warn/30 bg-warn/10 px-5 py-2 text-[12px] text-ink xl:px-10"
    >
      <div className="flex items-center gap-2.5">
        <span className="a-status-dot text-warn" aria-hidden="true" />
        <span className="font-medium text-warn">Offline</span>
        <span className="text-ink-muted">
          No network connection detected. Live sync and tournament updates are paused.
        </span>
      </div>
    </div>
  );
}
