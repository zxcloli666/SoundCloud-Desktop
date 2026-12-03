import { createRoot } from 'react-dom/client';
import { connect, login, setupUiDiag } from '../core';
import { ErrorBoundary } from '../ErrorBoundary';
import { TrayMenuApp } from './TrayMenuApp';
import './tray-menu.css';

const root = createRoot(document.getElementById('tray-menu-root')!);

login().then(
  () => {
    setupUiDiag();
    connect();
    root.render(
      <ErrorBoundary>
        <TrayMenuApp />
      </ErrorBoundary>,
    );
  },
  (error: Error) => {
    root.render(<p>{error.message}</p>);
  },
);
