#[cfg(test)]
mod test {
    use super::*;
    use std::collections::{HashMap, HashSet};
    use std::fs;

    // u -> v
    fn connect(u: u32, grid: &mut HashMap<u32, Vec<u32>>, v: u32) {
        if !grid.contains_key(&v) {
            grid.insert(v, Vec::new());
        }
        grid.get_mut(&v).unwrap().push(u);
    }

    fn build_grid(
        connections: &HashMap<u32, Vec<u32>>,
        ignore: &HashSet<u32>,
    ) -> HashMap<u32, Vec<u32>> {
        let mut grid: HashMap<u32, Vec<u32>> = HashMap::new();
        for (u, to) in connections {
            if !ignore.contains(u) {
                for v in to {
                    if !ignore.contains(v) {
                        connect(*u, &mut grid, *v);
                        connect(*v, &mut grid, *u);
                    }
                }
            }
        }
        grid
    }

    fn need_to_peal(grid: &HashMap<u32, Vec<u32>>) -> bool {
        let mut count = 0;
        for (n, c) in grid {
            if c.len() == 4 {
                count += 1;
            }
            if count > 1 {
                return true;
            }
        }
        false
    }

    fn get_center(grid: &HashMap<u32, Vec<u32>>) -> u32  {
        for (n, c) in grid {
            if c.len() == 4 {
                return *n;
            }
        }
        unreachable!()
    }

    fn to_peal(grid: &HashMap<u32, Vec<u32>>) -> Vec<u32> {
        let mut centers: Vec<u32> = Vec::new();
        for (n, c) in grid {
            if c.len() < 4 {
                centers.push(*n);
            }
        }
        centers
    }

    fn parse_connections(input: Vec<String>) -> HashMap<u32, Vec<u32>> {
        let mut connections: HashMap<u32, Vec<u32>> = HashMap::new();
        for x in &input {
            let conn: Vec<&str> = x.split("-").collect();
            let from: u32 = conn[0].parse().unwrap();
            let to: Vec<u32> = conn[1]
                .split(",")
                .map(|x| x.parse::<u32>().unwrap())
                .collect();
            connections.insert(from.clone(), to.clone());
        }
        connections

    }

    /*
    -------
    |__|__|__|__|
    |__|__|__|__|
    |__|__|__|__|
    |__|__|__|__|
    |__|__|__|__|

    */
    fn solve(input: Vec<String>) {
        let connections = parse_connections(input);
        let mut ignore: HashSet<u32>  = HashSet::new();

        let mut proceed = true;
        while proceed {
            let grid = build_grid(&connections, &ignore);
            // println!("grid = {:?}", grid);
            proceed = need_to_peal(&grid);
            if !proceed {
                println!("{:?}", get_center(&grid));
                break;
            }
            let pealed = to_peal(&grid);
            println!("pealed = {:?}", pealed.len());
            ignore.extend(pealed);
        }
    }

    fn traverse(u: u32,
                grid: &HashMap<u32, Vec<u32>>, coords: &mut HashMap<u32, Vec<u32>>) {
        if coords.contains_key(&u) {
            return;
        }

    }

    fn sove2(input: Vec<String>) {
        let connections = parse_connections(input);
        // let grid = build_grid(&connections, HashSet::new());
        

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
