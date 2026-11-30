import { createRoot } from 'react-dom/client';
import { App } from './App';
import { connect, login } from './core';
import './styles.css';

const root = createRoot(document.getElementById('root')!);

login().then(
  () => {
    connect();
    root.render(<App />);
  },
  (error: Error) => {
    root.render(<p className="failure">{error.message}</p>);
  },
);
