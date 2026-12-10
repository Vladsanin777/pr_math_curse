use std::cmp::min;


pub trait Fibonaccian<T> {
    fn fibonaccian_search(
        &self,
        key: T
    ) -> Option<usize>;
}

impl<T> Fibonaccian<T> for [T]
where
    T: Ord,
{
    fn fibonaccian_search(
        &self,
        key: T
    ) -> Option<usize> {
        if self.len() == 0 {
            return None;
        }

        let mut fib_2: usize = 0;
        let mut fib_1: usize = 1;
        let mut fib: usize = fib_1 + fib_2;

        while fib < self.len() {
            (fib_2, fib_1) = (fib_1, fib);
            fib = fib_1 + fib_2;
        }

        let mut offset: usize = 0;

        while fib > 1 {
            let cur = min(offset + fib_2, self.len() - 1);

            if self[cur] < key {
                fib = fib_1;
                fib_1 = fib_2;
                fib_2 = fib - fib_1;
                offset = cur;
            } else if self[cur] > key {
                fib = fib_2;
                fib_1 -= fib_2;
                fib_2 = fib - fib_1;
            } else {
                return Some(cur);
            }
        }

        if fib_1 == 1 && self[offset] == key {
            Some(offset)
        } else {
            None
        }
    }
}
