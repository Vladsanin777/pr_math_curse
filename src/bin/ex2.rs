use text_io::read;
use std::process::ExitCode;
use pr_math_curse::sort::Bucket;


fn main() -> ExitCode {
    println!("Input size array:");

    let size: usize = read!();

    println!("Input array:");

    let mut array: Vec<i32> = (0..size).map(|_| read!()).collect();

    array.bucket_sort_with_print(true)
        .expect("invalid sort");

    println!("{:?}", array);

    ExitCode::SUCCESS
}
