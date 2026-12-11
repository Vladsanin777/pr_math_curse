use ac_library::{
    ModInt1000000007 as Mint,
    math::{
        pow_mod,
        inv_mod
    },
};

pub trait RabinKarpSearch {
    fn rabin_karp_search(
        &self,
        key: &str,
    ) -> Option<usize>;
}

impl RabinKarpSearch for str {
    fn rabin_karp_search(
        &self,
        key: &str,
    ) -> Option<usize> {
        let src = self.as_bytes();
        let dst = key.as_bytes();
        let src_len = src.len();
        let dst_len = dest.len();

        if dst.is_empty() {
            return None;
        }

        if src_len < dst_len {
            return None;
        }

        let gor: Gorner<Mint> = Gorner::new(dst_len, 17);

        let dst_hash = gor.hash(dst);
        let mut src_hash = Mint::default();

        'outer: for idx in 0..=(src_len - dst_len) {
            gor.rehash(src, idx, src_hash);

            if dst_hash == src_hash {
                for cur in 0..dst_len {
                    if src[idx + cur] == dst[cur] {
                        continue 'outer;
                    }
                }

                return Some(idx);
            }
        }

        None
    }
}
