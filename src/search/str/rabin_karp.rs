use crate::hash::Gorner;
use ac_library::DynamicModInt;
use std::sync::LazyLock;

use ac_library::modint::{
    Barrett,
    Id,
};


#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
struct ModGorner;

impl Id for ModGorner {
    fn companion_barrett() -> &'static Barrett {
        static BARRETT: LazyLock<Barrett> = LazyLock::new(Barrett::default);
        &BARRETT
    }
}

type Mint = DynamicModInt<ModGorner>;


pub trait RabinKarp {
    fn rabin_karp_search(
        &self,
        key: &str,
    ) -> Option<usize>;
}

impl RabinKarp for str {
    fn rabin_karp_search(
        &self,
        key: &str,
    ) -> Option<usize> {
        let src = self.trim_end().as_bytes();
        let dst = key.trim_end().as_bytes();

        let src_len = src.len();
        let dst_len = dst.len();

        Mint::set_modulus(1_007);

        if dst.is_empty() {
            return Some(0);
        }
        if src_len < dst_len {
            return None;
        }

        let gor: Gorner<Mint> = Gorner::new(dst_len, 257);

        let dst_hash = gor.hash(dst);
        let mut src_hash = gor.hash(src);

        let last_idx = src_len - dst_len;

        for idx in 0..=last_idx {
            if dst_hash == src_hash && &src[idx..idx + dst_len] == dst {
                return Some(idx);
            }

            if idx < last_idx {
                gor.rehash(src, idx, &mut src_hash);
            }
        }

        None
    }
}
