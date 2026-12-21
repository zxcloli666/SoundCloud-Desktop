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
      {modals.delete_msg && <DeleteMsgDialog view={modals.delete_msg} />}
      {modals.forward && <ForwardDialog view={modals.forward} />}
      {modals.link_confirm && <LinkConfirmDialog view={modals.link_confirm} />}
      {modals.sanction && <SanctionDialog view={modals.sanction} />}
      {modals.add_members && <AddMembersDialog view={modals.add_members} />}
    </>
  );
});
