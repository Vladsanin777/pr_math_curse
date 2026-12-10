use text_io::read;
use std::process::ExitCode;
use pr_math_curse::sort::file::merge::merge_sort_block;

use std::fs::{
    File,
    OpenOptions,
};


fn main() -> ExitCode {
    println!("Input name intry file:");

    let in_path: String = read!("{}\n");

    let mut r#in = File::open(in_path)
        .expect("invalid open intry file");

    let mut open = OpenOptions::new();

    open.read(true)
        .write(true)
        .create(true)
        .truncate(true);

    println!("Input name output file:");

    let out_path: String = read!("{}\n");

    let mut out = File::create(out_path)
        .expect("invalid open output file");

    println!("Input name frist temprary file:");

    let tmp_a_path: String = read!("{}\n");

    let mut tmp_a = open.open(tmp_a_path)
        .expect("invalid open first temprary file");

    println!("Input name second temprary file:");

    let tmp_b_path: String = read!("{}\n");

    let mut tmp_b = open.open(tmp_b_path)
        .expect("invalid open second temprary file");

    println!("Input name third temprary file:");

    let tmp_c_path: String = read!("{}\n");

    let mut tmp_c = open.open(tmp_c_path)
        .expect("invalid open third temprary file");

    println!("Input block size:");

    let block_size = read!();

    merge_sort_block::<i32>(
        &mut r#in,
        &mut tmp_a,
        &mut tmp_b,
        &mut tmp_c,
        &mut out,
        block_size,
    ).expect(
        "error merge sort"
    );

    ExitCode::SUCCESS
}
