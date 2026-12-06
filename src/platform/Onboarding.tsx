import { useEffect, useRef, useState } from 'react';
import { isPermissionGranted, requestPermission } from '@tauri-apps/plugin-notification';
import { useAventasAccount } from './AccountContext';
import { applyCloseToTray, applyLaunchOnStartup, setStoredPref, storedPref } from './desktopPrefs';

const DONE_KEY = 'aventas.onboarded';
const STEPS = ['Welcome', 'Account', 'Desktop'] as const;

export function needsOnboarding(): boolean {
  try {
    return localStorage.getItem(DONE_KEY) !== '1';
  } catch {
    return false;
  }
}

function finish() {
  try {
    localStorage.setItem(DONE_KEY, '1');
  } catch {
    /* storage unavailable */
  }
}

function Choice({
  id,
  label,
  hint,
  checked,
  onChange,
}: {
  id: string;
  label: string;
  hint: string;
  checked: boolean;
  onChange: (next: boolean) => void;
}) {
  return (
    <label
      htmlFor={id}
      className="flex cursor-pointer items-start gap-3 rounded-lg border border-line bg-app/40 p-3.5 hover:border-ink-muted/40"
    >
      <input
        id={id}
        type="checkbox"
        checked={checked}
        onChange={(e) => onChange(e.target.checked)}
        className="mt-0.5 h-4 w-4 accent-[rgb(var(--color-accent))]"
      />
      <span className="min-w-0">
        <span className="block text-[13px] font-medium text-ink">{label}</span>
        <span className="mt-0.5 block text-[11px] leading-relaxed text-ink-muted">{hint}</span>
      </span>
    </label>
  );
}

