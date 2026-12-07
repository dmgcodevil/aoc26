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

/*

(0,0) (0,1)

(1,0) (1,1)


   () (0,1)
        (1,1)
   (2,0)

--x----x

*/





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
                          /*

                        .#...
                        ....#
                        .....
                        #....
                        ...#.

                          */


                          if grid[k][l] == '#' as u8 {
                              if k + x < m && i + x < m && l >= y && j >= y && grid[k + x][l - y] == '#' as u8 && grid[i + x][j - y] == '#' as u8 {
                                  println!("({:?},{:?}) -> ({:?},{:?})", i, j, k, l);
                                  println!("(x={:?},y={:?})", x, y);
                                  println!("c=({:?}, {:?})={:?}", k + x, l - y, grid[k + x][l - y] == '#' as u8);
                                  println!("d=({:?}, {:?})={:?}", i + x, j - y, grid[i + x][j - y] == '#' as u8);
                                  res += 1;
                              }

                              // return 0;


                          }

                      }
                    }
                }

                // i, j -> x
                 // i+1, j+1 -> y



            }
        }
    }

    res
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
        let part1 =solve(input.clone());
        println!("part1={:?}", part1);
        let part2 = solve2(input);
        println!("part2={:?}", part2);
        // println!("part-1= {:?}", solve(input));
        println!("{:?}", part1 + part2);
    }


}
