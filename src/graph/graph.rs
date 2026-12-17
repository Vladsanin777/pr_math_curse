use std::cmp::Reverse;
use std::collections::BinaryHeap;
use crate::graph::Dsu;

pub struct Graph {
    verts: Vec<Vec<(usize, i64)>>,
    is_oriented: bool,
    is_weighted: bool,
}

impl Graph {
    pub fn new(
        verts: usize,
        is_oriented: bool,
        is_weighted: bool,
    ) -> Self {
        Self {
            verts: vec![Vec::new(); verts],
            is_oriented: is_oriented,
            is_weighted: is_weighted,
        }
    }

    pub fn new_from_adjacancy(
        matrix: Vec<Vec<i64>>,
        is_oriented: bool,
        is_weighted: bool,
    ) -> Self {
        let mut graph = Self::new(
            matrix.len(),
            is_oriented,
            is_weighted,
        );

        for (vert_a, verts_b) in matrix.iter().enumerate() {
            for (vert_b, &weight) in verts_b.iter().enumerate() {
                if weight != 0 {
                    graph.add_with_weight(vert_a, vert_b, weight);
                    if !is_oriented {
                        graph.add_with_weight(vert_b, vert_a, weight);
                    }
                }
            }
        }

        graph
    }

    pub fn add(
        &mut self,
        vert_a: usize,
        vert_b: usize,
    ) {
        self.add_with_weight(vert_a, vert_b, 1);
    }

    pub fn add_with_weight(
        &mut self,
        vert_a: usize,
        vert_b: usize,
        weight: i64,
    ) {
        self.verts[vert_a].push((vert_b, weight));

        if !self.is_oriented {
            self.verts[vert_b].push((vert_a, weight));
        }
    }

    fn adjacency_oriended_weighted(
        &self,
    ) -> Vec<Vec<i64>> {
        let mut matrix: Vec<Vec<i64>> = vec![vec![0; self.verts.len()]; self.verts.len()];

        for (vert_a, verts_b) in self.verts.iter().enumerate() {
            for &(vert_b, weight) in verts_b.iter() {
                matrix[vert_a][vert_b] = weight;
            }
        }

        matrix
    }

    fn adjacency_oriended(
        &self,
    ) -> Vec<Vec<i64>> {
        let mut matrix: Vec<Vec<i64>> = vec![vec![0; self.verts.len()]; self.verts.len()];

        for (vert_a, verts_b) in self.verts.iter().enumerate() {
            for &(vert_b, _) in verts_b.iter() {
                matrix[vert_a][vert_b] = 1;
            }
        }

        matrix
    }

    fn adjacency_weighted(
        &self,
    ) -> Vec<Vec<i64>> {
        let mut matrix: Vec<Vec<i64>> = vec![vec![0; self.verts.len()]; self.verts.len()];

        for (vert_a, verts_b) in self.verts.iter().enumerate() {
            for &(vert_b, weight) in verts_b.iter() {
                matrix[vert_a][vert_b] = weight;
                matrix[vert_b][vert_a] = weight;
            }
        }

        matrix
    }

    fn adjacency_basic(
        &self,
    ) -> Vec<Vec<i64>> {
        let mut matrix: Vec<Vec<i64>> = vec![vec![0; self.verts.len()]; self.verts.len()];

        for (vert_a, verts_b) in self.verts.iter().enumerate() {
            for &(vert_b, _) in verts_b.iter() {
                matrix[vert_a][vert_b] = 1;
                matrix[vert_b][vert_a] = 1;
            }
        }

        matrix
    }

    pub fn adjacency(
        &self,
    ) -> Vec<Vec<i64>> {
        if self.is_oriented {
            if self.is_weighted {
                self.adjacency_oriended_weighted()
            } else {
                self.adjacency_oriended()
            }
        } else {
            if self.is_weighted {
                self.adjacency_weighted()
            } else {
                self.adjacency()
            }
        }
    }

    fn incidence_orirnted(
        &self,
    ) -> Vec<Vec<i64>> {
        let mut matrix: Vec<Vec<i64>> = vec![vec![0; self.verts.len()]; self.verts.len()];

        for (vert_a, verts_b) in self.verts.iter().enumerate() {
            for &(vert_b, _) in verts_b.iter() {
                matrix[vert_a][vert_b] = 1;
                matrix[vert_b][vert_a] = -1;
            }
        }

        matrix
    }

