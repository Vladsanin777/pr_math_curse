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

impl<T: Ord + FromStr> Array for [T] {
    fn input(&mut self, scan: &mut Scanner) {
        for current in 0..self.len() {
            self[current] = scan.next();
        }
    }
}

trait HeapInternal {
    fn heapify(&mut self, size: usize, current: usize);
}

impl<T: Ord> HeapInternal for [T] {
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

impl<T: Ord> HeapExt for [T] {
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
