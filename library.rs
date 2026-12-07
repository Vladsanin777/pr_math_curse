use std::fmt::{ Debug, Display };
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

    pub fn read<T>(&mut self) -> T
    where
        T: FromStr,
        T::Err: Debug,
    {
        self.buf.clear();
        loop {
            let available = self.reader.fill_buf().expect("Failed to fill buffer");
            if available.is_empty() {
                break;
            }

            if let Some(pos) = available.iter().position(|&b| b.is_ascii_whitespace()) {
                self.buf.extend_from_slice(&available[..pos]);
                self.reader.consume(pos + 1);

                if !self.buf.is_empty() {
                    break;
                }
            } else {
                let len = available.len();
                self.buf.extend_from_slice(available);
                self.reader.consume(len);
            }
        }

        let token = str::from_utf8(&self.buf).expect("Invalid UTF-8");
        token.parse::<T>().expect("Failed to parse token")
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

    pub fn println<T: Display>(&mut self, val: T) {
        writeln!(self.writer, "{}", val).expect("write error");
    }

    pub fn write<T: Serialize>(&mut self, data: &T) {
        let file = File::create()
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
    fn input<R: BufRead>(&mut self, scan: &mut Scanner<R>);
}

impl<T> Array for [T]
where
    T: FromStr,
{
    fn input<R>(&mut self, scan: &mut Scanner<R>) {
        for current in 0..self.len() {
            self[current] = scan.next();
        }
    }
}

trait MergeSortInternal {
    fn merge_sort_start<T: PartialOrd>(
        &self,
        out: &mut File,
    );

    fn merge_sort_finish<T: PartialOrd>(
        &mut self,
        out: &File,
    );

    fn merge_sort_join<T: PartialOrd>(
        &mut self,
        file_b: &File,
        file_c: &File,
    );

    fn merge_sort_split<T: PartialOrd>(
        &self,
        file_b: &mut File,
        file_c: &mut File,
    ) -> bool;
}

impl MergeSortInternal for File {
    fn merge_sort_start<T: PartialOrd>(
        &self,
        output: &mut File,
    ) {
        let scanner = Scanner::new(self);
        let printer = Printer::new(output);

        while !scanner.empty() {
            printer.write::<T>(scanner.next());
        }
    }

    fn merge_sort_finish<T: PartialOrd>(
        &mut self,
        input: &File,
    ) {
        let scanner = Scanner::new(input);
        let printer = Printer::new(input);

        while !scanner.empty() {
            printer.write::<T>(scanner.next());
        }
    }

    fn merge_sort_join<T: PartialOrd>(
        &mut self,
        file_b: &File,
        file_c: &File,
    ) {
        let printer: Printer<File> = Printer::new(self);
        let scanner_b: Scanner<File> = Scanner::new(file_b);
        let scanner_c: Scanner<File> = Scanner::new(file_c);
        let mut value_b: T = scanner_b.read();
        let mut value_c: T = scanner_c.read();

        while !scanner_b.empty() && !scanner_c.empty() {
            if value_b < value_c {
                printer.write(value_b);
                value_b = scanner_b.read();
            } else {
                printer.write(value_c);
                value_c = scanner_c.read();
            }
        }
    }

    fn merge_sort_split<T: PartialOrd>(
        &self,
        file_b: &mut File,
        file_c: &mut File,
    ) -> bool {
        let scanner = Scanner::new(self);
        let printer_b = Printer::new(file_b);
        let printer_c = Printer::new(file_c);
        let printer = printer_b;
        let preview_value: T = scanner.read();
        let is_ready = true;

        while !scanner.empty() {
            let current_value: T = scanner.read();

            if preview_value > current_value {
                printer = if printer == printer_b {
                    printer_c
                } else {
                    printer_b
                };

                is_ready = false;
            }

            printer.write(current_value);
            preview_value = current_value;
        }

        is_ready
    }
}

pub trait MergeSortExt {
    fn merge_sort<T: PartialOrd>(
        &self,
        file_a: &mut File,
        file_b: &mut File,
        file_c: &mut File,
        output: &mut File,
    );
}

impl MergeSortExt for File
{
    fn merge_sort<T: PartialOrd>(
        &self,
        file_a: &mut File,
        file_b: &mut File,
        file_c: &mut File,
        output: &mut File,
    ) {
        self.merge_sort_start::<T>(file_a);

        while file_a.merge_sort_split::<T>(&mut file_b, &mut file_c) {
            file_a.merge_sort_join::<T>(file_b, file_c);
        }

        output.merge_sort_finish::<T>(file_a);
    }
}