    pub fn incidence(
        &self,
    ) -> Vec<Vec<i64>> {
        if self.is_oriented {
            self.incidence_orirnted()
        } else {
            self.adjacency_basic()
        }
    }

    pub fn edges_with_weight(
        &self,
    ) -> Vec<(usize, usize, i64)> {
        let mut matrix: Vec<(usize, usize, i64)> = Vec::new();

        for (vert_a, verts_b) in self.verts.iter().enumerate() {
            for &(vert_b, weight) in verts_b.iter() {
                matrix.push((vert_a, vert_b, weight));
            }
        }

        matrix
    }

    pub fn edges(
        &self,
    ) -> Vec<(usize, usize)> {
        let mut matrix: Vec<(usize, usize)> = Vec::new();

        for (vert_a, verts_b) in self.verts.iter().enumerate() {
            for &(vert_b, _) in verts_b.iter() {
                matrix.push((vert_a, vert_b));
            }
        }

        matrix
    }

    pub fn verts(
        &self,
    ) -> Vec<Vec<usize>> {
        let mut matrix: Vec<Vec<usize>> = vec![Vec::new(); self.verts.len()];

        for (vert_a, verts_b) in self.verts.iter().enumerate() {
            for &(vert_b, _) in verts_b.iter() {
                matrix[vert_a].push(vert_b);
            }
        }

        matrix
    }

    pub fn verts_with_weight(
        &self,
    ) -> Vec<Vec<(usize, i64)>> {
        self.verts.clone()
    }

    fn print_matrix(
        matrix: Vec<Vec<i64>>,
    ) {
        for sub_mtx in matrix.iter() {
            for elem in sub_mtx.iter() {
                print!("{} ", elem);
            }
            println!();
        }
    }

    pub fn print_adjacancy(
        &self,
    ) {
        Self::print_matrix(self.adjacency());
    }

    pub fn print_incidence(
        &self,
    ) {
        Self::print_matrix(self.incidence());
    }

    pub fn print_edges(
        &self,
    ) {
        if self.is_weighted {
            let matrix = self.edges_with_weight();

            for (vert_a, vert_b, weight) in matrix {
                println!("{} {} {}",
                    vert_a, vert_b, weight);
            }
        } else {
            let matrix = self.edges();

            for (vert_a, vert_b) in matrix {
                println!("{} {}",
                    vert_a, vert_b);
            }
        }
    }

    pub fn print_verts(
        &self,
    ) {
        for sub_mtx in self.verts.iter() {
            for (vert_b, weight) in sub_mtx.iter() {
                if self.is_weighted {
                    print!("{} {}; ", vert_b, weight);
                } else {
                    print!("{} ", vert_b);
                }
                println!();
            }
        }
    }

    pub fn dfs(
        &self,
        key: usize,
    ) -> Option<(Vec<usize>, i64)> {
        let size: usize = self.verts.len();
        let mut visited: Vec<bool> = vec![false; size];
        let mut level: usize = 0;
        let mut weight: i64 = 0;
        let mut path: Vec<usize> = Vec::with_capacity(size);

        self.dfs_internal(
            &mut level,
            key,
            &mut path,
            &mut weight,
            &mut visited,
        );

        if level == size {
            Some((path, weight))
        } else {
            None
        }
    }

    fn dfs_internal(
        &self,
        level: &mut usize,
        vert_a: usize,
        path: &mut Vec<usize>,
        weight: &mut i64,
        visited: &mut Vec<bool>,
    ) {
        visited[vert_a] = true;

        path.push(vert_a);

        *level += 1;

        for &(vert_b, edge_weight) in self.verts[vert_a].iter() {
            if !visited[vert_b] {
                *weight += edge_weight;
                self.dfs_internal(
                    level,
                    vert_b,
                    path,
                    weight,
                    visited,
                )
            }
        }
    }

    pub fn bfs(
        &self,
        key: usize,
    ) -> Option<(Vec<usize>, i64)> {
        let len = self.verts.len();
        let mut visited: Vec<bool> = vec![false; len];
        let mut weight: i64 = 0;
        let mut path: Vec<usize> = Vec::with_capacity(len);

        visited[key] = true;
        path.push(key);

        let mut head: usize = 0;

        while head < path.len() {
            let vert_a = path[head];
            head += 1;

            for &(vert_b, edge_weight) in &self.verts[vert_a] {
                if !visited[vert_b] {
                    visited[vert_b] = true;
                    weight += edge_weight;
                    path.push(vert_b);
                }
            }
        }

        if head == len {
            Some((path, weight))
        } else {
            None
        }
    }

