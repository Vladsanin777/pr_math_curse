use text_io::read;
use std::process::ExitCode;
use pr_math_curse::search::str::BoyerMoore;


fn main() -> ExitCode {
    println!("Input string:");

    let src: String = read!("{}\n");

    println!("Input target string:");

    let dst: String = read!("{}\n");

    let ans = src.boyer_moore_search(&dst);

    if ans.is_empty() {
        println!("Not found key!!!");

        return ExitCode::SUCCESS;
    };

    println!("count index dst:\n{}", ans.len());

    for idx in ans.iter() {
        println!("index dst:\n{}", idx);
    }

    ExitCode::SUCCESS
}
