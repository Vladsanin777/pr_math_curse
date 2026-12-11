use text_io::read;
use std::process::ExitCode;
use pr_math_curse::search::str::RabinKarp;


fn main() -> ExitCode {
    println!("Input string:");

    let src: String = read!("{}\n");

    println!("Input target string:");

    let dst: String = read!("{}\n");

    let Some(idx) = src.rabin_karp_search(&dst) else {
        println!("Not found key!!!");

        return ExitCode::SUCCESS;
    };

    println!("index dst:\n{}", idx);

    ExitCode::SUCCESS
}
