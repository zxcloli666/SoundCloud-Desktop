import type { AppPort } from '../ports';
import type { ChatTool } from '../types';
import { fail, ok } from './intent.ts';

function goPlusQuality(app: AppPort): ChatTool {
  return {
    name: 'go_plus_quality',
    description:
      "Read or change whether the user's own Go+ subscription, linked in Settings as SoundCloud extended access, upgrades tracks to UQ in the background. It is on by default once linked. Without on it only reads the state; on=true or on=false turns it on or off. not_linked, relink_needed and no_go_plus mean there is no such switch: extended access is not linked, must be linked again, or the account has no Go+.",
    args: { type: 'object', properties: { on: { type: 'boolean' } }, required: [] },
    returns: true,
    run: async (args) => {
      const on = typeof args.on === 'boolean' ? args.on : null;
      const done = await app.goPlusUq(on);
      return done.state === 'ok' ? { result: ok({ on: done.on }) } : fail(done.state);
    },
  };
}

export function accountTools(app: AppPort): ChatTool[] {
  return [goPlusQuality(app)];
}
