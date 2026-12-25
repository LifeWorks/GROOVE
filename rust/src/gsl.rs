//! Binary compatibility with the LP64 little-endian GSL MT19937 state
//! written by the serial reference. No dependency on GSL at runtime.
use crate::{
    math::{Rng, WORDS},
    Result,
};
use std::{
    fs,
    io::{self, Read},
    path::Path,
};

const INDEX: usize = WORDS * 8;
const SIZE: usize = INDEX + 8;

impl Rng {
    pub(crate) fn read_gsl(path: &Path) -> Result<Self> {
        let mut bytes = Vec::with_capacity(SIZE + 1);
        fs::File::open(path)
            .and_then(|file| file.take((SIZE + 1) as u64).read_to_end(&mut bytes))
            .map_err(|e| format!("{}: {e}", path.display()))?;
        Self::decode_gsl(&bytes).map_err(|e| format!("{}: {e}", path.display()))
    }
    pub(crate) fn decode_gsl(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != SIZE {
            return Err(format!(
                "expected {SIZE} bytes for a little-endian LP64 GSL MT19937 state"
            ));
        }
        let mut words = [0; WORDS];
        for (word, raw) in words.iter_mut().zip(bytes[..INDEX].as_chunks::<8>().0) {
            *word = u64::from_le_bytes(*raw)
                .try_into()
                .map_err(|_| "GSL MT19937 word exceeds 32 bits")?;
        }
        // The final four bytes are ABI padding. They are never interpreted.
        let next = u32::from_le_bytes(bytes[INDEX..INDEX + 4].try_into().unwrap()) as usize;
        if next > WORDS || words == [0; WORDS] {
            return Err("invalid GSL MT19937 block or cursor".into());
        }
        Ok(Self { words, next })
    }
    pub(crate) fn gsl_bytes(&self) -> [u8; SIZE] {
        let mut bytes = [0; SIZE];
        for (word, raw) in self.words.iter().zip(bytes[..INDEX].as_chunks_mut::<8>().0) {
            raw.copy_from_slice(&u64::from(*word).to_le_bytes());
        }
        bytes[INDEX..INDEX + 4].copy_from_slice(&(self.next as u32).to_le_bytes());
        bytes
    }
    pub(crate) fn save_gsl(&self, dir: &Path, name: &str) -> io::Result<()> {
        let tmp = dir.join("rng_state.tmp");
        fs::write(&tmp, self.gsl_bytes())?;
        fs::rename(tmp, dir.join(name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cursor_at_both_ends_of_the_block_and_opaque_padding() {
        for n in [0, 1, 17, 623, 624] {
            let mut rng = Rng::new(123);
            rng.next = n;
            let mut bytes = rng.gsl_bytes();
            bytes[INDEX + 4..].fill(0xa5);
            let mut decoded = Rng::decode_gsl(&bytes).unwrap();
            assert_eq!(decoded.gsl_bytes(), rng.gsl_bytes());
            for _ in 0..2 * WORDS + 1 {
                assert_eq!(decoded.uniform(), rng.uniform());
            }
        }
    }
    #[test]
    fn malformed_blocks_are_rejected() {
        let bytes = Rng::new(1).gsl_bytes();
        for len in [0, 1, SIZE / 2, SIZE - 1] {
            assert!(Rng::decode_gsl(&bytes[..len]).is_err());
        }
        assert!(Rng::decode_gsl(&[0; SIZE]).is_err());
        assert!(Rng::decode_gsl(&[0; SIZE + 1]).is_err());
        let mut bad = bytes;
        bad[INDEX..INDEX + 4].copy_from_slice(&625u32.to_le_bytes());
        assert!(Rng::decode_gsl(&bad).is_err());
        bad = bytes;
        bad[INDEX - 1] = 1;
        assert!(Rng::decode_gsl(&bad).is_err());
    }
}
