use std::collections::HashMap;

impl Solution {

    pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
        let mut history = HashMap::new();
        let iter = nums.iter().enumerate();

        for (index, value) in iter{
            let needed_num = target - value;

            if let Some(stored_index) = history.get(&needed_num){
                return vec![*stored_index, index as i32];
            } else {
                history.insert(*value, index as i32);
            }
        }  
        vec![]    
    }
}