import { createRoot } from 'react-dom/client';
import { connect, login, setupUiDiag } from '../core';
import { ErrorBoundary } from '../ErrorBoundary';
import { TrayApp } from './TrayApp';
import './tray.css';

const root = createRoot(document.getElementById('tray-root')!);

login().then(
  () => {
    setupUiDiag();
    connect();
    root.render(
      <ErrorBoundary>
        <TrayApp />
      </ErrorBoundary>,
    );
  },
  (error: Error) => {
    root.render(<p>{error.message}</p>);
  },
);
