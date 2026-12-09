use std::fmt::Debug;
use std::cmp::PartialOrd;


pub trait Bucket {
    fn bucket_sort(&mut self);
    fn bucket_sort_with_print(&mut self, is_print: bool);
}

impl<T> Bucket for [T]
where
    T: Copy + Debug + PartialOrd,
    f64: From<T>,
{
    fn bucket_sort(&mut self) {
        self.bucket_sort_with_print(false);
    }

    fn bucket_sort_with_print(&mut self, is_print: bool) {
        let size = self.len();
        if size <= 1 {
            return;
        }

        let mut min_val: f64 = self[0].clone().into();
        let mut max_val: f64 = min_val;

        for item in self.iter().skip(1) {
            let val: f64 = item.clone().into();
            if val < min_val {
                min_val = val;
            }
            if val > max_val {
                max_val = val;
            }
        }

        let range: f64 = max_val - min_val;
        if range.abs() < 1e-10 {
            return;
        }

        let mut buckets: Vec<Vec<T>> = vec![Vec::new(); size];

        for item in self.iter() {
            let val: f64 = item.clone().into();
            let mut bucket_index = (((val - min_val) / range) * size as f64) as usize;
            if bucket_index >= size {
                bucket_index = size - 1;
            }
            buckets[bucket_index].push(item.clone());
            for bucket in buckets.iter_mut() {
                bucket.intersection_sort();

                if is_print {
                    print!("{:?}", bucket);
                }
            }
            println!();
        }


        let mut index = usize::default();

        for temp1 in 0..size {
            for temp2 in 0..buckets[temp1].len() {
                self[index] = buckets[temp1][temp2].clone();
                index += 1;
            }
        }
    }
}

trait BucketInternal {
    fn intersection_sort(&mut self);
}

impl<T> BucketInternal for [T]
where
    T: Copy + PartialOrd,
{
    fn intersection_sort(&mut self) {
        for current in 1..self.len() {
            let key = self[current];
            let mut temp = current;

            while temp > 0 && self[temp - 1] > key {
                self[temp] = self[temp - 1];
                temp -= 1;
            }
            self[temp] = key;
        }
    }
}
