import { createRoot } from 'react-dom/client';
import { connect, hydrateBoot, login, setupUiDiag } from '../core';
import type { Settings } from '../core/gen/rpc';
import * as store from '../core/store';
import { ErrorBoundary } from '../ErrorBoundary';
import { ensureLocale } from '../i18n';
import { TrayMenuApp } from './TrayMenuApp';
import './tray-menu.css';

const root = createRoot(document.getElementById('tray-menu-root')!);

async function boot() {
  const booted = hydrateBoot();
  if (!booted) {
    await login();
  }
  const lang = (store.get('settings.core') as Settings | undefined)?.language ?? 'en';
  await ensureLocale(lang);
  setupUiDiag();
  connect();
  root.render(
    <ErrorBoundary>
      <TrayMenuApp />
    </ErrorBoundary>,
  );
}

boot().catch((error: Error) => {
  root.render(<p>{error.message}</p>);
});
