use text_io::read;
use std::process::ExitCode;
use pr_math_curse::sort::file::merge::merge_sort;

use std::fs::{
    File,
    OpenOptions,
};


fn main() -> ExitCode {
    let in_path:    String = read!("{}\n");
    let tmp_a_path: String = read!("{}\n");
    let tmp_b_path: String = read!("{}\n");
    let tmp_c_path: String = read!("{}\n");
    let out_path:   String = read!("{}\n");

    let mut r#in = File::open(in_path)
        .expect("invalid file in");

    let mut open = OpenOptions::new();

    open.read(true)
        .write(true)
        .create(true)
        .truncate(true);

    let mut tmp_a = open.open(tmp_a_path)
        .expect("invalid file tmp a");
    let mut tmp_b = open.open(tmp_b_path)
        .expect("invalid file tmp b");
    let mut tmp_c = open.open(tmp_c_path)
        .expect("invalid file tmp c");

    let mut out   = File::create(out_path)
        .expect("invalid file out");

    merge_sort::<i32>(
        &mut r#in,
        &mut tmp_a,
        &mut tmp_b,
        &mut tmp_c,
        &mut out
    ).expect(
        "error merge sort"
    );

    ExitCode::SUCCESS
}
