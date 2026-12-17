use text_io::read;
use std::process::ExitCode;
use pr_math_curse::graph::Graph;


fn main() -> ExitCode {
    println!("Input count verticals:");

    let verts: usize = read!();

    let mut matrix: Vec<Vec<i64>> = vec![vec![0; verts]; verts];

    println!("Input adjacancy matrix:");

    for vert_a in 0..verts {
        for vert_b in 0..verts {
            matrix[vert_a][vert_b] = read!();
        }
    }

    let graph = Graph::new_from_adjacancy(
        matrix,
        true,
        true,
    );

    if let Some(pairs) = graph.kuhn() {
        println!("Pairs graph:");

        for &(str_vert, dst_vert) in pairs.iter() {
            print!("{} {}; ", str_vert, dst_vert);
        }

        println!();
    } else {
        println!("Failed");
    }

    ExitCode::SUCCESS
}
