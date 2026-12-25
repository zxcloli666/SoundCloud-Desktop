use sc_app::{App, Builder};
use sc_rpc::RpcError;

use crate::LyricsAlignHandle;
use crate::types::{
    LyricsAlignCancelArgs, LyricsAlignModelDownloadArgs, LyricsAlignObserveArgs, LyricsAlignUrnArgs,
};

type Done = Result<(), RpcError>;

pub(crate) fn register_methods(app: &mut Builder) {
    app.method(
        "lyrics_align.model_download",
        |app: App, args: LyricsAlignModelDownloadArgs| async move {
            app.state::<LyricsAlignHandle>()
                .model_download(args.auto_start_urn)
                .map_err(RpcError::internal)
        },
    )
    .method("lyrics_align.model_cancel", |app: App, _: ()| async move {
        app.state::<LyricsAlignHandle>().model_cancel();
        Done::Ok(())
    })
    .method("lyrics_align.model_delete", |app: App, _: ()| async move {
        let handle = app.state::<LyricsAlignHandle>().clone();
        tokio::task::spawn_blocking(move || handle.model_delete())
            .await
            .map_err(|e| RpcError::internal(e.to_string()))?
            .map_err(RpcError::internal)
    })
    .method(
        "lyrics_align.start",
        |app: App, args: LyricsAlignUrnArgs| async move {
            app.state::<LyricsAlignHandle>().start(args.urn);
            Done::Ok(())
        },
    )
    .method(
        "lyrics_align.cancel",
        |app: App, args: LyricsAlignCancelArgs| async move {
            app.state::<LyricsAlignHandle>().cancel(args.urn);
            Done::Ok(())
        },
    )
    .method(
        "lyrics_align.observe",
        |app: App, args: LyricsAlignObserveArgs| async move {
            app.state::<LyricsAlignHandle>().observe(args.urn);
            Done::Ok(())
        },
    );
}
