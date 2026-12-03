use std::io;
use std::fs::File;
use std::fmt::Debug;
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

fn read_numbers(file: &mut File) -> std::io::Result<Vec<i32>> {
    file.seek(SeekFrom::Start(0))?;
    let reader = BufReader::new(file);
    let mut nums = Vec::new();

    for line in reader.lines() {
        let line = line?;
        for token in line.split_whitespace() {
            if let Ok(num) = token.parse::<i32>() {
                nums.push(num);
            }
        }
    }
    Ok(nums)
}

pub trait NaturalTwoWayMergeSortExt {
    fn natural_two_way_merge_sort(
        &mut self,
        file_a: &mut File,
        file_b: &mut File,
        file_out: &mut File,
    );
}

impl NaturalTwoWayMergeSortExt for File {
    fn natural_two_way_merge_sort(
        &mut self,
        file_a: &mut File,
        file_b: &mut File,
        file_c: &mut File,
    ) {
        if file_a.len() <= 1 {
            *self = file_a.clone();
            return;
        }

        loop {
            file_b.clear();
            file_c.clear();

            let mut write_to_b = true;
            file_b.push(file_a[0].clone());
            let mut runs_count = 1;

            for i in 1..file_a.len() {
                if file_a[i] < file_a[i - 1] {
                    write_to_b = !write_to_b;
                    runs_count += 1;
                }

                if write_to_b {
                    file_b.push(file_a[i].clone());
                } else {
                    file_c.push(file_a[i].clone());
                }
            }

            if runs_count == 1 {
                *self = file_a.clone();
                return;
            }

            file_a.clear();
            let (mut i, mut j) = (0, 0);
            let (n_b, n_c) = (file_b.len(), file_c.len());

            while i < n_b && j < n_c {
                let mut end_of_run_b = false;
                let mut end_of_run_c = false;

                while !end_of_run_b && !end_of_run_c {
                    if file_b[i] <= file_c[j] {
                        file_a.push(file_b[i].clone());
                        i += 1;
                        if i == n_b || file_b[i] < file_b[i - 1] {
                            end_of_run_b = true;
                        }
                    } else {
                        file_a.push(file_c[j].clone());
                        j += 1;
                        if j == n_c || file_c[j] < file_c[j - 1] {
                            end_of_run_c = true;
                        }
                    }
                }

                while !end_of_run_b {
                    file_a.push(file_b[i].clone());
                    i += 1;
                    if i == n_b || file_b[i] < file_b[i - 1] {
                        end_of_run_b = true;
                    }
                }

                while !end_of_run_c {
                    file_a.push(file_c[j].clone());
                    j += 1;
                    if j == n_c || file_c[j] < file_c[j - 1] {
                        end_of_run_c = true;
                    }
                }
            }

            if i < n_b {
                file_a.extend_from_slice(&file_b[i..]);
            }
            if j < n_c {
                file_a.extend_from_slice(&file_c[j..]);
            }
        }
    }
}
