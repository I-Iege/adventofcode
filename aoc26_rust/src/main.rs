
trait Task {
    fn part1(&self) -> Vec<i64>;
    fn part2(&self) -> Vec<i64>;
}

struct Advent1 {
    input: String,
}

impl Task for Advent1 {
    fn part1(&self) -> Vec<i64> {
        return vec![];
    }
    fn part2(&self) -> Vec<i64> {
        return vec![];
    }
}

fn main() {
    println!("Hello, world!");
    let a1 = Advent1 {
        input: String::from("task1.txt"),
    };

    let result = a1
        .part1()
        .iter()
        .map(|n| n.to_string())
        .collect::<Vec<String>>()
        .join(",");
    println!()
}



