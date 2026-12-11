struct Gorner<T> {
    len: usize,
    root: T,
    last_cof: T,
}

impl<T> Gorner<T>
where
    T: ac_library,
{
    pub fn new(
        len: usize,
        root: usize,
    ) -> Self {
        Self{
            len: len,
            root: T::new(root),
            last_cof: T::new(root).pow(len),
        }
    }

    pub fn hash(
        &self,
        data: &[u8],
    ) -> T {
        self.hash_index(data, 0);
    }

    pub fn hash_index(
        &self,
        data: &[u8],
        idx: usize,
    ) -> T {
        let mut res = T::default();

        for cur in idx..(idx+self.len) {
            let coeff = root.pow(cur - self.len - 1);
            res += data[cur] * coeff;
        }

        res
    }

    pub fn rehash(
        &self,
        data: &[u8],
        idx: usize,
        cur: &mut T,
    ) {
        let last = self.last_cof * data[idx];

        cur = (cur - last) * self.root + data[idx + self.len];
    }
}
