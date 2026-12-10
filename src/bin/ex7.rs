use text_io::read;
use std::process::ExitCode;
use pr_math_curse::search::Interpolating;


fn main() -> ExitCode {
    println!("Input size array:");

    let size: usize = read!();

    println!("Input key:");

    let key: i32 = read!();

    println!("Input array:");

    let array: Vec<i32> = (0..size).map(|_| read!()).collect();

    let Some(idx) = array.interpolating_search(key) else {
        println!("Not found key!!!");

        return ExitCode::SUCCESS;
    };

    println!("index key:\n{}", idx);

    ExitCode::SUCCESS
}
