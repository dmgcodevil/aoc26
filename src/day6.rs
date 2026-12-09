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

        println!("{:?}", grid);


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
