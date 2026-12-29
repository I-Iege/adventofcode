use std::fs::File;

mod tests {
    #[test]
    fn test_advent_1() {
        let lines = read_lines("test1.txt");
        assert_eq!(advent1(lines).part1(),[76, 57, 43])
    }
}
