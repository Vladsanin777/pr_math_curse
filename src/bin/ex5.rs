use text_io::read;
use std::process::ExitCode;
use pr_math_curse::search::Binary;


fn main() -> ExitCode {
    println!("Input size array:");

    let size: usize = read!();

    println!("Input key:");

    let key: i32 = read!();

    println!("Input array:");

    let array: Vec<i32> = (0..size).map(|_| read!()).collect();

    let idx = array.binary_search2(key);

    println!("index key:\n{}", idx);

    ExitCode::SUCCESS
}
