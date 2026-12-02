struct Solution;

struct UnionFind {
    parent: Vec<usize>,
    rank: Vec<usize>,
}

impl UnionFind {
    fn new(size: usize) -> Self {
        let mut parent = Vec::with_capacity(size);
        let rank = vec![0; size];
        for i in 0..size {
            parent.push(i);
        }
        Self { parent, rank }
    }

    fn find(&mut self, x: usize) -> usize {
        if self.parent[x] != x {
            self.parent[x] = self.find(self.parent[x]);
        }
        self.parent[x]
    }

    fn union(&mut self, x: usize, y: usize) {
        let root_x = self.find(x);
        let root_y = self.find(y);
        if root_x != root_y {
            if self.rank[root_x] > self.rank[root_y] {
                self.parent[root_y] = root_x;
            } else if self.rank[root_x] < self.rank[root_y] {
                self.parent[root_x] = root_y;
            } else {
                self.parent[root_y] = root_x;
                self.rank[root_x] += 1;
            }
        }
    }
}

impl Solution {
    pub fn smallest_string_with_swaps(s: String, pairs: Vec<Vec<i32>>) -> String {
        let s = s.as_bytes();
        let n = s.len();
        let mut ans = vec![0; n];

        let mut uf = UnionFind::new(n);
        for pais in pairs {
            uf.union(pais[0] as usize, pais[1] as usize);
        }

        let mut root_map = vec![Vec::new(); n];

        for i in 0..n {
            let root = uf.find(i);
            root_map[root].push(i);
        }

        for i in 0..n {
            let indices = &root_map[i];
            if !indices.is_empty() {
                let mut chars = Vec::new();
                for idx in 0..indices.len() {
                    chars.push(s[indices[idx]]);
                }
                chars.sort_unstable();
                for idx in 0..indices.len() {
                    ans[indices[idx]] = chars[idx];
                }
            }
        }

        String::from_utf8(ans).unwrap()
    }
}
