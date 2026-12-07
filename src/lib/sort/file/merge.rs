use scanner_rust::{ Scanner, Printer };
use std::fs::File;


pub trait Merge {
    fn merge_sort<T: PartialOrd>(
        &self,
        file_a: &mut File,
        file_b: &mut File,
        file_c: &mut File,
        output: &mut File,
    );
}

impl Merge for File {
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

trait MergeInternal {
    fn merge_sort_start<T: FromStr>(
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

impl MergeInternal for File {
    fn merge_sort_start<T: FromStr>(
        &self,
        output: &mut File,
    ) -> io::Result<()> {
        let mut scanner = Scanner::new(self);
        let mut printer = Printer::new(output);

        while let Some(value): T = scanner.next()? {
            printer.write(value);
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
