use std::fs::File;
use serde::Serialize;
use std::mem::size_of;
use std::fmt::Display;
use std::str::FromStr;
use std::error::Error;
use scanner_rust::Scanner;
use std::marker::PhantomData;
use std::result::Result as Res;
use serde::de::DeserializeOwned;
use std::io::{
    Write,
    BufWriter
};


type Result<T> = Res<T, Box<dyn Error>>;

pub trait Sortable
    : PartialOrd
    + Display
    + FromStr
    + Copy
    + FromStr<Err: Error + 'static>
    + Serialize
    + DeserializeOwned
{ }

impl<T> Sortable for T
where
    T: PartialOrd
    + Display
    + FromStr
    + Copy
    + FromStr<Err: Error + 'static>
    + Serialize
    + DeserializeOwned,
{ }

pub trait Merge {
    fn sort<T>(
        &self,
        file_a: &mut File,
        file_b: &mut File,
        file_c: &mut File,
        output: &mut File,
    ) -> Result<()>
    where
        T: Sortable;
}

impl Merge for File {
    fn sort<T>(
        &self,
        file_a: &mut File,
        file_b: &mut File,
        file_c: &mut File,
        output: &mut File,
    ) -> Result<()>
    where
        T: Sortable
    {
        let mut merger: Merger<T> = Merger::new(
            self,
            file_a,
            file_b,
            file_c,
            output
        );

        merger.run()
    }
}

struct Merger<'a, T> {
    input:   &'a File,
    temp_a:  &'a mut File,
    temp_b:  &'a mut File,
    temp_c:  &'a mut File,
    output:  &'a mut File,
    _marker: PhantomData<T>,
}

impl<'a, T> Merger<'a, T>
where
    T: Sortable,
{
    fn new(
        input:  &'a File,
        temp_a: &'a mut File,
        temp_b: &'a mut File,
        temp_c: &'a mut File,
        output: &'a mut File,
    ) -> Self {
        Self {
            input,
            temp_a,
            temp_b,
            temp_c,
            output,
            _marker: PhantomData,
        }
    }

    fn run(
        &mut self,
    ) -> Result<()> {
        self.start()?;

        while self.split()? {
            self.join()?;
        }

        self.finish()
    }

    fn start(
        &mut self,
    ) -> Result<()> {
        let mut scanner = Scanner::new(self.input);
        let mut writer  = BufWriter::new(self.temp_a);

        while let Some(token) = scanner.next()? {
            let value: T = token.parse()?;
            writer.write_all(&value.to_le_bytes())?;
        }

        Ok(())
    }

    fn finish(
        &mut self,
    ) -> Result<()> {
        let scanner = Scanner::new(self.temp_a);
        let printer = BufWriter::new(self.output);

        while !scanner.empty() {
            printer.write::<T>(scanner.next());
        }

        Ok(())
    }

    fn join(
        &mut self,
    ) -> Result<()> {
        let printer = BufWriter::new(self.temp_a);
        let scanner_b = Scanner::new(self.temp_b);
        let scanner_c = Scanner::new(self.temp_c);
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

        Ok(())
    }

    fn split(
        &mut self,
    ) -> Result<bool> {
        let scanner = Scanner::new(self.temp_a);
        let printer_b = BufWriter::new(self.temp_b);
        let printer_c = BufWriter::new(self.temp_c);
        let mut printer = printer_b;
        let mut preview_value: T = scanner.read();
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

        Ok(is_ready)
    }
}
