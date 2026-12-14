use crate::edge::Edge;


struct Graph {
    edges: Vec<Edge>,
    is_oriented: bool,
    is_weighted: bool,
    max_vert: usize,
}

impl Graph {
    pub fn new(
        is_oriented: bool,
        is_weighted: bool,
    ) -> Self {
        Self {
            Vec::new(),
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
        let edge = Edge::new(vert_a, vert_a, weight);

        edges.push(edge);

        if self.max_vert < vert_a {
            self.max_vert = vert_a;
        }

        if self.max_vert < vert_b {
            self.max_vert = vert_b;
        }
    }

    pub fn verticales(
        &self,
    ) -> usize {
        self.max_vert
    }

    fn adjacency_oriended_weighted(
        &self,
    ) -> Vec<Vec<usize>> {
        let mut matrix: Vec<Vec<T>> = vec![vec![0; self.max_vert]; self.max_vert];

        for edge in self.edges.iter() {
            matrix[edge.vert_a()][edge.vert_b()] = edge.weight();
        }

        matrix
    }

    fn adjacency_oriended(
        &self,
    ) -> Vec<Vec<usize>> {
        let mut matrix: Vec<Vec<T>> = vec![vec![0; self.max_vert]; self.max_vert];

        for edge in self.edges.iter() {
            matrix[edge.vert_a()][edge.vert_b()] = if edge.weight() {
                1
            } else {
                0
            };
        }

        matrix
    }

    fn adjacency_weighted(
        &self,
    ) -> Vec<Vec<usize>> {
        let mut matrix: Vec<Vec<T>> = vec![vec![0; self.max_vert]; self.max_vert];

        for edge in self.edges.iter() {
            matrix[edge.vert_a()][edge.vert_b()] = edge.weight();
            matrix[edge.vert_b()][edge.vert_a()] = edge.weight();
        }

        matrix
    }

    fn adjacency_basic(
        &self,
    ) -> Vec<Vec<usize>> {
        let mut matrix: Vec<Vec<T>> = vec![vec![0; self.max_vert]; self.max_vert];

        for edge in self.edges.iter() {
            matrix[edge.vert_a()][edge.vert_b()] = if edge.weight() {
                1
            } else {
                0
            };
            matrix[edge.vert_b()][edge.vert_a()] = if edge.weight() {
                1
            } else {
                0
            };
        }

        matrix
    }

    pub fn adjacency(
        &self,
    ) -> Vec<Vec<usize>> {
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
}
