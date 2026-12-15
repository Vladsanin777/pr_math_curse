use text_io::read;
use std::process::ExitCode;
use pr_math_curse::graph::Graph;


fn main() -> ExitCode {
    println!("Input count verticals:");

    let verts: usize = read!();

    println!("Start dfs of index:");

    let key: usize = read!();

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
        true
    );

    let (is_accepted, weight, path) = graph.bfs(key);

    if is_accepted {
        println!("Accepted");
    } else {
        println!("Failed!!!");
    }

    println!("weight: {}", weight);

    for item in path.iter() {
        print!("{} -> ", item);
    }

    println!("END");

    ExitCode::SUCCESS
}
