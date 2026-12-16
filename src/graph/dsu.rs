pub struct Dsu {
    parent: Vec<usize>,
    rank: Vec<usize>,
}

impl Dsu {
    pub fn new(
        len: usize,
    ) -> Self {
        Self {
            parent: (0..len).collect(),
            rank: vec![0; len],
        }
    }

    pub fn find(
        &mut self,
        vert: usize,
    ) -> usize {
        if self.parent[vert] != vert {
            self.parent[vert] = self.find(self.parent[vert]);
        }
        self.parent[vert]
    }

    pub fn union(
        &mut self,
        vert_a: usize,
        vert_b: usize,
    ) -> bool {
        let root_a = self.find(vert_a);
        let root_b = self.find(vert_b);

        if root_a == root_b {
            return false;
        }

        if self.rank[root_a] < self.rank[root_b] {
            self.parent[root_a] = root_b;
        } else if self.rank[root_a] > self.rank[root_b] {
            self.parent[root_b] = root_a;
        } else {
            self.parent[root_b] = root_a;
            self.rank[root_a] += 1;
        }

        true
    }
}
