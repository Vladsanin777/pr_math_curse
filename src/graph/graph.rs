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
            for (vert_b, weight) in verts_b.iter() {
                matrix[vert_a][*vert_b] = *weight;
            }
        }

        matrix
    }

    fn adjacency_oriended(
        &self,
    ) -> Vec<Vec<i64>> {
        let mut matrix: Vec<Vec<i64>> = vec![vec![0; self.verts.len()]; self.verts.len()];

        for (vert_a, verts_b) in self.verts.iter().enumerate() {
            for (vert_b, _) in verts_b.iter() {
                matrix[vert_a][*vert_b] = 1;
            }
        }

        matrix
    }

    fn adjacency_weighted(
        &self,
    ) -> Vec<Vec<i64>> {
        let mut matrix: Vec<Vec<i64>> = vec![vec![0; self.verts.len()]; self.verts.len()];

        for (vert_a, verts_b) in self.verts.iter().enumerate() {
            for (vert_b, weight) in verts_b.iter() {
                matrix[vert_a][*vert_b] = *weight;
                matrix[*vert_b][vert_a] = *weight;
            }
        }

        matrix
    }

    fn adjacency_basic(
        &self,
    ) -> Vec<Vec<i64>> {
        let mut matrix: Vec<Vec<i64>> = vec![vec![0; self.verts.len()]; self.verts.len()];

        for (vert_a, verts_b) in self.verts.iter().enumerate() {
            for (vert_b, _) in verts_b.iter() {
                matrix[vert_a][*vert_b] = 1;
                matrix[*vert_b][vert_a] = 1;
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
            for (vert_b, _) in verts_b.iter() {
                matrix[vert_a][*vert_b] = 1;
                matrix[*vert_b][vert_a] = -1;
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
            for (vert_b, weight) in verts_b.iter() {
                matrix.push((vert_a, *vert_b, *weight));
            }
        }

        matrix
    }

    pub fn edges(
        &self,
    ) -> Vec<(usize, usize)> {
        let mut matrix: Vec<(usize, usize)> = Vec::new();

        for (vert_a, verts_b) in self.verts.iter().enumerate() {
            for (vert_b, _) in verts_b.iter() {
                matrix.push((vert_a, *vert_b));
            }
        }

        matrix
    }

    pub fn verts(
        &self,
    ) -> Vec<Vec<usize>> {
        let mut matrix: Vec<Vec<usize>> = vec![Vec::new(); self.verts.len()];

        for (vert_a, verts_b) in self.verts.iter().enumerate() {
            for (vert_b, _) in verts_b.iter() {
                matrix[vert_a].push(*vert_b);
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
        if self.is_weighted {
            for sub_mtx in self.verts.iter() {
                for (vert_b, weight) in sub_mtx.iter() {
                    print!("{} {}; ", vert_b, weight);
                }
                println!();
            }
        } else {
            for sub_mtx in self.verts.iter() {
                for (vert_b, _) in sub_mtx.iter() {
                    print!("{} ", vert_b);
                }
                println!();
            }
        }
    }
}
