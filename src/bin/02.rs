use std::collections::HashMap;

advent_of_code::solution!(2);

pub fn part_one(input: &str) -> Option<i32> {
  let plan:Vec<char> = input.chars().collect();
	let result:i32 = plan.iter().enumerate().map(|(i, c)|{  
		let this = get_pos_value(*c); 
		let last = if i == 0 { 0 }	
		else{ get_pos_value(plan[i-1]) };
		calc_gap(this,last)
	}).sum();
	Some(result)
}


fn calc_gap(a:i32, b:i32) ->i32{
	if a > b{ a - b }
	else{
		6 - b + a
	}
}

fn get_pos_value(c:char)->i32{
	match c{
		'r' => 0,
		'o' => 1,
		'y' => 2,
		'g' => 3,
		'b' => 4,
		'v' => 5,
		_ => 0,
	}
}

pub fn part_two(input: &str) -> Option<i32> {
  let mut counts:Vec<(i32, usize)> = input
		.chars()
		.map(|c| get_pos_value(c))
		.fold(HashMap::new(), |mut map, val|{
			*map.entry(val).or_insert(0) += 1;
			map
		})
		.into_iter()
		.collect();

	counts.sort_by(|a, b|{calc_gap(b.0, a.0).cmp(&calc_gap(a.0, b.0))});

	let result = counts.iter().enumerate().map(|(i,(v,c))|{
		let last = 
			if i == 0 { 0 }	
			else{ counts[i-1].0 };

		calc_gap(last, *v) + (6 * ((*c as i32) - 1))
	}).sum();
	Some(result)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn test_part_one() {
		let result = part_one(&advent_of_code::template::read_file("examples", DAY));
		assert_eq!(result, Some(16));
	}

	#[test]
	fn test_part_two() {
		let result = part_two(&advent_of_code::template::read_file("examples", DAY));
		assert_eq!(result, Some(55));
	}
}
