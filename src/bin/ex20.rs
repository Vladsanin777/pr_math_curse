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

    let dist = graph.floyd_warshall();

    println!("Input count slice:");

    let count: usize = read!();

    for _ in 0..count {
        println!("Input start:");

        let start: usize = read!();

        println!("Input target:");

        let target: usize = read!();

        println!("{}", dist[start][target]);
    }

    ExitCode::SUCCESS
}
