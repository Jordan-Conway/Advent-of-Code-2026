use std::fs;

pub fn question_1() {
    let file_path = "./input/day-one-q-1.txt";
    let contents = fs::read_to_string(file_path).expect("Failed to read file");

    let mut nums: Vec<u32> = contents
        .split('\n')
        .map(|s| match s.parse::<u32>() {
            Ok(val) => val,
            Err(_) => 0,
        })
        .collect();
    nums.sort();

    let mut curr_num = 0;
    let mut curr_count = 0;

    let mut curr_maxs = [0; 3];
    let mut curr_max_counts = [0; 3];

    for num in nums {
        if curr_num != num {
            let min_max = curr_max_counts
                .iter()
                .enumerate()
                .min_by(|x, y| x.1.cmp(&y.1))
                .unwrap();

            if *min_max.1 < curr_count {
                curr_maxs[min_max.0] = curr_num;
                curr_max_counts[min_max.0] = curr_count;
            }

            curr_num = num;
            curr_count = 0;
        }

        curr_count += 1;
    }

    let mut result = 1;
    for val in curr_maxs {
        result *= val;
    }

    println!("{result}");
}
