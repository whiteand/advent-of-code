use glam::IVec2;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct DisjointSet {
    pub member: usize,
    pub size: usize,
}

impl DisjointSet {
    fn new(member: usize, size: usize) -> Self {
        Self { member, size }
    }
    fn union(&self, other: DisjointSet) -> DisjointSet {
        if other.member == self.member {
            return *self;
        }
        DisjointSet {
            member: self.member.min(other.member),
            size: self.size + other.size,
        }
    }
}

#[derive(Clone)]
pub struct DisjointSets {
    sets: Vec<DisjointSet>,
}

impl DisjointSets {
    pub fn new(size: usize) -> Self {
        Self {
            sets: (0..size).map(|i| DisjointSet::new(i, 1)).collect(),
        }
    }
    pub fn join(&mut self, from: usize, to: usize) -> DisjointSet {
        let from_set = self.get_set_of(from);
        let to_set = self.get_set_of(to);
        let sets = &mut self.sets;

        let new_set = from_set.union(to_set);
        if from_set.member != to_set.member {
            for i in [to_set.member, from_set.member, from, to] {
                sets[i] = new_set;
            }
        }
        new_set
    }
    pub fn get_set_of_shortening_path(&mut self, point: usize) -> DisjointSet {
        let exampler = &self.sets;
        let mut current = point;
        while exampler[current].member != current {
            current = exampler[current].member;
        }

        let set = exampler[current];
        self.sets[point] = set;
        set
    }
    pub fn get_set_of(&self, mut point: usize) -> DisjointSet {
        let sets = &self.sets;
        while sets[point].member != point {
            point = sets[point].member;
        }
        sets[point]
    }

    /**
     * Iterates over disjoint sets
     */
    pub fn iter(&self) -> impl Iterator<Item = DisjointSet> + '_ {
        self.sets
            .iter()
            .enumerate()
            .filter_map(|(i, s)| (i == s.member).then_some(*s))
    }

    /**
     * Iterates over the sets sizes
     */
    pub fn sizes(&mut self) -> impl Iterator<Item = usize> + '_ {
        self.iter().map(|x| x.size)
    }
}

#[derive(Clone)]
pub struct GridDisjointSets {
    cols: usize,
    sets: DisjointSets,
}

impl GridDisjointSets {
    pub fn new(size: IVec2) -> Self {
        Self {
            cols: size.x as usize,
            sets: DisjointSets::new((size.x * size.y) as usize),
        }
    }

    pub fn vec_to_member(&self, vec: IVec2) -> usize {
        vec.y as usize * self.cols + vec.x as usize
    }

    pub fn member_to_vec(&self, member: usize) -> IVec2 {
        let row = member / self.cols;
        let col = member % self.cols;
        IVec2 {
            x: col as i32,
            y: row as i32,
        }
    }

    pub fn get_set_by_vec(&self, vec: IVec2) -> DisjointSet {
        self.sets.get_set_of(self.vec_to_member(vec))
    }

    pub fn join_by_vec(&mut self, a: IVec2, b: IVec2) -> DisjointSet {
        self.join(self.vec_to_member(a), self.vec_to_member(b))
    }

    pub fn join(&mut self, a: usize, b: usize) -> DisjointSet {
        self.sets.join(a, b)
    }

    pub fn get_set_of_shortening_path(&mut self, p: IVec2) -> DisjointSet {
        self.sets.get_set_of_shortening_path(self.vec_to_member(p))
    }

    pub fn iter(&self) -> impl Iterator<Item = DisjointSet> + '_ {
        self.sets.iter()
    }
}
