use std::cmp::{
    PartialEq,
    PartialOrd,
};


pub trait Binary<T> {
    fn binary_search2(
        &self,
        key: T
    ) -> usize;
}

impl<T> Binary<T> for [T]
where
    T: PartialEq + PartialOrd,
{
    fn binary_search2(
        &self,
        key: T
    ) -> usize {
        let mut left  = usize::default();
        let mut right = self.len() - 1;

        loop {
            let middle = (left + right) / 2;
            if self[middle] == key || left > right {
                break middle
            }
            if self[middle] > key {
                right = middle - 1;
            } else {
                left = middle + 1;
            }
        }
    }
}
