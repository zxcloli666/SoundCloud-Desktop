import { Component, type ErrorInfo, type ReactNode } from 'react';
import { logDiag, reportUiError } from './core';

interface Props {
  children: ReactNode;
}

interface State {
  error: Error | null;
}

export class ErrorBoundary extends Component<Props, State> {
  state: State = { error: null };

  static getDerivedStateFromError(error: Error): State {
    return { error };
  }

  componentDidCatch(error: Error, info: ErrorInfo) {
    logDiag('error', `[ErrorBoundary] ${error.message}`);
    reportUiError('render', error, { componentStack: info.componentStack });
  }

  render() {
    if (this.state.error) {
      return (
        <div className="failure">
          <p>{this.state.error.message}</p>
          <button type="button" onClick={this.reset}>
            Retry
          </button>
        </div>
      );
    }
    return this.props.children;
  }

  private reset = () => this.setState({ error: null });
}
