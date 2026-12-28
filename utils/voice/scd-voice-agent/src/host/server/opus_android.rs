use voice_engine::Clip;

pub fn clip(_bytes: &[u8]) -> Result<Clip, String> {
    Err("audio clip decoding is not available on Android yet".into())
}
