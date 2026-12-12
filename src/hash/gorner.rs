use ac_library::modint::ModIntBase;


pub struct Gorner<T> {
    len: usize,
    root: T,
    last_cof: T,
}

impl<T> Gorner<T>
where
    T: ModIntBase + Copy,
{
    pub fn new(
        len: usize,
        root: usize,
    ) -> Self {
        Self{
            len: len,
            root: T::new(root),
            last_cof: T::new(root).pow((len - 1) as u64),
        }
    }

    pub fn hash(
        &self,
        data: &[u8],
    ) -> T {
        self.hash_index(data, 0)
    }

    pub fn hash_index(
        &self,
        data: &[u8],
        idx: usize,
    ) -> T {
        let mut res = T::default();

        for &byte in &data[idx..(idx + self.len)] {
            res = res * self.root + T::new(byte);
        }

        res
    }

    pub fn rehash(
        &self,
        data: &[u8],
        idx: usize,
        cur: &mut T,
    ) {
        let last = self.last_cof * T::new(data[idx] as usize);
        let next = T::new(data[idx + self.len] as usize);

        *cur = (*cur - last) * self.root + next;
    }
}
