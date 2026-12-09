use std::fs::File;
use std::fmt::Display;
use std::str::FromStr;
use std::error::Error;
use scanner_rust::Scanner;
use std::marker::PhantomData;
use std::result::Result as Res;

use num_traits::{
    FromBytes,
    ToBytes
};

use std::io::{
    BufReader,
    BufWriter,
    ErrorKind,
    Read,
    Seek,
    Write
};


type Result<T> = Res<T, Box<dyn Error>>;

pub trait Sortable:
    PartialOrd
    + Display
    + FromStr<Err: Error + 'static>
    + Copy
    + Default
    + FromBytes<Bytes: AsMut<[u8]> + Default>
    + ToBytes<Bytes: AsRef<[u8]>>
{ }

impl<T> Sortable for T
where
    T: PartialOrd
        + Display
        + FromStr<Err: Error + 'static>
        + Copy
        + Default
        + FromBytes<Bytes: AsMut<[u8]> + Default>
        + ToBytes<Bytes: AsRef<[u8]>>
{ }

pub fn merge_sort<T: Sortable>(
    r#in: &mut File,
    tmp_a: &mut File,
    tmp_b: &mut File,
    tmp_c: &mut File,
    out: &mut File,
) -> Result<()> {
    let mut merger: Merger<T> = Merger::new(r#in, tmp_a, tmp_b, tmp_c, out);
    merger.run()
}

struct Merger<'a, T> {
    r#in: &'a mut File,
    tmp_a: &'a mut File,
    tmp_b: &'a mut File,
    tmp_c: &'a mut File,
    out: &'a mut File,
    _marker: PhantomData<T>,
}

impl<'a, T: Sortable> Merger<'a, T> {
    fn new(
        r#in: &'a mut File,
        tmp_a: &'a mut File,
        tmp_b: &'a mut File,
        tmp_c: &'a mut File,
        out: &'a mut File,
    ) -> Self {
        Self {
            r#in,
            tmp_a,
            tmp_b,
            tmp_c,
            out,
            _marker: PhantomData,
        }
    }

    fn run(&mut self) -> Result<()> {
        self.start()?;

        while !self.split()? {
            self.join()?;
        }

        self.finish()
    }

    fn read_val(reader: &mut impl Read) -> Result<Option<T>> {
        let mut buf = <T as FromBytes>::Bytes::default();
        match reader.read_exact(buf.as_mut()) {
            Ok(()) => Ok(Some(T::from_le_bytes(&buf))),
            Err(e) if e.kind() == ErrorKind::UnexpectedEof => Ok(None),
            Err(e) => Err(Box::new(e)),
        }
    }

    fn start(&mut self) -> Result<()> {
        self.r#in.rewind()?;
        self.tmp_a.set_len(0)?;
        self.tmp_a.rewind()?;

        let mut scanner = Scanner::new(&mut self.r#in);
        let mut writer = BufWriter::new(&mut self.tmp_a);

        while let Some(token) = scanner.next()? {
            let value: T = token.parse()?;
            writer.write_all(value.to_le_bytes().as_ref())?;
        }

        writer.flush()?;
        Ok(())
    }

    fn finish(&mut self) -> Result<()> {
        self.tmp_a.rewind()?;
        self.out.set_len(0)?;
        self.out.rewind()?;

        let mut scanner = BufReader::new(&mut self.tmp_a);
        let mut printer = BufWriter::new(&mut self.out);

        if let Some(first) = Self::read_val(&mut scanner)? {
            write!(printer, "{}", first)?;
            while let Some(val) = Self::read_val(&mut scanner)? {
                write!(printer, " {}", val)?;
            }
        }

        printer.flush()?;
        Ok(())
    }

    fn split(&mut self) -> Result<bool> {
        self.tmp_a.rewind()?;
        self.tmp_b.set_len(0)?;
        self.tmp_b.rewind()?;
        self.tmp_c.set_len(0)?;
        self.tmp_c.rewind()?;

        let mut scanner = BufReader::new(&mut self.tmp_a);
        let mut printer_b = BufWriter::new(&mut self.tmp_b);
        let mut printer_c = BufWriter::new(&mut self.tmp_c);

        let Some(mut prev_val) = Self::read_val(&mut scanner)? else {
            return Ok(true); // Файл пуст — сортировка завершена
        };

        let mut is_ready = true;
        let mut write_to_b = true;
        let mut printer = &mut printer_b;

        printer.write_all(prev_val.to_le_bytes().as_ref())?;

        while let Some(val) = Self::read_val(&mut scanner)? {
            if prev_val > val {
                write_to_b = !write_to_b;
                printer = if write_to_b {
                    &mut printer_b
                } else {
                    &mut printer_c
                };
                is_ready = false;
            }

            printer.write_all(val.to_le_bytes().as_ref())?;
            prev_val = val;
        }

        printer_b.flush()?;
        printer_c.flush()?;
        Ok(is_ready)
    }

    fn join(&mut self) -> Result<()> {
        self.tmp_a.set_len(0)?;
        self.tmp_a.rewind()?;
        self.tmp_b.rewind()?;
        self.tmp_c.rewind()?;

        let mut printer = BufWriter::new(&mut self.tmp_a);
        let mut scanner_b = BufReader::new(&mut self.tmp_b);
        let mut scanner_c = BufReader::new(&mut self.tmp_c);

        let mut next_b = Self::read_val(&mut scanner_b)?;
        let mut next_c = Self::read_val(&mut scanner_c)?;

        while let (Some(val_b), Some(val_c)) = (next_b, next_c) {
            if val_b <= val_c {
                printer.write_all(val_b.to_le_bytes().as_ref())?;
                next_b = Self::read_val(&mut scanner_b)?;
            } else {
                printer.write_all(val_c.to_le_bytes().as_ref())?;
                next_c = Self::read_val(&mut scanner_c)?;
            }
        }

        while let Some(val_b) = next_b {
            printer.write_all(val_b.to_le_bytes().as_ref())?;
            next_b = Self::read_val(&mut scanner_b)?;
        }

        while let Some(val_c) = next_c {
            printer.write_all(val_c.to_le_bytes().as_ref())?;
            next_c = Self::read_val(&mut scanner_c)?;
        }

        printer.flush()?;
        Ok(())
    }
}
