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
    Ord
    + PartialOrd
    + Display
    + FromStr<Err: Error + 'static>
    + Copy
    + Default
    + FromBytes<Bytes: AsMut<[u8]> + Default>
    + ToBytes<Bytes: AsRef<[u8]>>
{ }

impl<T> Sortable for T
where
    T: Ord
        + PartialOrd
        + Display
        + FromStr<Err: Error + 'static>
        + Copy
        + Default
        + FromBytes<Bytes: AsMut<[u8]> + Default>
        + ToBytes<Bytes: AsRef<[u8]>>
{ }

pub fn merge_sort<T>(
    r#in: &mut File,
    tmp_a: &mut File,
    tmp_b: &mut File,
    tmp_c: &mut File,
    out: &mut File,
) -> Result<()>
where
    T: Sortable + std::fmt::Debug,
{
    let mut merger: Merger<T> = Merger::new(
        r#in,
        tmp_a,
        tmp_b,
        tmp_c,
        out,
    );

    merger.sort()
}

pub fn merge_sort_block<T>(
    r#in: &mut File,
    tmp_a: &mut File,
    tmp_b: &mut File,
    tmp_c: &mut File,
    out: &mut File,
    block_size: usize,
) -> Result<()>
where
    T: Sortable + std::fmt::Debug,
{
    let mut merger: Merger<T> = Merger::new(
        r#in,
        tmp_a,
        tmp_b,
        tmp_c,
        out,
    );

    merger.sort_block(block_size)
}

struct Merger<'a, T> {
    r#in: &'a mut File,
    tmp_a: &'a mut File,
    tmp_b: &'a mut File,
    tmp_c: &'a mut File,
    out: &'a mut File,
    is_main_a: bool,
    _marker: PhantomData<T>,
}

