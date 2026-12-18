import React, { lazy, Suspense } from 'react';
import ReactDOM from 'react-dom/client';
import { ErrorBoundary } from './components/ErrorBoundary';
import { detectAppView } from './services/overlayWindow';
import { initTheme } from './services/theme';
import { watchUnhandledErrors } from './platform/crashReports';
import './index.css';
import './styles/hud.css';

// Each window downloads only its own UI.
const App = lazy(() => import('./App'));
const OverlayPage = lazy(() =>
  import('./pages/OverlayPage').then((m) => ({ default: m.OverlayPage })),
);

// Theme variables are written to <html> before React renders so neither window
// flashes the default palette on start-up.
initTheme();
watchUnhandledErrors();

// The same bundle backs both windows: the Tauri overlay window opens with
// `?view=overlay` and renders the HUD, everything else renders the dashboard.
const view = detectAppView();

ReactDOM.createRoot(document.getElementById('root')!).render(
  <React.StrictMode>
    <Suspense fallback={null}>
      {view === 'overlay' ? (
        <ErrorBoundary fallbackTitle="Overlay encountered an error">
          <OverlayPage />
        </ErrorBoundary>
      ) : (
        <ErrorBoundary>
          <App />
        </ErrorBoundary>
      )}
    </Suspense>
  </React.StrictMode>,
);
