mod library;
use library::{ Scanner, Array, HeapExt };
use std::process::ExitCode;


fn main() -> ExitCode {
    let mut scan = Scanner::new();

    let mut array: Vec<i32> = vec![i32::default(); scan.next()];

    array.input(&mut scan);

    array.heap_sort();

    println!("{:#?}", array);

    ExitCode::SUCCESS
}
