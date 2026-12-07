mod actions;
mod boot;
mod chat;
mod chat_follow;
mod configs;
mod decrypt;
mod dev;
mod device;
mod diag;
mod drops;
mod error;
mod host;
mod hotkeys;
mod import;
mod integrations;
mod lyrics;
mod modules;
mod network;
mod news;
mod outputs;
mod palette;
mod pay;
mod pins;
mod playback;
mod prefs;
mod raise;
mod rooms;
mod setup;
mod shell;
mod tray;
mod tray_state;
mod ui_activity;
mod ui_album;
mod ui_artist;
mod ui_chat;
mod ui_chat_thread;
mod ui_collection;
mod ui_discover;
mod ui_gate;
mod ui_home;
mod ui_hover;
mod ui_import;
mod ui_library;
mod ui_lyrics;
mod ui_menu;
mod ui_moments;
mod ui_netcheck;
mod ui_offline;
mod ui_perf;
mod ui_picker;
mod ui_player;
mod ui_playlist;
mod ui_queue;
mod ui_recap;
mod ui_register;
mod ui_scene;
mod ui_scroll;
mod ui_search;
mod ui_selection;
mod ui_settings;
mod ui_shell;
mod ui_shell_types;
mod ui_star;
mod ui_toasts;
mod ui_toasts_library;
pub use ui_toasts::{ToastSpec, toast_from_event};
mod ui_together;
mod ui_track;
mod ui_user;
mod ui_voice;
mod updates;
mod voice;

