use text_io::read;
use std::process::ExitCode;
use pr_math_curse::graph::Graph;


fn main() -> ExitCode {
    println!("Input count verticals:");

    let verts: usize = read!();

    println!("Input count edges:");

    let edges: usize = read!();

    let mut graph = Graph::new(verts, true, true);

    println!("Input edges:");

    for _ in 0..edges {
        graph.add_with_weight(read!(), read!(), read!());
    }

    graph.print_adjacancy();
    graph.print_incidence();
    graph.print_edges();
    graph.print_verts();

    ExitCode::SUCCESS
}
