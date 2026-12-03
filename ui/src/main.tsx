import './ui/tokens.css';
import './styles.css';
import { createRoot } from 'react-dom/client';
import { App } from './App';
import { connect, login, setupUiDiag } from './core';
import { ErrorBoundary } from './ErrorBoundary';

const root = createRoot(document.getElementById('root')!);

login().then(
  () => {
    setupUiDiag();
    connect();
    root.render(
      <ErrorBoundary>
        <App />
      </ErrorBoundary>,
    );
  },
  (error: Error) => {
    root.render(<p className="failure">{error.message}</p>);
  },
);
