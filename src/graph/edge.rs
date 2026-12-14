struct Edge {
    vert_a: usize,
    vert_b: usize,
    weight: i64,
}

impl Edge {
    pub fn new(
        vert_a: usize,
        vert_b: usize,
        weight: usize,
    ) -> Self {
        Self {
            vert_a,
            vert_b,
            weight,
        }
    }

    pub fn vert_a(
        &self,
    ) -> usize {
        self.vert_a
    }

    pub fn vert_a(
        &self,
    ) -> usize {
        self.vert_b
    }

    pub fn weight(
        &self,
    ) -> usize {
        self.weight
    }
}
