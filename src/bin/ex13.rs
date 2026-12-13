use text_io::read;
use std::process::ExitCode;
use pr_math_curse::balance::str::Bracket;


fn main() -> ExitCode {
    println!("Input queue brackets:");

    let src: String = read!("{}\n");

    let res = src.bracket_balance();

    if res {
        println!("is balanced queue");
    } else {
        println!("is NOT balanced queue");
    }

    ExitCode::SUCCESS
}
