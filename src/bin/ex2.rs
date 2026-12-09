use text_io::read;
use std::process::ExitCode;
use pr_math_curse::sort::Bucket;


fn main() -> ExitCode {
    let size: usize = read!();
    let mut array: Vec<i32> = (0..size).map(|_| read!()).collect();

    array.bucket_sort_with_print(true);

    println!("{:#?}", array);

    ExitCode::SUCCESS
}
