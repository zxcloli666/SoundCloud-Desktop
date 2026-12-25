# Upload list

Base: `s3://<bucket>/lyrics-models/<id>/<version>/<path>`, public at `https://storage.scnative.dev/lyrics-models/<id>/<version>/<path>` (constant `DEFAULT_STORAGE_BASE` in `src/manifest.rs`). Files are uploaded unpacked, one object per file, exact bytes, no compression.

Cache: objects are immutable per version path; long `Cache-Control` is fine. HTTP Range requests must work (`206 Partial Content` with `Content-Range`) for resume support.

Retired: a model id dropped from `manifest.json` goes into its `retired` list so the app deletes old folders from disk on the next start. Old objects remain in storage for older app versions.

## omniasr-ctc-300m-v2-int8 (version 1, aux, any, Apache-2.0)

Total 365932083 bytes.

Source archive: `https://github.com/k2-fsa/sherpa-onnx/releases/download/asr-models/sherpa-onnx-omnilingual-asr-1600-languages-300M-ctc-v2-int8-2026-02-05.tar.bz2` (292313120 bytes, sha256 `951b32409aade32bd525310bb39e9666773ba3fc611a39e817f620936d76c631`), Meta Omnilingual ASR CTC 300M v2 INT8 exported by sherpa-onnx under Apache-2.0. Upload `model.int8.onnx` and `tokens.txt` unchanged.

| target path | size | sha256 |
|---|---|---|
| lyrics-models/omniasr-ctc-300m-v2-int8/1/model.int8.onnx | 365841453 | e3042b2f3b3ef0af2211bf99d2b4bf94a21f5ac0e9898827e7dd6d003a860e91 |
| lyrics-models/omniasr-ctc-300m-v2-int8/1/tokens.txt | 90630 | 7d99997ef207ff14c2cfe825f2aa037528ea250113cc3c6392bfe49326884ba6 |
