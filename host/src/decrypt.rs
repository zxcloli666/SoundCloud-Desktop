use sc_cache::Decryptor;

pub struct Decrypt;

impl Decryptor for Decrypt {
    fn decrypt_segment(&self, segment: &[u8], key: &[u8; 16]) -> Result<Vec<u8>, String> {
        decrypt_client::decrypt_segment(segment, key).map_err(|error| error.to_string())
    }
}
