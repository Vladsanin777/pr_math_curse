pub trait Basic {
    fn basic_search(
        &self,
        key: &str,
    ) -> Option<usize>;
}

impl Basic for str {
    fn basic_search(
        &self,
        key: &str,
    ) -> Option<usize> {
        let src = self.as_bytes();
        let dst = key.as_bytes();

        if dst.is_empty() {
            return None;
        }

        if src.len() < dst.len() {
            return None;
        }

        'outer: for i in 0..=(src.len() - dst.len()) {
            for j in 0..dst.len() {
                if src[i + j] != dst[j] {
                    continue 'outer;
                }
            }

            return Some(i);
        }

        None
    }
}
