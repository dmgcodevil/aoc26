use std::fs;

struct Point {
    x: u32,
    y: u32,
}

struct Square {
    a: Point,
    b: Point,
    c: Point,
    d: Point,
}
//
// impl Square {
//     fn rotate()
// }

fn solve(grid: Vec<Vec<u8>>) -> u32 {
    let mut res: u32 = 0;
    let m = grid.len();
    let n = grid[0].len();

    for i in 0..m {
        for j in 0..n {
            if grid[i][j] == '#' as u8 {
                for k in j + 1..n {
                    if grid[i][k] == '#' as u8 {
                        let side = k - j;
                        if i + side < m
                            && grid[i + side][j] == '#' as u8
                            && grid[i + side][k] == '#' as u8
                        {
                            res += 1;
                        }
                    }
                }
            }
        }
    }

    // for i in 0..m {
    //     for j in 0..n {
    //         if grid[i][j] == '#' as u8 {
    //             for k in j+1..n {
    //                 if grid[i][k] == '#' as u8 {
    //                     for l in i+1..m {
    //                         if grid[l][j] == '#' as u8 &&  grid[l][k] == '#' as u8 {
    //                             res += 1;
    //                         }
    //                     }
    //                 }
    //             }
    //         }
    //     }
    // }
    res
}

fn solve2(grid: Vec<Vec<u8>>) -> u32 {
    let mut res: u32 = 0;
    let m = grid.len();
    let n = grid[0].len();
    for i in 0..m {
        for j in 0..n {
            if grid[i][j] == '#' as u8 {
                for k in i +1..m {
                    for l in j+1..n {
                      if grid[k][l] == '#' as u8 {
                          let y = k - i;
                          let x = l - j;
                          if grid[k][l] == '#' as u8 {

                          }

                      }
                    }
                }

                // i, j -> x
                 // i+1, j+1 -> y

                for d in 0..n-j {
                    if grid[i+d][j+d] == '#' as u8 {
                        if grid[i+d][j-d] == '#' as u8  {
                            println!("found 3 points")
                        }
                    }
                }



            }
        }
    }

    0
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test1() {
        let input: Vec<Vec<u8>> = fs::read_to_string("./src/day3")
            .unwrap()
            .lines()
            .map(|line| line.as_bytes().to_vec())
            .collect();
        println!("{:?}", input);
        let res = solve(input);
        println!("{:?}", res);
    }
}
