import { memo } from 'react';
import { useSlice } from '../../core';
import {
  AddMembersDialog,
  DeleteMsgDialog,
  ForwardDialog,
  LinkConfirmDialog,
  SanctionDialog,
} from './ThreadDialogs';

export const ThreadModalsHost = memo(function ThreadModalsHost() {
  const modals = useSlice('ui.chat_thread_modals', (m) => m);
  if (!modals) return null;

  return (
    <>
      {modals.deleteMsg && <DeleteMsgDialog view={modals.deleteMsg} />}
      {modals.forward && <ForwardDialog view={modals.forward} />}
      {modals.linkConfirm && <LinkConfirmDialog view={modals.linkConfirm} />}
      {modals.sanction && <SanctionDialog view={modals.sanction} />}
      {modals.addMembers && <AddMembersDialog view={modals.addMembers} />}
    </>
  );
});