    pub fn topo_sort(
        &self,
    ) -> Option<(Vec<usize>, i64)> {
        let len = self.verts.len();
        let mut in_degree = vec![0usize; len];
        let mut path = Vec::with_capacity(len);
        let mut weight: i64 = 0;

        for edges in &self.verts {
            for &(vert_b, _) in edges {
                in_degree[vert_b] += 1;
            }
        }

        for (vert, &deg) in in_degree.iter().enumerate() {
            if deg == 0 {
                path.push(vert);
            }
        }

        let mut head: usize = 0;

        while head < path.len() {
            let vert_a = path[head];
            head += 1;

            for &(vert_b, weight_edge) in &self.verts[vert_a] {
                in_degree[vert_b] -= 1;
                if in_degree[vert_b] == 0 {
                    weight += weight_edge;
                    path.push(vert_b);
                }
            }
        }

        if path.len() == len {
            Some((path, weight))
        } else {
            None
        }
    }

    pub fn dijkstra(
        &self,
        start: usize,
        target: usize
    ) -> Option<(Vec<usize>, i64)> {
        let len = self.verts.len();
        let mut dist = vec![i64::MAX; len];
        let mut parent = vec![None; len];
        let mut heap = BinaryHeap::new();

        dist[start] = 0;
        heap.push(Reverse((0, start)));

        while let Some(Reverse((cost, src_vert))) = heap.pop() {
            if src_vert == target {
                break;
            }

            if cost > dist[src_vert] {
                continue;
            }

            for &(dst_vert, edge_weight) in &self.verts[src_vert] {
                let next_cost = cost.saturating_add(edge_weight);

                if next_cost < dist[dst_vert] {
                    dist[dst_vert] = next_cost;
                    parent[dst_vert] = Some(src_vert);
                    heap.push(Reverse((next_cost, dst_vert)));
                }
            }
        }

        if dist[target] == i64::MAX {
            return None;
        }

        let mut path = Vec::new();
        let mut cur = Some(target);
        while let Some(node) = cur {
            path.push(node);
            cur = parent[node];
        }
        path.reverse();

        Some((path, dist[target]))
    }

    pub fn floyd_warshall(
        &self
    ) -> Vec<Vec<i64>> {
        let len = self.verts.len();
        let mut dist = vec![vec![i64::MAX; len]; len];

        for i in 0..len {
            dist[i][i] = 0;
        }

        for (src_vert, edges) in self.verts.iter().enumerate() {
            for &(dst_vert, edge_weight) in edges {
                if edge_weight < dist[src_vert][dst_vert] {
                    dist[src_vert][dst_vert] = edge_weight;
                }
            }
        }

        for inter in 0..len {
            for src_vert in 0..len {
                if dist[src_vert][inter] == i64::MAX {
                    continue;
                }
                for dst_vert in 0..len {
                    if dist[inter][dst_vert] == i64::MAX {
                        continue;
                    }

                    let through_inter = dist[src_vert][inter].saturating_add(dist[inter][dst_vert]);

                    if through_inter < dist[src_vert][dst_vert] {
                        dist[src_vert][dst_vert] = through_inter;
                    }
                }
            }
        }

        dist
    }

    pub fn kruskal(
        &self,
    ) -> Option<(Graph, i64)> {
        let len = self.verts.len();

        let mut mst_graph = Self::new(
            len,
            self.is_oriented,
            self.is_weighted
        );

        if len == 0 {
            return Some((mst_graph, 0));
        }

        let mut edges = Vec::new();

        for (src_vert, adj) in self.verts.iter().enumerate() {
            for &(dst_vert, weight) in adj {
                if self.is_oriented {
                    if src_vert != dst_vert {
                        edges.push((weight, src_vert, dst_vert));
                    }
                } else if src_vert < dst_vert {
                    edges.push((weight, src_vert, dst_vert));
                }
            }
        }

        edges.sort_unstable_by_key(|&(weight, _, _)| weight);

        let mut dsu = Dsu::new(len);
        let mut edges_added = 0;
        let mut total_weight: i64 = 0;

        for (weight, src_vert, dst_vert) in edges {
            if dsu.union(src_vert, dst_vert) {
                mst_graph.verts[src_vert].push((dst_vert, weight));
                if !self.is_oriented {
                    mst_graph.verts[dst_vert].push((src_vert, weight));
                }

                total_weight += weight;
                edges_added += 1;

                if edges_added == len - 1 {
                    break;
                }
            }
        }

        if edges_added == len - 1 {
            Some((mst_graph, total_weight))
        } else {
            None
        }
    }

