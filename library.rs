use std::fmt::Display;
use std::fs::File;
use std::io::{self, BufRead, BufReader, BufWriter, Read, StdinLock, StdoutLock, Write};
use std::path::Path;
use std::str::FromStr;

pub struct Scanner<R> {
    reader: R,
    buf: Vec<u8>,
}

impl<R: BufRead> Scanner<R> {
    pub fn new(reader: R) -> Self {
        Self {
            reader,
            buf: Vec::new(),
        }
    }

    pub fn next<T: FromStr>(&mut self) -> T {
        self.buf.clear();
        loop {
            let available = self.reader.fill_buf().expect("read error");
            if available.is_empty() {
                if self.buf.is_empty() {
                    panic!("Unexpected EOF");
                }
                break;
            }

            if self.buf.is_empty() {
                if let Some(pos) = available.iter().position(|b| !b.is_ascii_whitespace()) {
                    self.reader.consume(pos);
                    continue;
                } else {
                    let len = available.len();
                    self.reader.consume(len);
                    continue;
                }
            }

            if let Some(pos) = available.iter().position(|b| b.is_ascii_whitespace()) {
                self.buf.extend_from_slice(&available[..pos]);
                self.reader.consume(pos + 1);
                break;
            } else {
                let len = available.len();
                self.buf.extend_from_slice(available);
                self.reader.consume(len);
            }
        }

        let token = std::str::from_utf8(&self.buf).expect("Invalid UTF-8");
        token.parse().ok().expect("parsing error")
    }

    pub fn empty(&mut self) -> io::Result<bool> {
        loop {
            let available = self.reader.fill_buf()?;
            if available.is_empty() {
                break Ok(true);
            }

            if let Some(pos) = available.iter().position(|b| !b.is_ascii_whitespace()) {
                self.reader.consume(pos);
                break Ok(false);
            } else {
                let len = available.len();
                self.reader.consume(len);
            }
        }
    }

    pub fn read_bytes(&mut self, dst: &mut [u8]) -> io::Result<()> {
        self.reader.read_exact(dst)
    }

    pub fn read<T>(&mut self) -> io::Result<T> {
        let mut b = [0u8; 1];
        self.reader.read_exact(&mut b)?;
        Ok(b[0])
    }
}

impl Scanner<BufReader<File>> {
    pub fn from_file<P: AsRef<Path>>(path: P) -> io::Result<Self> {
        Ok(Self::new(BufReader::new(File::open(path)?)))
    }
}

impl Scanner<StdinLock<'static>> {
    pub fn from_stdin() -> Self {
        Self::new(io::stdin().lock())
    }
}

pub struct Printer<W: Write> {
    writer: BufWriter<W>,
}

impl<W: Write> Printer<W> {
    pub fn new(writer: W) -> Self {
        Self {
            writer: BufWriter::new(writer),
        }
    }

    pub fn print<T: Display>(&mut self, val: T) {
        write!(self.writer, "{}", val).expect("write error");
    }

    pub fn println<T: Display>(&mut self, val: T) {
        writeln!(self.writer, "{}", val).expect("write error");
    }

    pub fn write_bytes(&mut self, src: &[u8]) -> io::Result<()> {
        self.writer.write_all(src)
    }

    pub fn write<T>(&mut self, val: T) -> io::Result<()> {
        self.writer.write_all(&[val])
    }

    pub fn flush(&mut self) {
        self.writer.flush().expect("flush error");
    }
}

impl<W: Write> Drop for Printer<W> {
    fn drop(&mut self) {
        let _ = self.writer.flush();
    }
}

impl Printer<File> {
    pub fn to_file<P: AsRef<Path>>(path: P) -> io::Result<Self> {
        Ok(Self::new(File::create(path)?))
    }
}

impl Printer<StdoutLock<'static>> {
    pub fn to_stdout() -> Self {
        Self::new(io::stdout().lock())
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
    fn merge_sort_start(
        &self,
        out: &mut File,
    );

    fn merge_sort_finish(
        &mut self,
        out: &File,
    );

    fn merge_sort_split(
        &mut self,
        other: &mut File,
    );

    fn merge_sort_join(
        &mut self,
        other: &mut File,
    );
}

impl MergeSortInternal {
    fn merge_sort_start(
        &self,
        output: &mut File,
    ) {
        let scanner = Scanner::new(self);
        let printer = Printer::new(output);

        while !scanner.empty() {
            printer.write<i32>(scanner.next());
        }
    }

    fn merge_sort_finish(
        &mut self,
        input: &File,
    ) {
        let scanner = Scanner::new(input);
        let printer = Printer::new(input);

        while !scanner.empty() {
            printer.write<i32>(scanner.next());
        }
    }

    fn merge_sort_split(
        &mut self,
        other: &mut File,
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

    fn merge_sort_split<T>(
        &self,
        file_b: &mut File,
        file_c: &mut File,
    ) -> bool {
        let scanner: Scanner<File> = Scanner::new(self);
        let printer_b: Scanner<File> = Printer::new(file_b);
        let printer_c: Scanner<File> = Printer::new(file_c);
        let printer: Printer<File> = printer_b;
        let preview_value: T = scanner.next();

        while !scanner.empty() {
            let current_value: T = scanner.next();

            if (old_value > current_value) {
                printer = printer == printer_b ? printer_c : printer_b;
            }

            printer.write(current_value);
            preview_value = current_value;
        }
    }
}

pub trait MergeSortExt {
    fn merge_sort(
        &self,
        file_a: &mut File,
        file_b: &mut File,
        file_c: &mut File,
        output: &mut File,
    );
}

impl<T> MergeSortExt<T> for File
where
    T: PartialOrd,
{
    fn merge_sort(
        &self,
        file_a: &mut File,
        file_b: &mut File,
        file_c: &mut File,
        output: &mut File,
    ) {
        self.merge_sort_start(file_a);

        while file_a.merge_sort_split(&mut file_b, &mut file_c) {
            file_a.merge_sort_join(file_b, file_c);
        }

        output.merge_sort_start(file_a);
    }
}
