pub trait KMP {
    fn kmp_search(
        &self,
        key: &str,
    ) -> Vec<usize>;
}

impl KMP for str {
    fn kmp_search(
        &self,
        key: &str,
    ) -> Vec<usize> {
        if key.is_empty() || self.is_empty() || key.len() > self.len() {
            return Vec::new();
        }

        let src = self.as_bytes();
        let dst = key.as_bytes();

        let mut ans: Vec<usize> = Vec::new();
        let lps = dst.compute_lps();

        let mut src_idx: usize = 0;
        let mut dst_idx: usize = 0;

        while src_idx < src.len() {
            if src[src_idx] == dst[dst_idx] {
                dst_idx += 1;
                src_idx += 1;
            }

            if dst_idx == dst.len() {
                ans.push(src_idx - dst_idx);
                dst_idx = lps[dst_idx - 1];
            } else if src_idx < src.len()
                && dst[dst_idx] != src[src_idx] {
                if dst_idx != 0 {
                    dst_idx = lps[dst_idx - 1];
                } else {
                    src_idx += 1;
                }
            }
        }

        ans
    }
}

trait LPS {
    fn compute_lps(
        &self,
    ) -> Vec<usize>;
}

impl LPS for [u8] {
    fn compute_lps(
        &self,
    ) -> Vec<usize> {
        let mut lps: Vec<usize> = vec![0; self.len()];

        let mut len: usize = 0;
        let mut cur: usize = 1;

        while cur < self.len() {
            if self[cur] == self[len] {
                len += 1;
                lps[cur] = len;
                cur += 1;
            } else {
                if len != 0 {
                    len = lps[len - 1];
                } else {
                    lps[cur] = 0;
                    cur += 1;
                }
            }
        }

        lps
    }
}
