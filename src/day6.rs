#[cfg(test)]
mod test {
    use super::*;
    use std::collections::HashMap;
    use std::fs;

    // u -> v
    fn connect(u: u32, grid: &mut HashMap<u32, Vec<u32>>, v: u32) {
        if !grid.contains_key(&v) {
            grid.insert(v, Vec::new());
        }
        grid.get_mut(&v).unwrap().push(u);
    }

    struct UF {
        parent: HashMap<u32, u32>,
        rank: HashMap<u32, u32>,
    }

    impl UF {
        fn find(&mut self, n: u32) -> u32 {
            let p = *self.parent.get(&n).unwrap(); // borrow ends here
            if p != n {
                let root = self.find(p);          // mutable borrow is fine now
                self.parent.insert(n, root);      // path compression
                return root;
            }
            n
        }

        fn union(&mut self, u: u32, v: u32) {
            let root_u = self.find(u);
            let root_v = self.find(v);
            let rank_u = self.rank.get(&root_u).copied().unwrap_or(0);
            let rank_v = self.rank.get(&root_v).copied().unwrap_or(0);

            if root_u != root_v {
                if rank_u > rank_v {
                    self.parent.insert(v, root_u);
                } else if rank_u < rank_v {
                    self.parent.insert(u, root_v);
                } else {
                    self.parent.insert(v, root_u);
                    let rank = self.rank.entry(root_u).or_insert(1);
                    *rank += 1;
                }
            }
        }
    }

    fn solve(input: Vec<String>) {
        let mut grid: HashMap<u32, Vec<u32>> = HashMap::new();
        for x in &input {
            let conn: Vec<&str> = x.split("-").collect();
            let from: u32 = conn.get(0).unwrap().parse().unwrap();
            let to: Vec<u32> = conn[1]
                .split(",")
                .map(|x| x.parse::<u32>().unwrap())
                .collect();

            for x in to {
                connect(from, &mut grid, x);
                // connect(x, &mut grid, from);
            }
        }
        let mut uf = UF {
            parent: HashMap::new(),
            rank: HashMap::new(),
        };
        for (v, _) in &grid {
            uf.parent.insert(*v, *v);
        }

        for (v, to) in &grid {
            for u in to {
                uf.union(*v, *u);
            }
        }
        println!("{:?}", grid);
        println!("{:?}", uf.parent);

        // for (n, c) in &grid {
        //     if c.len() == 4 {
        //         println!("{:?}", n);
        //         return;
        //     }
        // }
    }

    #[test]
    fn test1() {
        let input: Vec<String> = fs::read_to_string("./src/day6")
            .unwrap()
            .lines()
            .map(|l| l.to_string())
            .collect();

        solve(input);
    }
}
