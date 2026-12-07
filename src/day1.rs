use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};
use std::fs;

struct Id {
    id: u32,
    count: u32,
}

impl Eq for Id {}

impl PartialEq<Self> for Id {
    fn eq(&self, other: &Self) -> bool {
        self.id.eq(&other.id)
    }
}

impl PartialOrd<Self> for Id {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.count.cmp(&other.count))
    }
}

impl Ord for Id {
    fn cmp(&self, other: &Self) -> Ordering {
        self.count.cmp(&other.count)
    }
}

fn solve(ids: Vec<u32>) -> Vec<u32> {
    let mut count: HashMap<u32, u32> = HashMap::new();
    for x in ids {
        *count.entry(x).or_insert(0) += 1;
        //count.insert(x, count.get(&x).unwrap_or_default(0)  + 1);
    }

    println!("{:?}", count);

    let mut min_heap: BinaryHeap<Id> = BinaryHeap::new();

    for e in count {
        min_heap.push(Id {
            id: e.0,
            count: e.1,
        });
        if (min_heap.len() > 3) {
            min_heap.pop();
        }
    }

    let mut res: Vec<u32> = Vec::new();
    while !min_heap.is_empty() {
        res.push((min_heap.pop().unwrap().id));
    }
    res
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test1() {
        let input:Vec<u32> = fs::read_to_string("./src/day1").unwrap().lines().map(|s| s.trim().parse().unwrap()).collect();
        println!("{:?}", input);

        let res = solve(input);
        println!("{:?}", res);

        let ans = res.iter().fold(1, |acc, &v| acc * v);
        println!("{:?}", ans);
    }
}
