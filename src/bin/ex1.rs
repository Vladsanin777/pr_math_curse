use text_io::read;
use std::process::ExitCode;
use pr_math_curse::sort::Heap;


fn main() -> ExitCode {
    let size: usize = read!();
    let array: Vec<i32> = (0..n).map(|_| read!()).collect();

    array.sort();

    println!("{:#?}", array);

    ExitCode::SUCCESS
}
