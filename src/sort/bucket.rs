use std::fmt::Debug;
use std::error::Error;
use std::array::from_fn;
use std::result::Result;

use std::ops::{
    BitAnd, Shr
};


pub trait Bucket {
    fn bucket_sort(
        &mut self
    ) -> Result<(), Box<dyn Error>>;

    fn bucket_sort_with_print(
        &mut self,
        is_print: bool
    ) -> Result<(), Box<dyn Error>>;
}

impl<T> Bucket for [T]
where
    T: Copy
        + Default
        + BitAnd<Output = T>
        + Shr<usize, Output = T>
        + From<u8>
        + Debug,
    usize: TryFrom<T>,
    <usize as TryFrom<T>>::Error: Error + 'static,
{
    fn bucket_sort(
        &mut self
    ) -> Result<(), Box<dyn Error>> {
        self.bucket_sort_with_print(false)
    }

    fn bucket_sort_with_print(
        &mut self,
        is_print: bool
    ) -> Result<(), Box<dyn Error>>
    {
        if self.is_empty() {
            return Ok(());
        }

        let mut buckets: [Vec<T>; 0x10] = from_fn(|_| Vec::new());
        buckets[0].reserve(self.len());

        let mask = T::from(0x0F);

        for &item in self.iter() {
            let idx = usize::try_from(item & mask)?;
            buckets[idx].push(item);
        }

        let mut cur = 4;

        while buckets[0].len() != self.len() {
            if is_print {
                println!("{:?}", buckets);
            }

            let mut next_buckets: [Vec<T>; 0x10] = std::array::from_fn(|_| Vec::new());

            for bucket in buckets.iter_mut() {
                for item in bucket.drain(..) {
                    let idx = usize::try_from((item >> cur) & mask)?;
                    next_buckets[idx].push(item);
                }
            }

            buckets = next_buckets;
            cur += 4;
        }

        self.copy_from_slice(&buckets[0]);

        Ok(())
    }
}
