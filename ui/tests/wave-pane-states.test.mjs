import assert from 'node:assert/strict';
import test from 'node:test';
import { createUiVite } from './harness.mjs';

test('StationList shows empty state with refresh action instead of infinite skeleton when loaded empty', async (t) => {
  const calls = [];
  const vite = await createUiVite([
    {
      name: 'station-list-fixture',
      enforce: 'pre',
      resolveId(id, parent) {
        if (parent?.endsWith('/home/StationList.tsx') && id.startsWith('.') && !id.endsWith('.css'))
          return '\0station-list-mocks';
      },
      load(id) {
        if (id !== '\0station-list-mocks') return;
        return `
        export const state = { wave: null, calls: [] };
        export const rpc = async (...args) => { state.calls.push(args); };
        export const useSlice = (_, pick) => pick(state.wave);
        export const useMobileUi = () => false;
        export const useT = () => (k) => k;
        export const StationTrackRow = 'li';
      `;
      },
    },
  ]);
  t.after(() => vite.close());
  const { StationList } = await vite.ssrLoadModule('/src/home/StationList.tsx');
  const { state } = await vite.ssrLoadModule('\0station-list-mocks');
  state.calls = calls;

  state.wave = { active: 'wave', rows: [], trouble: null, loading: true, fetching: true };
  const loadingTree = StationList.type({});
  assert.equal(loadingTree.props['aria-busy'], 'true');

  state.wave = { active: 'same_vibe', rows: [], trouble: null, loading: false, fetching: false };
  const emptyTree = StationList.type({});
  assert.equal(emptyTree.props['data-ui'], 'wave-empty');
  assert.equal(emptyTree.props['aria-busy'], undefined);
  const refreshBtn = emptyTree.props.children[1];
  assert.equal(refreshBtn.props.children, 'homeRefresh');
  refreshBtn.props.onClick();
  assert.deepEqual(calls, [['ui.home_refresh_station', { station: 'same_vibe' }]]);
});
