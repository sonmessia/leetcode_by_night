struct Solution;

impl Solution {
    pub fn find_farmland(land: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        let mut ans = Vec::new();
        let (n, m) = (land.len(), land[0].len());

        for i in 0..n {
            for j in 0..m {
                if land[i][j] == 0 {
                    continue;
                }
                if (i > 0 && land[i - 1][j] == 1) || (j > 0 && land[i][j - 1] == 1) {
                    continue;
                }

                let (mut i1, mut j1) = (i, j);
                while i1 + 1 < n && land[i1 + 1][j] == 1 {
                    i1 += 1;
                }
                while j1 + 1 < m && land[i][j1 + 1] == 1 {
                    j1 += 1;
                }

                ans.push(vec![i as i32, j as i32, i1 as i32, j1 as i32]);
            }
        }

        ans
    }
}
