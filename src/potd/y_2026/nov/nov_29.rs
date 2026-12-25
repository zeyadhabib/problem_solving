use std::vec;

use crate::Solution;

struct UnionFind {
    pub sizes: Vec<usize>,
    pub parents: Vec<usize>,
}

impl UnionFind {
    pub fn new(n: usize) -> UnionFind {
        UnionFind {
            sizes: vec![1; n],
            parents: (0..n).collect::<Vec<_>>(),
        }
    }

    pub fn parent(&mut self, node: usize) -> usize {
        if self.parents[node] == r#node {
            node
        } else {
            self.parents[node] = self.parent(self.parents[node]);
            self.parents[node]
        }
    }

    pub fn join(&mut self, node1: usize, node2: usize) {
        let parent1 = self.parent(node1);
        let parent2 = self.parent(node2);
        if parent1 == parent2 {
            return;
        }

        if self.sizes[parent1] > self.sizes[parent2] {
            self.sizes[parent1] += self.sizes[parent2];
            self.parents[parent2] = parent1;
            let _p2 = self.parent(node2);
        } else {
            self.sizes[parent2] += self.sizes[parent1];
            self.parents[parent1] = parent2;
            let _p1 = self.parent(node1);
        }
    }
}

impl Solution {
    pub fn friend_requests(
        n: i32,
        restrictions: Vec<Vec<i32>>,
        requests: Vec<Vec<i32>>,
    ) -> Vec<bool> {
        let mut union_find = UnionFind::new(n as usize);
        requests
            .iter()
            .map(|req| -> bool {
                let [pa, pb] = [req[0], req[1]].map(|id| union_find.parent(id as usize));
                if pa == pb {
                    return true;
                }

                let veto = restrictions.iter().any(|r| {
                    let pair = [r[0], r[1]].map(|id| union_find.parent(id as usize));
                    pair == [pa, pb] || pair == [pb, pa]
                });

                if !veto {
                    union_find.join(pa, pb);
                }

                !veto
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn test_friend_requests() {
        {
            let n = 3;
            let restrictions = vec![vec![0, 1]];
            let requests = vec![vec![0, 2], vec![2, 1]];
            let res = Solution::friend_requests(n, restrictions, requests);
            assert_eq!(res, vec![true, false]);
        }
    }
}
