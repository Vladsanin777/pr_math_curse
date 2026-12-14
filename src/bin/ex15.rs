use text_io::read;
use std::process::ExitCode;


fn main() -> ExitCode {
    let vertices: usize = read!("\n");
    let edges: usize = read!("\n");
    let mut graph: Vec<Vec<i32>> = vec![Vec:new(); vertices];



    ExitCode::SUCCESS
}
