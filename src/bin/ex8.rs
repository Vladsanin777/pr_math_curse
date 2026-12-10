use text_io::read;
use std::process::ExitCode;
use pr_math_curse::SqrtDecomposition;


fn main() -> ExitCode {
    println!("Input size array:");

    let size: usize = read!();

    println!("Input array:");

    let array: Vec<i32> = (0..size).map(|_| read!()).collect();

    let mut dec = SqrtDecomposition::new(array);

    let sum_all = dec.query(0, dec.len()-1);

    println!("sum array: {}", sum_all);

    println!("Input count edited:");

    let count_update: usize = read!();

    for _ in 0..count_update {
        println!("Input index item for edit:");
        let idx: usize = read!();
        println!("Input new value:");
        let val: i32 = read!();

        dec.update(idx, val);

        let sum = dec.query(0, dec.len()-1);

        println!("sum array: {}", sum);
    }

    println!("Input count request:");

    let count_query: usize = read!();

    for _ in 0..count_query {
        println!("Input left index:");
        let left: usize = read!();
        println!("Input rigth index:");
        let rigth: usize = read!();

        let sum = dec.query(left, rigth);

        println!("sum: {}", sum);
    }

    ExitCode::SUCCESS
}