impl<'a, T> Merger<'a, T>
where
    T: Sortable + std::fmt::Debug,
{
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
            is_main_a: true,
            _marker: PhantomData,
        }
    }

    fn print_binary_file(
        file: &mut File,
    ) -> Result<()> {
        file.rewind()?;

        let mut reader = BufReader::new(file);

        while let Some(val) = read_val::<T>(&mut reader)? {
            print!("{} ", val);
        }
        println!();

        Ok(())
    }

    fn sort(&mut self) -> Result<()> {
        self.start()?;

        while !self.split()? {
            println!("After split");
            Self::print_binary_file(&mut self.tmp_b)?;
            println!();
            Self::print_binary_file(&mut self.tmp_c)?;
            println!();

            self.join()?;

            println!("After join");
            Self::print_binary_file(&mut self.tmp_a)?;
            println!();
        }

        self.finish()
    }

    #[allow(unused)]
    fn set_main_a(&mut self) {
        self.is_main_a = true;
    }

    #[allow(unused)]
    fn set_main_b(&mut self) {
        self.is_main_a = true;
    }

    #[allow(unused)]
    fn set_main_switch(&mut self) {
        self.is_main_a = !self.is_main_a;
    }

    #[allow(unused)]
    fn is_main_a(&mut self) -> bool {
        self.is_main_a
    }

    #[allow(unused)]
    fn is_main_b(&mut self) -> bool {
        !self.is_main_a
    }

    fn write_block(&mut self, block: Vec<T>) -> Result<()> {
        self.tmp_c.set_len(0)?;
        self.tmp_c.rewind()?;

        let mut printer = BufWriter::new(&mut self.tmp_c);

        for item in block.iter() {
            printer.write_all(item.to_le_bytes().as_ref())?;
        }

        printer.flush()?;

        Ok(())
    }

    fn sort_block(&mut self, block_size: usize) -> Result<()> {
        self.r#in.rewind()?;

        let mut scanner = Scanner::new(self.r#in.try_clone()?);

        while let Some(mut block) = scanner.read_block::<T>(block_size)? {
            block.sort();

            self.write_block(block)?;

            println!("Scaned blok");

            Self::print_binary_file(&mut self.tmp_c)?;
            println!();

            self.join()?;

            println!("After join");

            if self.is_main_a() {
                Self::print_binary_file(&mut self.tmp_a)?;
            } else {
                Self::print_binary_file(&mut self.tmp_b)?;
            }

            println!();

            self.set_main_switch();
        }
        self.finish()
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
        if !self.is_main_a() {
            self.finish_a()
        } else {
            self.finish_b()
        }
    }

    fn finish_a(&mut self) -> Result<()> {
        self.out.finish::<T>(&mut self.tmp_a)
    }

    fn finish_b(&mut self) -> Result<()> {
        self.out.finish::<T>(&mut self.tmp_b)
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

        let Some(mut prev_val) = read_val::<T>(&mut scanner)? else {
            return Ok(true);
        };

        let mut is_ready = true;
        let mut write_to_b = true;
        let mut printer = &mut printer_b;

        printer.write_all(prev_val.to_le_bytes().as_ref())?;

        while let Some(val) = read_val(&mut scanner)? {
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
        if self.is_main_a() {
            self.join_a()
        } else {
            self.join_b()
        }
    }

    fn join_a(&mut self) -> Result<()> {
        self.tmp_a.join::<T>(&mut self.tmp_b, &mut self.tmp_c)
    }

    fn join_b(&mut self) -> Result<()> {
        self.tmp_b.join::<T>(&mut self.tmp_a, &mut self.tmp_c)
    }
}

trait MergeInternal {
    fn join<T>(
        &mut self,
        tmp_b: &mut File,
        tmp_c: &mut File,
    ) -> Result<()>
    where
        T: Sortable;

    fn finish<T>(
        &mut self,
        tmp: &mut File,
    ) -> Result<()>
    where
        T: Sortable;
}

impl MergeInternal for File {
    fn join<T>(
        &mut self,
        tmp_a: &mut File,
        tmp_b: &mut File,
    ) -> Result<()>
    where
        T: Sortable,
    {
        self.set_len(0)?;
        self.rewind()?;
        tmp_a.rewind()?;
        tmp_b.rewind()?;

        let mut printer = BufWriter::new(self);
        let mut scanner_a = BufReader::new(tmp_a);
        let mut scanner_b = BufReader::new(tmp_b);

        let mut next_a = read_val::<T>(&mut scanner_a)?;
        let mut next_b = read_val::<T>(&mut scanner_b)?;

        while let (Some(val_a), Some(val_b)) = (next_a, next_b) {
            if val_a <= val_b {
                printer.write_all(val_a.to_le_bytes().as_ref())?;
                next_a = read_val::<T>(&mut scanner_a)?;
            } else {
                printer.write_all(val_b.to_le_bytes().as_ref())?;
                next_b = read_val::<T>(&mut scanner_b)?;
            }
        }

        while let Some(val_a) = next_a {
            printer.write_all(val_a.to_le_bytes().as_ref())?;
            next_a = read_val::<T>(&mut scanner_a)?;
        }

        while let Some(val_b) = next_b {
            printer.write_all(val_b.to_le_bytes().as_ref())?;
            next_b = read_val::<T>(&mut scanner_b)?;
        }

        printer.flush()?;

        Ok(())
    }

    fn finish<T>(
        &mut self,
        tmp: &mut File,
    ) -> Result<()>
    where
        T: Sortable,
    {
        tmp.rewind()?;
        self.set_len(0)?;
        self.rewind()?;

        let mut printer = BufWriter::new(self);
        let mut scanner = BufReader::new(tmp);

        if let Some(first) = read_val::<T>(&mut scanner)? {
            write!(printer, "{}", first)?;
            while let Some(val) = read_val::<T>(&mut scanner)? {
                write!(printer, " {}", val)?;
            }
        }

        printer.flush()?;

        Ok(())
    }
}

trait Block {
    fn read_block<T>(
        &mut self,
        block_size: usize
    ) -> Result<Option<Vec<T>>>
    where
        T: Sortable;
}

impl<R> Block for Scanner<R>
where
    R: Read,
{
    fn read_block<T>(
        &mut self,
        block_size: usize
    ) -> Result<Option<Vec<T>>>
    where
        T: Sortable,
    {
        if block_size <= 0 {
            return Ok(None);
        }

        let mut block: Vec<T> = Vec::with_capacity(block_size);

        for _ in 0..block_size {
            if let Some(token) = self.next()? {
                block.push(token.parse()?);
            } else {
                break;
            }
        }

        if block.is_empty() {
            Ok(None)
        } else {
            Ok(Some(block))
        }
    }
}

fn read_val<T>(
    reader: &mut impl Read
) -> Result<Option<T>>
where
    T: Sortable,
{
    let mut buf = <T as FromBytes>::Bytes::default();
    match reader.read_exact(buf.as_mut()) {
        Ok(()) => Ok(Some(T::from_le_bytes(&buf))),
        Err(e) if e.kind() == ErrorKind::UnexpectedEof => Ok(None),
        Err(e) => Err(Box::new(e)),
    }
}