/** First-run setup: connect the account and pick how the app behaves on Windows. */
export function Onboarding({ onDone }: { onDone: () => void }) {
  const { phase, account, loginWithBrowser, browserError } = useAventasAccount();
  const [step, setStep] = useState(0);
  const [waiting, setWaiting] = useState(false);
  const [startup, setStartup] = useState(true);
  const [tray, setTray] = useState(storedPref('minimizeToTray', true));
  const [alerts, setAlerts] = useState(storedPref('notifyMatchSummary', true));
  const heading = useRef<HTMLHeadingElement>(null);

  useEffect(() => {
    heading.current?.focus();
  }, [step]);
  useEffect(() => {
    if (phase === 'signed-in' || browserError) setWaiting(false);
  }, [phase, browserError]);

  const signIn = async () => {
    setWaiting(true);
    await loginWithBrowser();
  };

  const save = async () => {
    setStoredPref('launchOnStartup', startup);
    setStoredPref('minimizeToTray', tray);
    setStoredPref('notifyMatchSummary', alerts);
    await Promise.all([applyLaunchOnStartup(startup), applyCloseToTray(tray)]);
    if (alerts) {
      try {
        if (!(await isPermissionGranted())) await requestPermission();
      } catch {
        /* browser preview */
      }
    }
    finish();
    onDone();
  };

  const skip = () => {
    finish();
    onDone();
  };

  return (
    <div className="fixed inset-0 z-[60] flex items-center justify-center bg-[#020508]/85 px-4 backdrop-blur-[7px]">
      <section
        role="dialog"
        aria-modal="true"
        aria-labelledby="onboarding-title"
        className="w-full max-w-[520px] overflow-hidden rounded-xl border border-line bg-panel shadow-[0_30px_100px_rgba(0,0,0,.62)]"
      >
        <div className="flex items-center justify-between border-b border-line px-6 py-3.5">
          <ol className="flex items-center gap-2 text-[11px]" aria-label="Setup progress">
            {STEPS.map((label, index) => (
              <li
                key={label}
                aria-current={index === step ? 'step' : undefined}
                className={
                  index === step
                    ? 'font-semibold text-ink'
                    : index < step
                      ? 'text-ink-muted'
                      : 'text-ink-muted/60'
                }
              >
                {index + 1}. {label}
              </li>
            ))}
          </ol>
          <button
            type="button"
            onClick={skip}
            className="text-[11px] text-ink-muted hover:text-ink"
          >
            Skip setup
          </button>
        </div>

        <div className="px-6 py-6">
          {step === 0 && (
            <>
              <h2
                id="onboarding-title"
                ref={heading}
                tabIndex={-1}
                className="font-display text-[22px] font-semibold text-ink outline-none"
              >
                Set up Aventas Companion
              </h2>
              <p className="mt-2 text-[13px] leading-6 text-ink-muted">
                Two quick steps. Here is what the app does while it runs:
              </p>
              <ul className="mt-4 space-y-2.5 text-[13px] text-ink">
                <li>
                  <span className="font-semibold">Live match bar.</span>{' '}
                  <span className="text-ink-muted">
                    Map, mode and score at the top while you play.
                  </span>
                </li>
                <li>
                  <span className="font-semibold">Syncs after each match.</span>{' '}
                  <span className="text-ink-muted">
                    Your stats refresh on their own, with an optional Windows alert.
                  </span>
                </li>
                <li>
                  <span className="font-semibold">Works offline.</span>{' '}
                  <span className="text-ink-muted">
                    Your last synced stats stay readable without a connection.
                  </span>
                </li>
              </ul>
            </>
          )}

          {step === 1 && (
            <>
              <h2
                id="onboarding-title"
                ref={heading}
                tabIndex={-1}
                className="font-display text-[22px] font-semibold text-ink outline-none"
              >
                Connect your Aventas account
              </h2>
              {phase === 'signed-in' ? (
                <p className="mt-3 rounded-lg border border-win/30 bg-win/10 px-3.5 py-3 text-[13px] text-ink">
                  Connected as <span className="font-semibold">{account?.name}</span>.
                </p>
              ) : (
                <>
                  <p className="mt-2 text-[13px] leading-6 text-ink-muted">
                    Your browser opens aventasgaming.com. Approve the request there and this window
                    picks it up. No password is typed into this app.
                  </p>
                  <button
                    type="button"
                    onClick={() => {
                      void signIn();
                    }}
                    disabled={waiting}
                    className="a-button a-button-primary mt-4"
                  >
                    {waiting ? 'Waiting for your browser…' : 'Sign in with browser'}
                  </button>
                  {browserError && (
                    <p role="alert" className="mt-3 text-[12px] text-loss">
                      {browserError}
                    </p>
                  )}
                  <p className="mt-3 text-[11px] text-ink-muted">
                    You can also do this later from Live Tracker.
                  </p>
                </>
              )}
            </>
          )}

          {step === 2 && (
            <>
              <h2
                id="onboarding-title"
                ref={heading}
                tabIndex={-1}
                className="font-display text-[22px] font-semibold text-ink outline-none"
              >
                How should it run on Windows?
              </h2>
              <p className="mt-2 text-[13px] text-ink-muted">
                You can change these any time in Settings.
              </p>
              <div className="mt-4 space-y-2.5">
                <Choice
                  id="ob-startup"
                  label="Start with Windows"
                  hint="Opens quietly in the tray when you sign in, so match sync is ready before you queue."
                  checked={startup}
                  onChange={setStartup}
                />
                <Choice
                  id="ob-tray"
                  label="Keep running when closed"
                  hint="Closing the window sends it to the tray. Use Quit in the tray menu to exit."
                  checked={tray}
                  onChange={setTray}
                />
                <Choice
                  id="ob-alerts"
                  label="Match summary alerts"
                  hint="A Windows notification when your result is synced after a match."
                  checked={alerts}
                  onChange={setAlerts}
                />
              </div>
            </>
          )}
        </div>

        <div className="flex items-center justify-between border-t border-line bg-app/50 px-6 py-3.5">
          <button
            type="button"
            onClick={() => setStep((s) => s - 1)}
            disabled={step === 0}
            className="a-button disabled:invisible"
          >
            Back
          </button>
          {step < STEPS.length - 1 ? (
            <button
              type="button"
              onClick={() => setStep((s) => s + 1)}
              className="a-button a-button-primary"
            >
              {step === 1 && phase !== 'signed-in' ? 'Not now' : 'Continue'}
            </button>
          ) : (
            <button
              type="button"
              onClick={() => {
                void save();
              }}
              className="a-button a-button-primary"
            >
              Finish
            </button>
          )}
        </div>
      </section>
    </div>
  );
}
