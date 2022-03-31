#[cfg(test)]
mod tests {
    #[test]
    fn example_parse() {
        fn multiply(first_number_str: &str, second_number_str: &str) -> i32 {
            // 我们试着用 `unwrap()` 把数字放出来。它会咬我们一口吗？
            let first_number = first_number_str.parse::<i32>().unwrap();
            let second_number = second_number_str.parse::<i32>().unwrap();
            first_number * second_number
        }

        {
            let twenty = multiply("10", "2");
            println!("double is {}", twenty);

            // let tt = multiply("t", "2");
            // println!("double is {}", tt);
        }
    }

    #[test]
    fn example_result_map() {
        use std::num::ParseIntError;

        // 就像 `Option` 那样，我们可以使用 `map()` 之类的组合算子。
        // 除去写法外，这个函数与上面那个完全一致，它的作用是：
        // 如果值是合法的，计算其乘积，否则返回错误。
        fn multiply(first_number_str: &str, second_number_str: &str) -> Result<i32, ParseIntError> {
            first_number_str.parse::<i32>().and_then(|first_number| {
                second_number_str
                    .parse::<i32>()
                    .map(|second_number| first_number * second_number)
            })
        }

        fn print(result: Result<i32, ParseIntError>) {
            match result {
                Ok(n) => println!("n is {}", n),
                Err(e) => println!("Error: {}", e),
            }
        }

        {
            // 这种情况下仍然会给出正确的答案。
            let twenty = multiply("10", "2");
            print(twenty);

            // 这种情况下就会提供一条更有用的错误信息。
            let tt = multiply("t", "2");
            print(tt);
        }
    }

    #[test]
    fn example_result_alias() {
        use std::num::ParseIntError;

        // 为带有错误类型 `ParseIntError` 的 `Result` 定义一个泛型别名。
        type AliasedResult<T> = Result<T, ParseIntError>;

        // 使用上面定义过的别名来表示上一节中的 `Result<i32,ParseIntError>` 类型。
        fn multiply(first_number_str: &str, second_number_str: &str) -> AliasedResult<i32> {
            first_number_str.parse::<i32>().and_then(|first_number| {
                second_number_str
                    .parse::<i32>()
                    .map(|second_number| first_number * second_number)
            })
        }

        // 在这里使用别名又让我们节省了一些代码量。
        fn print(result: AliasedResult<i32>) {
            match result {
                Ok(n) => println!("n is {}", n),
                Err(e) => println!("Error: {}", e),
            }
        }

        {
            print(multiply("10", "2"));
            print(multiply("t", "2"));
        }
    }

    #[test]
    fn example_early_return() {
        use std::num::ParseIntError;

        fn multiply(first_number_str: &str, second_number_str: &str) -> Result<i32, ParseIntError> {
            let first_number = match first_number_str.parse::<i32>() {
                Ok(first_number) => first_number,
                Err(e) => return Err(e),
            };

            let second_number = match second_number_str.parse::<i32>() {
                Ok(second_number) => second_number,
                Err(e) => return Err(e),
            };

            Ok(first_number * second_number)
        }

        fn print(result: Result<i32, ParseIntError>) {
            match result {
                Ok(n) => println!("n is {}", n),
                Err(e) => println!("Error: {}", e),
            }
        }

        {
            print(multiply("10", "2"));
            print(multiply("t", "2"));
        }
    }

    #[test]
    fn example_question_mark() {
        use std::num::ParseIntError;

        fn multiply(first_number_str: &str, second_number_str: &str) -> Result<i32, ParseIntError> {
            let first_number = first_number_str.parse::<i32>()?;
            let second_number = second_number_str.parse::<i32>()?;

            Ok(first_number * second_number)
        }

        fn print(result: Result<i32, ParseIntError>) {
            match result {
                Ok(n) => println!("n is {}", n),
                Err(e) => println!("Error: {}", e),
            }
        }

        {
            print(multiply("10", "2"));
            print(multiply("t", "2"));
        }
    }
}
