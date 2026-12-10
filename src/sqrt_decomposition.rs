use std::ops::{AddAssign, Sub};

pub struct SqrtDecomposition<T> {
    arr: Vec<T>,
    blk: Vec<T>,
    blk_sz: usize,
}

impl<T> SqrtDecomposition<T>
where
    T: Copy
        + Default
        + Sub<Output = T>
        + AddAssign,
{
    pub fn new(
        input: impl Into<Vec<T>>
    ) -> Self {
        let arr: Vec<T> = input.into();
        let len = arr.len();
        let blk_sz = (len as f64).sqrt().ceil() as usize;
        let num_blocks = if blk_sz == 0 { 0 } else { len.div_ceil(blk_sz) };

        let mut sq_dec = Self {
            arr,
            blk: vec![T::default(); num_blocks],
            blk_sz,
        };

        sq_dec.preprocess();

        sq_dec
    }

    fn preprocess(
        &mut self
    ) {
        if self.blk_sz == 0 {
            return;
        }

        for (i, &val) in self.arr.iter().enumerate() {
            self.blk[i / self.blk_sz] += val;
        }
    }

    pub fn update(
        &mut self,
        idx: usize,
        val: T
    ) {
        let blk_num = idx / self.blk_sz;
        self.blk[blk_num] += val - self.arr[idx];
        self.arr[idx] = val;
    }

    pub fn query(
        &self,
        mut left: usize,
        right: usize
    ) -> T {
        let mut sum = T::default();

        if self.arr.is_empty() || left > right {
            return sum;
        }

        while left <= right && left % self.blk_sz != 0 {
            sum += self.arr[left];
            left += 1;
        }

        while left + self.blk_sz - 1 <= right {
            sum += self.blk[left / self.blk_sz];
            left += self.blk_sz;
        }

        while left <= right {
            sum += self.arr[left];
            left += 1;
        }

        sum
    }

    pub fn len(
        &self
    ) -> usize {
        self.arr.len()
    }
}
