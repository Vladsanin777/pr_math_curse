use std::io;
use std::str::FromStr;


pub struct Scanner {
    buffer: Vec<String>,
}

impl Scanner {
    pub fn new() -> Self {
        Self { buffer: Vec::new() }
    }

    pub fn next<T: FromStr>(&mut self) -> T {
        loop {
            if let Some(token) = self.buffer.pop() {
                break token.parse().ok().expect("parsing error");
            }

            let mut input = String::new();

            let bytes = io::stdin()
                .read_line(&mut input)
                .expect("read error");

            if bytes == 0 {
                panic!("Unexpected EOF");
            }

            self.buffer = input
                .split_whitespace()
                .rev()
                .map(String::from)
                .collect();
        }
    }
}

pub trait Array {
    fn input(&mut self, scan: &mut Scanner);
}

impl<T> Array for [T]
where
    T: PartialOrd + FromStr,
{
    fn input(&mut self, scan: &mut Scanner) {
        for current in 0..self.len() {
            self[current] = scan.next();
        }
    }
}

trait HeapInternal {
    fn heapify(&mut self, size: usize, current: usize);
}

impl<T> HeapInternal for [T]
where
    T: PartialOrd + Copy,
{
    fn heapify(&mut self, size: usize, current: usize) {
        let mut largest = current;
        let left = 2 * current + 1;
        let right = 2 * current + 2;

        if left < size && self[left] > self[largest] {
            largest = left;
        }

        if right < size && self[right] > self[largest] {
            largest = right;
        }

        if largest != current {
            self.swap(current, largest);

            self.heapify(size, largest);
        }
    }
}

pub trait HeapExt {
    fn heap_sort(&mut self);
}

impl<T> HeapExt for [T]
where
    T: PartialOrd + Copy,
{
    fn heap_sort(&mut self) {
        let size = self.len();

        for current in (0..size / 2).rev() {
            self.heapify(size, current);
        }

        for current in (0..size).rev() {
            self.swap(0, current);

            self.heapify(current, 0);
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

pub trait BucketExt<T> {
    fn bucket_sort(&mut self);
}

impl<T> BucketExt<T> for [T]
where
    T: PartialOrd + Default + Copy + Debug,
    f64: From<T>,
{
    fn bucket_sort(&mut self) {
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

        for current in 0..size {
            bucket[current].intersection_sort();
            println!("{:?}", bucket);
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

trait MergeSortInternal {
    fn merge_sort_split(
        &mut self,
        array: VecDeque<T>,
    );

    fn merge_sort_join(
        &mut self,
        array: VecDeque<T>,
    );
}

impl<T> MergeSortInternal<T> for Vec<T>
where
    T: PartialOrd,
{
    fn merge_sort_split(
        &mut self,
        array: &mut VecDeque<T>,
    ) {
        let begin: usize = 0;
        let current: usize = 1;
        while (current < self.len()) {
            while self[current - 1] < self[current] && current < self.len() {
                current += 1;
            }

            begin = current;

            while self[current - 1] < self[current] && current < self.len() {
                current += 1;
            }

            array.extend(self.drain(begin..current));

            current = begin;
        }
    }

    fn merge_sort_split(
        &mut self,
        array: &mut VecDeque<T>,
    ) {
        let current: usize = 0;

        while (current < self.len()) {
            if self[current] > array[0] {
                self.insert(current, array.remove(0);

                current += 1;
            }
            current += 1;
        }
    }
}

pub trait MergeSortExt {
    fn merge_sort(
        &mut self,
    );
}

impl<T> MergeSortExt<T> for Vec<T>
where
    T: PartialOrd,
{
    fn merge_sort(
        &mut self,
    ) {
        let mut array: VecDeque<T> = VecDeque::new();

        self.merge_sort_split(&mut array);

        while (!array.empty()) {
            println!("{:?}", self);
            println!("{:?}", array);
            self.merge_sort_join(&mut array);
            self.merge_sort_split(&mut array);
        }
    }
}