pub use chat::ChatSetup;
pub use error::StartError;
pub use host::Host;
pub use pay::PaySetup;
pub use setup::{DiagSetup, Setup};
pub use tray::{OPEN_PLAYLIST_PICKER_EVENT, OpenPlaylistPickerArgs};
pub use ui_activity::{
    ActivityItem, ActivityKind, ActivityStatus, ActivityTone, ActivityView, UI_ACTIVITY_KEY,
    build_activity, should_publish as should_publish_activity,
};
pub use ui_album::{
    AlbumArtistItem, AlbumCastGroup, AlbumCastView, AlbumExportArgs, AlbumHeroView, AlbumHoverArgs,
    AlbumMountArgs, AlbumPlayAllArgs, AlbumPlayTrackArgs, AlbumTracksView, UI_ALBUM_CAST_KEY,
    UI_ALBUM_HERO_KEY, UI_ALBUM_LIKE_KEY, UI_ALBUM_PLAY_KEY, UI_ALBUM_SAVE_KEY,
    UI_ALBUM_TRACKS_KEY,
};
pub use ui_artist::{
    ArtistAlbumCardItem, ArtistAlbumsView, ArtistCoversView, ArtistHeroView, ArtistHoverArgs,
    ArtistMountArgs, ArtistPlayTrackArgs, ArtistPlayView, ArtistPlayWaveItemArgs,
    ArtistRelatedItem, ArtistRelatedView, ArtistRetryArgs, ArtistRetryScope, ArtistScAccountItem,
    ArtistSocialItem, ArtistSortArgs, ArtistTabArgs, ArtistTabId, ArtistTabItem, ArtistTabsView,
    ArtistTracksView, ArtistTracksViewMode, ArtistViewArgs, ArtistWaveView, ArtistYearAlbumsGroup,
    ArtistYearTracksGroup, UI_ARTIST_ALBUMS_KEY, UI_ARTIST_COVERS_KEY, UI_ARTIST_HERO_KEY,
    UI_ARTIST_PLAY_KEY, UI_ARTIST_RELATED_KEY, UI_ARTIST_TABS_KEY, UI_ARTIST_TRACKS_KEY,
    UI_ARTIST_WAVE_KEY,
};
pub use ui_chat::{
    ChatAlertActArg, ChatAlertActionKind, ChatAlertOutcome, ChatBadgeUiView, ChatConfirmerView,
    ChatCountdownView, ChatDeleteConfirmArg, ChatDeleteTargetView, ChatDesktopOs, ChatDeviceActArg,
    ChatDeviceActionKind, ChatDeviceAlertView, ChatDeviceErrorCode, ChatDeviceHint,
    ChatDeviceRowView, ChatDevicesUiView, ChatDirectArg, ChatDockUiView, ChatErrorCode,
    ChatHistoryBannerView, ChatKeychainUiView, ChatListUiView, ChatModalsUiView, ChatMountArg,
    ChatMuteHoursArg, ChatNewChatUiView, ChatNewCreateArg, ChatNewToggleArg, ChatNewsActArg,
    ChatPeopleQueryArg, ChatPeopleUiView, ChatQuickReplyArg, ChatRelativeTime, ChatReloginUiView,
    ChatReportOpenArg, ChatReportPhase, ChatReportSubmitArg, ChatReportTargetView,
    ChatRequestActArg, ChatRequestAction, ChatRowTimeKind, ChatRowTimeView, ChatShellUiView,
    ChatSoonTimeView, ChatSpanPart, ChatSpanUnit, ChatToastsUiView, UI_CHAT_BADGE_KEY,
    UI_CHAT_DEVICES_KEY, UI_CHAT_DOCK_KEY, UI_CHAT_LIST_KEY, UI_CHAT_MODALS_KEY,
    UI_CHAT_OPEN_EVENT, UI_CHAT_PEOPLE_KEY, UI_CHAT_RELOGIN_KEY, UI_CHAT_SHELL_KEY,
    UI_CHAT_TIME_FAMILY, UI_CHAT_TOASTS_KEY,
};
pub use ui_chat_thread::{
    ChatAddMembersMode, ChatAddMembersOpenArg, ChatAddMembersToggleArg, ChatAddMembersView,
    ChatConvIdArg, ChatDeleteMsgView, ChatEmbedCodeArg, ChatEmbedPlayPlaylistArg,
    ChatEmbedPlayTrackArg, ChatEmbedQueueTrackArg, ChatEmbedUrnArg, ChatEmbedWatchRoomArg,
    ChatForwardView, ChatInfoOpenArg, ChatInfoTab, ChatInfoTabArg, ChatInfoView,
    ChatInviteCopyDoneArg, ChatInviteJoinLinkArg, ChatInviteRevokeUiArg, ChatLinkConfirmView,
    ChatLinkOpenArg, ChatMemberRemoveUiArg, ChatMemberRoleUiArg, ChatMsgDeleteConfirmArg,
    ChatMsgPinUiArg, ChatMsgReactUiArg, ChatMsgTargetArg, ChatPublicLogLiftArg,
    ChatPublicLogRowView, ChatPublicLogView, ChatPublicQuickModArg, ChatQueryArg,
    ChatRoomPreviewView, ChatSanctionKind, ChatSanctionOpenArg, ChatSanctionSubmitArg,
    ChatSanctionView, ChatShareOpenEmbedArg, ChatShareOpenUrnArg, ChatShareSendArg,
    ChatShareTargetView, ChatShareUiView, ChatThreadClockView, ChatThreadModalsView,
    ChatThreadTtlArg, UI_CHAT_PUBLIC_LOG_KEY, UI_CHAT_ROOM_PREVIEW_FAMILY, UI_CHAT_SHARE_KEY,
    UI_CHAT_THREAD_CLOCK_KEY, UI_CHAT_THREAD_MODALS_KEY,
};
pub use ui_collection::{
    CollectionExportFormatArgs, CollectionLikeView, CollectionPlayView, CollectionSaveView,
    CollectionTrackItem,
};
pub use ui_discover::{
    DiscoverAlbumCard, DiscoverAlbumKindArgs, DiscoverAlbumKindFilter, DiscoverAlbumSortArgs,
    DiscoverArtistCard, DiscoverArtistSortArgs, DiscoverArtistTagArgs, DiscoverAtlasBoxArgs,
    DiscoverAtlasNode, DiscoverAtlasView, DiscoverCatalogView, DiscoverEnergyBand,
    DiscoverFeaturedItem, DiscoverFeaturedView, DiscoverGenreArgs, DiscoverIdArgs,
    DiscoverMountArgs, DiscoverPlayStationItemArgs, DiscoverPlayTerritoryArgs, DiscoverQueryArgs,
    DiscoverRetryArgs, DiscoverRetryScope, DiscoverSpotlightItem, DiscoverStationTab,
    DiscoverStationTabArgs, DiscoverStationTrack, DiscoverStationsView, DiscoverTab,
    DiscoverTabArgs, DiscoverTerritoryTrack, DiscoverTerritoryView, DiscoverYearBucket,
    UI_DISCOVER_ATLAS_KEY, UI_DISCOVER_CATALOG_KEY, UI_DISCOVER_FEATURED_KEY,
    UI_DISCOVER_STATIONS_KEY, UI_DISCOVER_TERRITORY_KEY,
};
pub use ui_home::{
    HomeArchiveShelf, HomeArchiveView, HomeBlock, HomeBlockEntry, HomeLayoutView, HomeMomentsView,
    HomeMountArgs, HomePlayShelfArgs, HomePlayStationRowArgs, HomeReleasesView, HomeShelfArgs,
    HomeShelfItem, HomeShelfItemKind, HomeShelfKind, HomeShelfView, HomeStationEntry,
    HomeToggleBlockArgs, HomeToggleStationArgs, HomeUpNextItem, HomeUpNextView, HomeWaveRow,
    HomeWaveView, UI_HOME_ARCHIVE_KEY, UI_HOME_LAYOUT_KEY, UI_HOME_MOMENTS_KEY,
    UI_HOME_RELEASES_KEY, UI_HOME_SHELF_KEY, UI_HOME_UP_NEXT_KEY, UI_HOME_WAVE_KEY,
};
pub use ui_hover::HoverTrackArgs;
pub use ui_import::{
    ImportPasteArgs, ImportPlaylistOption, ImportPlaylistsView, UI_IMPORT_PLAYLISTS_KEY,
    UI_UPLOAD_DIALOG_KEY, UploadDialogView, UploadOpenArgs,
};
pub use ui_library::{
    LibraryCollectionView, LibraryFilterArgs, LibraryFreshView, LibraryGenreArgs,
    LibraryHistoryItem, LibraryHubBlock, LibraryHubBlockEntry, LibraryHubView, LibraryLayoutView,
    LibraryLocalItem, LibraryMountArgs, LibraryMountMode, LibraryNoticeKind, LibraryOrderSection,
    LibraryPlayAllArgs, LibraryPlayAllSource, LibraryPlayPlaylistArgs, LibraryPlaySource,
    LibraryPlayTrackArgs, LibraryPlaylistItem, LibraryRefreshArgs, LibraryRefreshScope,
    LibraryReorderArgs, LibraryResetOrderArgs, LibrarySection, LibrarySectionArgs,
    LibrarySoundprint, LibraryStatsPeriodArgs, LibraryStatsTeaser, LibrarySyncNotice,
    LibraryToggleBlockArgs, LibraryTrackItem, LibraryUserItem, LibraryWaitRail,
    UI_LIBRARY_COLLECTION_KEY, UI_LIBRARY_HUB_KEY, UI_LIBRARY_LAYOUT_KEY,
};
pub use ui_lyrics::{
    LYRICS_SPLIT_DEFAULT, LYRICS_SPLIT_MAX, LYRICS_SPLIT_MIN, LyricsEditorApplyArgs,
    LyricsEditorBusy, LyricsEditorFailure, LyricsEditorOpenArgs, LyricsEditorPasteArgs,
    LyricsEditorResetArgs, LyricsEditorTab, LyricsEditorTabArgs, LyricsEditorView,
    LyricsPanelOpenArgs, LyricsPanelRightArgs, LyricsPanelSplitArgs, LyricsPanelTab,
    LyricsPanelTabArgs, LyricsPanelView, UI_LYRICS_EDITOR_KEY, UI_LYRICS_PANEL_KEY,
};
pub use ui_menu::{
    ContextMenuGroup, ContextMenuHeader, ContextMenuItem, ContextMenuView, MenuCopyDoneArgs,
    MenuCopyKind, MenuIcon, MenuRunOutcome, OpenPlaylistMenuArgs, OpenTrackMenuArgs, RunMenuArgs,
    TrackMenuSurface, UI_CONTEXT_MENU_KEY,
};
pub use ui_moments::{
    MomentCardView, MomentPeekView, MomentRailDot, MomentRailState, MomentsMountArgs,
    MomentsSeekArgs, MomentsStatus, MomentsStepArgs, MomentsUrnArgs, MomentsView, UI_MOMENTS_KEY,
};
pub use ui_netcheck::{
    NetCheckChip, NetCheckChipKind, NetCheckChipTone, NetCheckManual, NetCheckRow, NetCheckUi,
    UI_NETCHECK_KEY, build_view as ui_netcheck_build_view,
};
pub use ui_offline::{
    OFFLINE_TRACK_FAMILY, OfflineClearArgs, OfflineCollectionItem, OfflineCollectionsView,
    OfflineFilterArgs, OfflineFilterMode, OfflineForgeView, OfflineHeadView, OfflineLimitArgs,
    OfflineMountArgs, OfflinePlayArgs, OfflineQueryArgs, OfflineReorderArgs, OfflineScopeArgs,
    OfflineSection, OfflineSectionArgs, OfflineSortArgs, OfflineSortMode, OfflineStorageView,
    OfflineToolbarView, OfflineTrackItem, OfflineTrackListView, OfflineUrnArgs,
    UI_OFFLINE_COLLECTIONS_KEY, UI_OFFLINE_FORGE_KEY, UI_OFFLINE_HEAD_KEY, UI_OFFLINE_LIST_KEY,
    UI_OFFLINE_STORAGE_KEY, UI_OFFLINE_TOOLBAR_KEY,
};
pub use ui_perf::{PerfView, UI_PERF_KEY, compute_perf, perf_from};
pub use ui_picker::{
    PickerCreateArgs, PickerPlaceArgs, PickerPlaylistItem, PickerQueryArgs, PickerToggleArgs,
    PlaylistPickerView, UI_PLAYLIST_PICKER_KEY,
};
pub use ui_player::{
    PlayerReactionsView, PlayerTrackView, UI_PLAYER_REACTIONS_KEY, UI_PLAYER_TRACK_KEY,
};
pub use ui_playlist::{
    PlaylistArrangeArgs, PlaylistCuratorView, PlaylistDropDupesArgs, PlaylistDuplicateGroup,
    PlaylistDuplicateItem, PlaylistEditArgs, PlaylistExportArgs, PlaylistHeroView,
    PlaylistHoverArgs, PlaylistLedgerView, PlaylistMoreView, PlaylistMountArgs, PlaylistMoveArgs,
    PlaylistNoticeKind, PlaylistNoticeView, PlaylistPlayAllArgs, PlaylistPlayTrackArgs,
    PlaylistQueryArgs, PlaylistRemoveArgs, PlaylistRetryArgs, PlaylistRetryScope,
    PlaylistRibbonView, PlaylistSharingArgs, PlaylistSortArgs, PlaylistTracksView, PlaylistUrnArgs,
    RibbonBar, UI_PLAYLIST_CURATOR_KEY, UI_PLAYLIST_HERO_KEY, UI_PLAYLIST_LEDGER_KEY,
    UI_PLAYLIST_LIKE_KEY, UI_PLAYLIST_MORE_KEY, UI_PLAYLIST_PLAY_KEY, UI_PLAYLIST_RIBBON_KEY,
    UI_PLAYLIST_SAVE_KEY, UI_PLAYLIST_TRACKS_KEY,
};
pub use ui_queue::{
    QueueGroup, QueueHeadView, QueueListItem, QueueListView, QueuePlayedArgs, QueueRowTone,
    UI_QUEUE_HEAD_KEY, UI_QUEUE_LIST_KEY,
};
pub use ui_recap::{
    RecapGotoArgs, RecapHeldArgs, RecapMountArgs, RecapShareArgs, RecapStepArgs, RecapView,
    UI_RECAP_KEY,
};
pub use ui_scene::{
    AmbientSceneView, DeckSceneMotion, DeckSceneView, GlowSceneView, MomentsSceneView,
    UI_SCENE_AMBIENT_KEY, UI_SCENE_DECK_KEY, UI_SCENE_GLOW_KEY, UI_SCENE_MOMENTS_KEY,
};
pub use ui_scroll::{UI_SCROLL_KEY, UiScroll, UiScrollArgs};
pub use ui_search::{
    SearchCollectionItem, SearchCollectionKind, SearchCollectionsView, SearchEntityChip,
    SearchEntityKind, SearchGenreArgs, SearchGenreChip, SearchHeaderView, SearchHoverArgs,
    SearchKindArgs, SearchLinkStatus, SearchLinkView, SearchLyricsView, SearchMomentItem,
    SearchMomentsStatus, SearchMomentsStepArgs, SearchMomentsView, SearchMoreArgs, SearchMoreScope,
    SearchMountArgs, SearchPlayArtistArgs, SearchPlayCollectionArgs, SearchPlaySource,
    SearchPlayTrackArgs, SearchQueryArgs, SearchResultKind, SearchRetryArgs, SearchRetryScope,
    SearchStateView, SearchStripsView, SearchTrackItem, SearchTracksView, SearchUrnArgs,
    UI_SEARCH_COLLECTIONS_KEY, UI_SEARCH_HEADER_KEY, UI_SEARCH_LYRICS_KEY, UI_SEARCH_MOMENTS_KEY,
    UI_SEARCH_STATE_KEY, UI_SEARCH_STRIPS_KEY, UI_SEARCH_TRACKS_KEY,
};
pub use ui_selection::{
    SelectionBarView, SelectionClickArgs, SelectionListView, SelectionMode, UI_SELECTION_FAMILY,
    UI_SELECTION_KEY,
};
pub use ui_settings::{
    CacheClearKind, HotkeyProblemView, ScrobbleTokenError, ScrobbleUiAction, SettingsActionsView,
    SettingsAutostartArgs, SettingsAutostartMinArgs, SettingsClearCacheArgs, SettingsLbConnectArgs,
    SettingsMountArgs, SettingsOutputArgs, SettingsRecordHotkeyArgs, SettingsScrobbleActionArgs,
    SettingsSearchArgs, SettingsSearchHit, SettingsSearchKind, SettingsSearchView,
    SettingsSetHotkeyArgs, SettingsStorageView, SoundSection, UI_SETTINGS_ACTIONS_KEY,
    UI_SETTINGS_SEARCH_KEY, UI_SETTINGS_STORAGE_KEY, catalog as settings_catalog,
    phrases_for as settings_phrases_for,
};
pub use ui_shell::{
    ShellOpenArgs, ShellState, ShellToast, SoundSectionArgs, ToastCounts, ToastIdArgs, ToastTone,
    UI_SHELL_KEY, UI_TOASTS_KEY,
};
pub use ui_star::{StarMountArgs, StarUserBrief, StarUsersView, UI_STAR_USERS_KEY};
pub use ui_together::{
    TogetherBackdropKind, TogetherBackdropLock, TogetherBackdropOpenArgs, TogetherBackdropView,
    TogetherJoinInputArgs, TogetherLiveView, TogetherMemberItem, TogetherMembersView,
    TogetherOpenArgs, TogetherOpenFilterArgs, TogetherOpenRoomItem, TogetherOpenView,
    TogetherShellView, TogetherSyncView, TogetherTrackView, TogetherView, TogetherViewArgs,
    UI_TOGETHER_BACKDROP_KEY, UI_TOGETHER_LIVE_KEY, UI_TOGETHER_MEMBERS_KEY, UI_TOGETHER_OPEN_KEY,
    UI_TOGETHER_SHELL_KEY, UI_TOGETHER_SYNC_KEY, UI_TOGETHER_TRACK_KEY,
};
pub use ui_track::{
    MomentEmojiCount, MomentMarkView, TrackCommentItem, TrackCommentUrnArgs, TrackCommentsView,
    TrackCreditItem, TrackCreditKind, TrackEditArgs, TrackFavoriterItem, TrackHeroView,
    TrackHoverArgs, TrackLikeCommentArgs, TrackLikeView, TrackLinerView, TrackLinkItem,
    TrackLyricsOpenArgs, TrackLyricsTab, TrackLyricsView, TrackMountArgs, TrackNeighborCardItem,
    TrackPlaySimilarArgs, TrackPlayView, TrackPostCommentArgs, TrackPrimaryArtist,
    TrackReactMomentArgs, TrackRelatedItem, TrackRetryArgs, TrackRetryScope, TrackSeekArgs,
    TrackSharingArgs, TrackSimilarCardItem, TrackSimilarClusterView, TrackSimilarView,
    TrackSleeveView, TrackUploaderView, TrackUrnArg, TrackWaveformView, UI_TRACK_COMMENTS_KEY,
    UI_TRACK_HERO_KEY, UI_TRACK_LIKE_KEY, UI_TRACK_LINER_KEY, UI_TRACK_LYRICS_KEY,
    UI_TRACK_PLAY_KEY, UI_TRACK_SIMILAR_KEY, UI_TRACK_SLEEVE_KEY, UI_TRACK_WAVEFORM_KEY,
    WaveVoiceDotView,
};
pub use ui_user::{
    UI_USER_CONNECTIONS_KEY, UI_USER_FOLLOW_KEY, UI_USER_HERO_KEY, UI_USER_MY_MUSIC_KEY,
    UI_USER_PLAY_KEY, UI_USER_PLAYLISTS_KEY, UI_USER_TABS_KEY, UI_USER_TRACKS_KEY, UserAuraArgs,
    UserConnectionsMode, UserConnectionsView, UserErrorKind, UserFollowView, UserGenreArgs,
    UserHeroView, UserHoverArgs, UserMountArgs, UserMyMusicView, UserPlayPlaylistArgs,
    UserPlayTrackArgs, UserPlaylistsView, UserQueryArgs, UserRetryArgs, UserRetryScope,
    UserTabArgs, UserTabId, UserTabItem, UserTabsView, UserTracksView, UserWebProfileItem,
};
pub use ui_voice::{
    UI_ROUTE_KEY, UI_VOICE_ACTIVATION_KEY, UI_VOICE_CREDITS_KEY, UI_VOICE_HEARD_KEY,
    UI_VOICE_HERO_KEY, UI_VOICE_HISTORY_KEY, UI_VOICE_ISLAND_KEY, UI_VOICE_MEMORY_KEY,
    UI_VOICE_MIC_KEY, UI_VOICE_MICS_KEY, UI_VOICE_MODELS_SUMMARY_KEY, UI_VOICE_REPLY_KEY,
    UI_VOICE_VOICES_KEY, UI_VOICE_YOU_KEY, UiRoute, UiRouteArgs, UiSettingsSectionArgs,
    VoiceActivationSettingsUiView, VoiceCreditGroupUi, VoiceCreditsSettingsUiView,
    VoiceDownloadSummary, VoiceErrorFix, VoiceFixArgs, VoiceFixOutcome, VoiceHeadsetEnabledArgs,
    VoiceHeadsetGestureArgs, VoiceHeadsetPhase, VoiceHeroState, VoiceHeroUiView,
    VoiceHistoryReplyUi, VoiceHistoryRowUi, VoiceHistorySettingsUiView, VoiceHotkeyProblemView,
    VoiceIslandUiView, VoiceMemorySettingsUiView, VoiceMicItemUi, VoiceMicUiView,
    VoiceMicsSettingsUiView, VoiceModelsSummaryUiView, VoiceOrbMode, VoiceOutputItemUi,
    VoiceRecordHotkeyArgs, VoiceReplyUiView, VoiceRescanArgs, VoiceSearchArgs, VoiceSpeakModeArgs,
    VoiceTileUi, VoiceTimeoutOptionUi, VoiceToggleMicDeviceArgs, VoiceTogglePreviewArgs,
    VoiceToolMarkView, VoiceToolName, VoiceVoicesSettingsUiView, VoiceWakeHourUi,
    VoiceYouSettingsUiView,
};