    pub fn prim(&self) -> Option<(Graph, i64)> {
        let len = self.verts.len();

        let mut mst_graph = Self::new(
            len,
            self.is_oriented,
            self.is_weighted,
        );

        if len == 0 {
            return Some((mst_graph, 0));
        }

        let mut visited = vec![false; len];
        let mut heap = BinaryHeap::new();

        visited[0] = true;
        let mut visited_count = 1;

        for &(dst_vert, weight) in &self.verts[0] {
            if dst_vert != 0 {
                heap.push(Reverse((weight, 0, dst_vert)));
            }
        }

        let mut total_weight: i64 = 0;

        while let Some(Reverse((weight, src_vert, dst_vert))) = heap.pop() {
            if visited[dst_vert] {
                continue;
            }

            visited[dst_vert] = true;
            visited_count += 1;
            total_weight += weight;

            mst_graph.verts[src_vert].push((dst_vert, weight));
            if !self.is_oriented {
                mst_graph.verts[dst_vert].push((src_vert, weight));
            }

            if visited_count == len {
                break;
            }

            for &(next_vert, next_weight) in &self.verts[dst_vert] {
                if !visited[next_vert] {
                    heap.push(Reverse((next_weight, dst_vert, next_vert)));
                }
            }
        }

        if visited_count == len {
            Some((mst_graph, total_weight))
        } else {
            None
        }
    }

    pub fn kuhn(&self) -> Option<Vec<(usize, usize)>> {
        let len = self.verts.len();
        if len == 0 {
            return Some(Vec::new());
        }

        let mut color = vec![None; len];
        let mut bfs_vec = Vec::with_capacity(len);

        for start in 0..len {
            if color[start].is_some() {
                continue;
            }

            color[start] = Some(0u8);
            bfs_vec.clear();
            bfs_vec.push(start);
            let mut head = 0;

            while head < bfs_vec.len() {
                let src_vert = bfs_vec[head];
                head += 1;
                let clr = color[src_vert].unwrap();

                for &(dst_vert, _) in &self.verts[src_vert] {
                    match color[dst_vert] {
                        None => {
                            color[dst_vert] = Some(1 - clr);
                            bfs_vec.push(dst_vert);
                        }
                        Some(dst_clr) if dst_clr == clr => return None,
                        _ => {}
                    }
                }
            }
        }

        let mut match_to: Vec<Option<usize>> = vec![None; len];
        let mut used = vec![false; len];
        let mut stack: Vec<(usize, usize)> = Vec::with_capacity(len);
        let mut parent: Vec<Option<usize>> = vec![None; len];

        for start_src in 0..len {
            if color[start_src] != Some(0) {
                continue;
            }

            used.fill(false);
            stack.clear();

            used[start_src] = true;
            stack.push((start_src, 0));

            while let Some(&mut (src_vert, ref mut edge_idx)) = stack.last_mut() {
                if *edge_idx < self.verts[src_vert].len() {
                    let (dst_vert, _) = self.verts[src_vert][*edge_idx];
                    *edge_idx += 1;

                    match match_to[dst_vert] {
                        None => {
                            parent[dst_vert] = Some(src_vert);
                            let mut cur_dst = Some(dst_vert);
                            while let Some(idx_dst) = cur_dst {
                                let prev_src = parent[idx_dst].unwrap();
                                let next_dst = match_to.iter().position(|&tmp| tmp == Some(prev_src));
                                match_to[idx_dst] = Some(prev_src);
                                cur_dst = next_dst;
                            }
                            break;
                        }
                        Some(next_src) => {
                            if !used[next_src] {
                                used[next_src] = true;
                                parent[dst_vert] = Some(src_vert);
                                stack.push((next_src, 0));
                            }
                        }
                    }
                } else {
                    stack.pop();
                }
            }
        }

        let mut pairs = Vec::new();
        for (dst_vert, &matched_src) in match_to.iter().enumerate() {
            if let Some(src_vert) = matched_src {
                pairs.push((src_vert, dst_vert));
            }
        }

        Some(pairs)
    }
}
