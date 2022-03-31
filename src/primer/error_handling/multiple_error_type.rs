#[cfg(test)]
mod tests {
    #[test]
    fn example_multiple_error_types() {
        fn double_first(vec: Vec<&str>) -> i32 {
            let first = vec.first().unwrap(); // 生成错误 1
            2 * first.parse::<i32>().unwrap() // 生成错误 2
        }

        {
            let numbers = vec!["42", "93", "18"];
            // let empty = vec![];
            // let strings = vec!["tofu", "93", "18"];

            println!("The first doubled is {}", double_first(numbers));

            // println!("The first doubled is {}", double_first(empty));
            // 错误1：输入 vector 为空

            // println!("The first doubled is {}", double_first(strings));
            // 错误2：此元素不能解析成数字
        }
    }

    #[test]
    fn example_option_result() {
        use std::num::ParseIntError;

        fn double_first(vec: Vec<&str>) -> Option<Result<i32, ParseIntError>> {
            vec.first().map(|first| first.parse::<i32>().map(|n| 2 * n))
        }

        {
            let numbers = vec!["42", "93", "18"];
            let empty = vec![];
            let strings = vec!["tofu", "93", "18"];

            println!("The first doubled is {:?}", double_first(numbers));

            println!("The first doubled is {:?}", double_first(empty));
            // Error 1: the input vector is empty

            println!("The first doubled is {:?}", double_first(strings));
            // Error 2: the element doesn't parse to a number
        }
    }

    #[test]
    fn example_map_or() {
        use std::num::ParseIntError;

        fn double_first(vec: Vec<&str>) -> Result<Option<i32>, ParseIntError> {
            let opt = vec.first().map(|first| first.parse::<i32>().map(|n| 2 * n));

            opt.map_or(Ok(None), |r| r.map(Some))
        }

        {
            let numbers = vec!["42", "93", "18"];
            let empty = vec![];
            let strings = vec!["tofu", "93", "18"];

            println!("The first doubled is {:?}", double_first(numbers));
            println!("The first doubled is {:?}", double_first(empty));
            println!("The first doubled is {:?}", double_first(strings));
        }
    }
}
