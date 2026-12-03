use std::collections::HashMap;

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<i32> {
	let mut counts:Vec<(i32,usize)> = get_counts(input);
	counts.sort_by(|a, b|{ b.1.cmp(&a.1) });
	Some(counts.iter().take(3).map(|(val,_)| val).product())
}


pub fn part_two(input: &str) -> Option<i32> {
	let mut counts:Vec<(i32,usize)> = get_counts(input);
	counts.sort_by(|a, b|{ a.1.cmp(&b.1) });
	Some(counts.iter().take(3).map(|(val,_)| val).product())
}


fn get_counts(input: &str) ->Vec<(i32, usize)>{
	let mut count_map:HashMap<i32,usize> = HashMap::new();
	input.lines().for_each(|line|{
		if let Ok(val) = line.parse::<i32>(){
			if let Some(count) = count_map.get_mut(&val){
				*count+=1;
			}
			else{
				count_map.insert(val, 1);
			}
		}
	});
	count_map.into_iter().collect()
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
