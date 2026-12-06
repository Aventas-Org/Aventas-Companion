import { Component, type ErrorInfo, type ReactNode } from 'react';
import { reportUiError } from '../platform/crashReports';

interface ErrorBoundaryProps {
  children: ReactNode;
  fallbackTitle?: string;
  onReset?: () => void;
}

interface ErrorBoundaryState {
  hasError: boolean;
}

export class ErrorBoundary extends Component<ErrorBoundaryProps, ErrorBoundaryState> {
  state: ErrorBoundaryState = { hasError: false };

  static getDerivedStateFromError(): ErrorBoundaryState {
    return { hasError: true };
  }

  componentDidCatch(error: Error, info: ErrorInfo) {
    console.error('[ErrorBoundary]', error, info.componentStack);
    reportUiError(error, info.componentStack ?? undefined);
  }

  private handleReset = () => {
    this.setState({ hasError: false });
    this.props.onReset?.();
  };

  private handleReload = () => {
    window.location.reload();
  };

  render() {
    if (!this.state.hasError) {
      return this.props.children;
    }

    return (
      <div
        role="alert"
        className="flex min-h-screen w-full items-center justify-center bg-app p-6 text-ink"
      >
        <section className="a-panel av-notch w-full max-w-[460px] p-7 shadow-2xl">
          <p className="av-eyebrow text-loss">View recovery</p>
          <h1 className="mt-3 font-display text-[24px] font-semibold leading-tight text-ink">
            {this.props.fallbackTitle ?? 'Something went wrong'}
          </h1>
          <p className="mt-2.5 text-[13px] leading-6 text-ink-muted">
            This view encountered an unexpected rendering error. Your local settings and session
            data remain intact. A report was saved on this PC (Settings → Advanced).
          </p>
          <div className="mt-6 flex flex-wrap items-center gap-3">
            <button
              type="button"
              onClick={this.handleReset}
              className="a-button a-button-primary"
            >
              Reset
            </button>
            <button
              type="button"
              onClick={this.handleReload}
              className="a-button"
            >
              Reload view
            </button>
          </div>
        </section>
      </div>
    );
  }
}
