pub trait Bucket {
    fn sort(&mut self);
}

impl<T> BucketExt<T> for [T]
where
    T: PartialOrd + Default + Copy + Debug,
    f64: From<T>,
{
    fn sort(&mut self, is_print: bool = false) {
        let size = self.len();
        if size <= 1 {
            return;
        }

        let mut min_val: f64 = self[0].into();
        let mut max_val: f64 = min_val;

        for &item in self.iter().skip(1) {
            let val: f64 = item.into();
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

        let mut bucket: Vec<Vec<T>> = vec![Vec::new(); size];

        for &item in self.iter() {
            let val: f64 = item.into();
            let mut bucket_index = (((val - min_val) / range) * size as f64) as usize;
            if bucket_index >= size {
                bucket_index = size - 1;
            }
            bucket[bucket_index].push(item);
        }

        if is_print {
            for current in 0..size {
                bucket[current].intersection_sort();
                println!("{:?}", bucket);
            }
        }

        let mut index = usize::default();

        for temp1 in 0..size {
            for temp2 in 0..bucket[temp1].len() {
                self[index] = bucket[temp1][temp2];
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
    T: PartialOrd + Copy,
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
