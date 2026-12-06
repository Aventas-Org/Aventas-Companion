import { useEffect, useState } from 'react';
import { SectionCard } from './SectionCard';
import { clearCrashReports, listCrashReports, type CrashReport } from '../platform/crashReports';

/** Reports stay on this PC; the player chooses whether to share one. */
export function CrashReportsCard() {
  const [reports, setReports] = useState<CrashReport[]>([]);
  const [note, setNote] = useState('');
  useEffect(() => {
    void listCrashReports().then(setReports);
  }, []);

  const copy = async (report: CrashReport) => {
    try {
      await navigator.clipboard.writeText(report.text);
      setNote(`Copied ${report.name}.`);
    } catch {
      setNote('Could not copy to the clipboard.');
    }
  };
  const clear = async () => {
    await clearCrashReports();
    setReports([]);
    setNote('Reports cleared.');
  };

  return (
    <SectionCard
      title="Crash reports"
      subtitle="Saved on this PC only. Copy one into a bug report if something breaks."
    >
      {reports.length === 0 ? (
        <p className="text-[13px] text-ink-muted">No crashes recorded.</p>
      ) : (
        <>
          <ul className="divide-y divide-line/60">
            {reports.slice(0, 5).map((report) => (
              <li key={report.name} className="flex items-center justify-between gap-3 py-2.5">
                <span className="min-w-0">
                  <span className="block truncate font-mono text-[12px] text-ink">
                    {report.text
                      .split('\n')
                      .find((l) => l.trim() && !/^(Aventas|Kind|Time|OS)/.test(l)) ?? report.name}
                  </span>
                  <span className="text-[11px] text-ink-muted">
                    {new Date(report.saved_at * 1000).toLocaleString()}
                  </span>
                </span>
                <button
                  type="button"
                  className="a-button !py-1"
                  onClick={() => {
                    void copy(report);
                  }}
                >
                  Copy
                </button>
              </li>
            ))}
          </ul>
          <button
            type="button"
            className="a-button mt-3"
            onClick={() => {
              void clear();
            }}
          >
            Clear reports
          </button>
        </>
      )}
      {note && (
        <p role="status" className="mt-2 text-[11px] text-ink-muted">
          {note}
        </p>
      )}
    </SectionCard>
  );
}
